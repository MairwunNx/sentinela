use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use tokio::task::JoinSet;

use super::db::outages;
use crate::entities::arming;
use crate::entities::camera::Camera;
use crate::entities::link::{self, LinkBoard, LinkState, Notice, OUTAGE_PREFIX, Outage, Target};
use crate::entities::service_state;
use crate::shared::infra::db::Db;
use crate::shared::infra::events::{self, Event, EventKind, EventSender};
use crate::shared::infra::metrics::Metrics;
use crate::shared::infra::notify::{Notification, Outbox, Severity, Text};
use crate::shared::infra::probe;
use crate::shared::infra::streams::{StreamControl, Traffic};
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

const PROBE_TIMEOUT: Duration = Duration::from_secs(3);

/// One check of the link: keeps the streams in line with the mode, reads when each camera last sent a frame and a
/// sound, connects to each camera's RTSP port, and pings the router in the tunnel. While the home is guarded, a
/// link lost or back goes to the event bus and to the people the service notifies.
pub struct CheckLink {
    db: Db,
    cameras: Vec<Camera>,
    /// Whether go2rtc pulls the streams, so their frames are due while guarded.
    frames: bool,
    router: Option<IpAddr>,
    lost_ms: i64,
    streams: Arc<dyn StreamControl>,
    board: Arc<LinkBoard>,
    bus: EventSender,
    outbox: Outbox,
    metrics: Arc<Metrics>,
}

impl CheckLink {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        db: Db,
        cameras: Vec<Camera>,
        frames: bool,
        router: Option<IpAddr>,
        lost: Duration,
        streams: Arc<dyn StreamControl>,
        board: Arc<LinkBoard>,
        bus: EventSender,
        outbox: Outbox,
        metrics: Arc<Metrics>,
    ) -> Self {
        Self { db, cameras, frames, router, lost_ms: lost.as_millis() as i64, streams, board, bus, outbox, metrics }
    }

    pub async fn run(&self) -> Result<(), AppError> {
        let mut tx = self.db.begin().await?;
        let arming = arming::read(&mut tx).await?;
        let guarding = arming.mode.guards();
        let mut state = self.board.read();
        if !state.restored {
            state.outages = outages::list(&mut tx).await?;
            state.restored = true;
        }
        tx.commit().await?;

        let traffic = match self.streams.sync().await {
            Ok(traffic) => traffic,
            Err(error) => {
                tracing::warn!("Can't read the streams: {error}");
                Vec::new()
            }
        };
        let (ports, router) = self.probe().await;
        let now = now_ms();
        self.observe(&mut state, guarding, &traffic, &ports, router, now);

        let (next, notices) = if guarding {
            link::follow(&state, now, self.lost_ms)
        } else {
            // Disarmed, a silent camera is no outage: whatever was open ends without a word.
            (Vec::new(), Vec::new())
        };
        self.keep(&state.outages, &next).await?;
        state.outages = next;
        self.measure(&state, now);
        self.board.write(state);
        let paused = arming.pause_until.is_some_and(|until| now < until);
        for notice in notices {
            self.notify(&notice, paused, now);
            self.announce(notice, now).await;
        }
        Ok(())
    }

    /// Each camera's RTSP port and the router's ping, all at once. The router's: none when it isn't checked, then
    /// its round trip, none when it didn't answer.
    async fn probe(&self) -> (Vec<bool>, Option<Option<Duration>>) {
        let mut ports = JoinSet::new();
        for (index, camera) in self.cameras.iter().enumerate() {
            let address = camera.rtsp_address.clone();
            ports.spawn(async move { (index, probe::tcp(&address, PROBE_TIMEOUT).await) });
        }
        let router = match self.router {
            Some(router) => match probe::ping(router, PROBE_TIMEOUT).await {
                Ok(round_trip) => Some(round_trip),
                Err(error) => {
                    tracing::warn!("Can't ping the router: {error}");
                    Some(None)
                }
            },
            None => None,
        };
        let mut up = vec![false; self.cameras.len()];
        while let Some(Ok((index, answered))) = ports.join_next().await {
            up[index] = answered;
        }
        (up, router)
    }

    /// Writes what the checks saw into the state: new packets move a camera's last frame and sound.
    fn observe(
        &self,
        state: &mut LinkState,
        guarding: bool,
        traffic: &[Traffic],
        ports: &[bool],
        router: Option<Option<Duration>>,
        now: i64,
    ) {
        state.streams_since = match (guarding && self.frames, state.streams_since) {
            (false, _) => None,
            (true, Some(since)) => Some(since),
            (true, None) => Some(now),
        };
        for (camera, port_up) in self.cameras.iter().zip(ports) {
            let Some(link) = state.cameras.iter_mut().find(|link| link.name == camera.name) else { continue };
            link.rtsp_up = Some(*port_up);
            link.rtsp_down_since = if *port_up { None } else { link.rtsp_down_since.or(Some(now)) };
            let ours = traffic.iter().filter(|traffic| camera.streams.contains(&traffic.stream));
            let (video, audio) =
                ours.fold((0, 0), |(video, audio), traffic| (video + traffic.video_packets, audio + traffic.audio_packets));
            // A count that fell means go2rtc opened the stream again: any packet since is new. The first count
            // after a start is only the baseline: it says nothing about when the packets came.
            if link.video_packets.is_some_and(|before| before != video) && video > 0 {
                link.last_video = Some(now);
            }
            if link.audio_packets.is_some_and(|before| before != audio) && audio > 0 {
                link.last_audio = Some(now);
            }
            link.video_packets = Some(video);
            link.audio_packets = Some(audio);
        }
        if let (Some(link), Some(round_trip)) = (state.router.as_mut(), router) {
            let up = round_trip.is_some();
            link.up = Some(up);
            link.round_trip_ms = round_trip.map(|round_trip| round_trip.as_secs_f64() * 1000.0);
            link.down_since = if up { None } else { link.down_since.or(Some(now)) };
        }
    }

    /// Saves the outages that began and drops the ones that ended, so a restart neither repeats nor forgets them.
    async fn keep(&self, before: &[Outage], after: &[Outage]) -> Result<(), AppError> {
        if before == after {
            return Ok(());
        }
        let mut tx = self.db.begin().await?;
        for outage in before.iter().filter(|outage| !after.contains(outage)) {
            service_state::delete(&mut tx, &format!("{OUTAGE_PREFIX}{}", outage.target.key())).await?;
        }
        for outage in after.iter().filter(|outage| !before.contains(outage)) {
            service_state::upsert(&mut tx, &format!("{OUTAGE_PREFIX}{}", outage.target.key()), &outage.value()).await?;
        }
        tx.commit().await?;
        Ok(())
    }

    fn measure(&self, state: &LinkState, now: i64) {
        let age = |at: Option<i64>| at.map(|at| (now - at) as f64 / 1000.0);
        for camera in &state.cameras {
            let labels = [("camera", camera.name.as_str())];
            let lost = state.outages.iter().any(|outage| outage.target.camera() == Some(camera.name.as_str()));
            self.metrics.set_gauge(
                "sentinela_camera_up",
                "1 while the camera's link holds, 0 once it is lost.",
                &labels,
                f64::from(u8::from(!lost)),
            );
            let port = camera.rtsp_up.map_or(f64::NAN, |up| f64::from(u8::from(up)));
            self.metrics.set_gauge(
                "sentinela_camera_rtsp_up",
                "1 when the camera's RTSP port took a connection at the last check.",
                &labels,
                port,
            );
            for (name, help, at) in [
                ("sentinela_camera_frame_age_seconds", "Seconds since a check saw a new video packet from the camera.", camera.last_video),
                ("sentinela_camera_sound_age_seconds", "Seconds since a check saw a new audio packet from the camera.", camera.last_audio),
            ] {
                self.metrics.set_gauge(name, help, &labels, age(at).unwrap_or(f64::NAN));
            }
        }
        if let Some(router) = &state.router {
            let up = router.up.map_or(f64::NAN, |up| f64::from(u8::from(up)));
            self.metrics.set_gauge("sentinela_router_up", "1 when the router answered a ping in the tunnel at the last check.", &[], up);
            self.metrics.set_gauge(
                "sentinela_router_round_trip_seconds",
                "How long the router took to answer the last ping in the tunnel.",
                &[],
                router.round_trip_ms.map_or(f64::NAN, |ms| ms / 1000.0),
            );
        }
        let home = state.outages.iter().any(|outage| outage.target == link::Target::Home);
        self.metrics.set_gauge(
            "sentinela_link_lost",
            "1 while every camera and the router are lost: no link or no power at home.",
            &[],
            f64::from(u8::from(home)),
        );
    }

    /// Tells the people about a lost link or its return. A pause mutes a camera and the router, never the whole home:
    /// a home gone silent may be a burglar who cut the power, and nothing else would tell.
    fn notify(&self, notice: &Notice, paused: bool, now: i64) {
        let notification = notification(notice, self.router.is_some(), now);
        if paused && notice.target != Target::Home {
            tracing::info!("Notifications are paused: {}", notification.body.en);
            return;
        }
        self.outbox.post(notification);
    }

    async fn announce(&self, notice: Notice, now: i64) {
        if notice.lost {
            tracing::warn!(severity = notice.severity.as_str(), "{}", notice.detail);
        } else {
            tracing::info!("{}", notice.detail);
        }
        let event = Event {
            source: "link".into(),
            camera: notice.target.camera().map(str::to_owned),
            zone: None,
            kind: if notice.lost { EventKind::Offline } else { EventKind::Online },
            confidence: 1.0,
            at: now,
            severity: notice.severity,
            detail: Some(notice.detail),
            picture: None,
        };
        if self.bus.send(event).await.is_err() {
            tracing::error!("The event bus is closed: a link event is lost");
        }
    }
}

/// The notification of a lost link or of its return. Both share the outage's incident: a channel that can edit
/// closes the message about the loss.
fn notification(notice: &Notice, router: bool, now: i64) -> Notification {
    let gap = span(now - notice.since);
    let severity = match notice.severity {
        events::Severity::Info => Severity::Info,
        events::Severity::High => Severity::Warning,
        events::Severity::Critical => Severity::Critical,
    };
    let (title, body) = match (&notice.target, notice.lost) {
        (Target::Home, true) => (
            Text::new("No link to the home", "Sin conexión con la casa", "Нет связи с домом"),
            if router {
                Text::new(
                    format!("Every camera and the router have been silent for {}: the link or the power at home is gone.", gap.en),
                    format!("Todas las cámaras y el router callan desde hace {}: en casa se cortó la conexión o la luz.", gap.es),
                    format!("Все камеры и роутер молчат уже {}: дома пропала связь или электричество.", gap.ru),
                )
            } else {
                Text::new(
                    format!("Every camera has been silent for {}: the link or the power at home is gone.", gap.en),
                    format!("Todas las cámaras callan desde hace {}: en casa se cortó la conexión o la luz.", gap.es),
                    format!("Все камеры молчат уже {}: дома пропала связь или электричество.", gap.ru),
                )
            },
        ),
        (Target::Home, false) => (
            Text::new("The link to the home is back", "Volvió la conexión con la casa", "Связь с домом вернулась"),
            Text::new(
                format!("The cameras answer again after {} of silence.", gap.en),
                format!("Las cámaras responden de nuevo tras {} de silencio.", gap.es),
                format!("Камеры снова отвечают после {} тишины.", gap.ru),
            ),
        ),
        (Target::Camera(name), true) => (
            Text::new(format!("Camera {name} is lost"), format!("Se perdió la cámara {name}"), format!("Камера {name} пропала")),
            Text::new(
                format!("Camera {name} has sent nothing for {}.", gap.en),
                format!("La cámara {name} no envía nada desde hace {}.", gap.es),
                format!("Камера {name} ничего не присылает уже {}.", gap.ru),
            ),
        ),
        (Target::Camera(name), false) => (
            Text::new(format!("Camera {name} is back"), format!("Volvió la cámara {name}"), format!("Камера {name} вернулась")),
            Text::new(
                format!("Camera {name} answers again after {} of silence.", gap.en),
                format!("La cámara {name} responde de nuevo tras {} de silencio.", gap.es),
                format!("Камера {name} снова отвечает после {} тишины.", gap.ru),
            ),
        ),
        (Target::Router, true) => (
            Text::new("The router is lost", "Se perdió el router", "Роутер пропал"),
            Text::new(
                format!("The router hasn't answered in the tunnel for {}.", gap.en),
                format!("El router no responde en el túnel desde hace {}.", gap.es),
                format!("Роутер не отвечает в туннеле уже {}.", gap.ru),
            ),
        ),
        (Target::Router, false) => (
            Text::new("The router is back", "Volvió el router", "Роутер вернулся"),
            Text::new(
                format!("The router answers again after {} of silence.", gap.en),
                format!("El router responde de nuevo tras {} de silencio.", gap.es),
                format!("Роутер снова отвечает после {} тишины.", gap.ru),
            ),
        ),
    };
    let mut notification = Notification::new(severity, title, body, now);
    notification.incident = Some(format!("link:{}:{}", notice.target.key(), notice.since));
    notification.closes = !notice.lost;
    notification
}

/// `45 s`, `3 min 5 s`, `2 h 4 min` in every language.
fn span(ms: i64) -> Text {
    let seconds = ms.max(0) / 1000;
    let say = |s: &str, min: &str, h: &str| match seconds {
        0..60 => format!("{seconds} {s}"),
        60..3600 => format!("{} {min} {} {s}", seconds / 60, seconds % 60),
        _ => format!("{} {h} {} {min}", seconds / 3600, seconds % 3600 / 60),
    };
    Text::new(say("s", "min", "h"), say("s", "min", "h"), say("с", "мин", "ч"))
}
