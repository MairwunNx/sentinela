use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{mpsc, watch};

use crate::entities::camera::Camera;
use crate::entities::link::LinkBoard;
use crate::entities::segment::{Clipper, Stream, UsageBoard};
use crate::entities::{
    alarm_ack, alarm_trigger, arming, audit, calibration, chat_user, delivery, event, incident, incident_clip, incident_still, segment,
    service_state, session, sound_threshold, user_language,
};
use crate::features::{
    acknowledge_alarm::AcknowledgeAlarm,
    advance_mode::AdvanceMode,
    arm::Arm,
    authenticate::Authenticate,
    begin_browser_sign_in::BeginBrowserSignIn,
    calibrate_sound::CalibrateSound,
    check_link::CheckLink,
    choose_language::ChooseLanguage,
    deliver_notification::{DeliverNotification, Route},
    detect_motion::{DetectMotion, MotionSettings},
    detect_people::{DetectPeople, PeopleSettings},
    detect_sound::DetectSound,
    disarm::Disarm,
    export_clip::ExportClip,
    finish_browser_sign_in::FinishBrowserSignIn,
    follow_incidents::{FollowIncidents, Timing},
    handle_event::{Buttons, HandleEvent, Pictures, Rules},
    health::CheckHealth,
    keep_signing_key::KeepSigningKey,
    list_cameras::ListCameras,
    list_incidents::ListIncidents,
    list_recipients::ListRecipients,
    list_recordings::ListRecordings,
    pause_alerts::PauseAlerts,
    pin_recordings::PinRecordings,
    play_recording::PlayRecording,
    recognize_sender::RecognizeSender,
    record_video::{RecordVideo, Target},
    report_event::ReportEvent,
    resume_guard::ResumeGuard,
    send_heartbeat::SendHeartbeat,
    send_incident_stills::SendIncidentStills,
    serve_metrics::ServeMetrics,
    serve_segment::ServeSegment,
    set_alarm_triggers::SetAlarmTriggers,
    set_sound_threshold::SetSoundThreshold,
    show_alarm_triggers::ShowAlarmTriggers,
    show_calibration::ShowCalibration,
    show_me::ShowMe,
    show_mode::ShowMode,
    show_status::ShowStatus,
    show_still::ShowStill,
    sign_in_mini_app::SignInMiniApp,
    sign_out::SignOut,
    snapshot_database::SnapshotDatabase,
    stop_service::StopService,
    store_recordings::{Limits, StoreRecordings},
    store_stills::StoreStills,
    take_snapshot::{CameraButtons, TakeSnapshot},
    turn_camera::TurnCamera,
    watch_live::WatchLive,
};
use crate::shared::api::rate_limit::Limit;
use crate::shared::infra::activity::Activity;
use crate::shared::infra::bucket::Bucket;
use crate::shared::infra::config::{self, AlarmTrigger, Config};
use crate::shared::infra::db::{self, Backend, Db};
use crate::shared::infra::detector::Detector;
use crate::shared::infra::detector::onnx::OnnxDetector;
use crate::shared::infra::events::{self, EventKind, EventReceiver, EventSender, Source};
use crate::shared::infra::go2rtc::Go2rtc;
use crate::shared::infra::heartbeat::Heartbeat;
use crate::shared::infra::media::Media;
use crate::shared::infra::metrics::Metrics;
use crate::shared::infra::notify::telegram::Telegram;
use crate::shared::infra::notify::webhook::Webhook;
use crate::shared::infra::notify::{Inbound, Notifier, OutboxReceiver, Recipient, outbox};
use crate::shared::infra::onvif::Onvif;
use crate::shared::infra::remux::Remux;
use crate::shared::infra::scene::SceneChanges;
use crate::shared::infra::snapshots::Snapshots;
use crate::shared::infra::sources::local;
use crate::shared::infra::streams::{Go2rtcStreams, NoStreams, StreamControl};
use crate::shared::infra::telegram_login::TelegramOidc;
use crate::shared::lib::rate_limit::RateLimit;
use crate::shared::lib::sign::Signer;

use super::commands::Commands;

/// Sign-in attempts in a minute: from one address, and from all together.
const SIGN_INS_PER_ADDRESS: u32 = 10;
const SIGN_INS_IN_ALL: u32 = 60;

/// The composition root: wires the layers bottom up, shared, entities, features.
pub struct Container {
    pub check_health: Arc<CheckHealth>,
    pub arm: Arc<Arm>,
    pub disarm: Arc<Disarm>,
    pub pause_alerts: Arc<PauseAlerts>,
    pub show_mode: Arc<ShowMode>,
    pub show_alarm_triggers: Arc<ShowAlarmTriggers>,
    pub set_alarm_triggers: Arc<SetAlarmTriggers>,
    pub advance_mode: Arc<AdvanceMode>,
    pub handle_event: Arc<HandleEvent>,
    pub follow_incidents: Arc<FollowIncidents>,
    pub report_event: Arc<ReportEvent>,
    pub resume_guard: Arc<ResumeGuard>,
    pub stop_service: Arc<StopService>,
    pub serve_metrics: Arc<ServeMetrics>,
    pub deliver_notification: Arc<DeliverNotification>,
    /// What the features notify, for the delivery to take.
    pub outbox: Option<OutboxReceiver>,
    /// The commands of every two-way channel, and the channels that bring them.
    pub commands: Arc<Commands>,
    pub inbox: Option<mpsc::Receiver<Inbound>>,
    pub inbox_sender: mpsc::Sender<Inbound>,
    pub telegram: Option<Arc<Telegram>>,
    /// Who of `telegram.users` notifications reach: the start logs those they don't.
    pub list_recipients: Arc<ListRecipients>,
    pub authenticate: Arc<Authenticate>,
    pub sign_in_mini_app: Arc<SignInMiniApp>,
    pub begin_browser_sign_in: Arc<BeginBrowserSignIn>,
    pub finish_browser_sign_in: Arc<FinishBrowserSignIn>,
    pub sign_out: Arc<SignOut>,
    pub show_me: Arc<ShowMe>,
    pub choose_language: Arc<ChooseLanguage>,
    pub list_cameras: Arc<ListCameras>,
    pub list_incidents: Arc<ListIncidents>,
    pub take_snapshot: Arc<TakeSnapshot>,
    pub watch_live: Arc<WatchLive>,
    pub turn_camera: Arc<TurnCamera>,
    /// What tells the detectors that a camera's view changed.
    pub scene: SceneChanges,
    pub list_recordings: Arc<ListRecordings>,
    pub export_clip: Arc<ExportClip>,
    pub play_recording: Arc<PlayRecording>,
    pub serve_segment: Arc<ServeSegment>,
    pub pin_recordings: Arc<PinRecordings>,
    /// The recorder, its streams, and the switch that tells when the home is guarded: only with go2rtc.
    pub record_video: Option<(Arc<RecordVideo>, Vec<Target>, watch::Receiver<bool>)>,
    pub store_recordings: Arc<StoreRecordings>,
    pub store_stills: Arc<StoreStills>,
    pub show_still: Arc<ShowStill>,
    pub show_status: Arc<ShowStatus>,
    /// The limit on sign-in attempts.
    pub sign_in_limit: Limit,
    /// The link check and how often it runs.
    pub check_link: (Arc<CheckLink>, Duration),
    /// The heartbeat and its period, when `link.heartbeat_url` is set.
    pub send_heartbeat: Option<(Arc<SendHeartbeat>, Duration)>,
    /// Only for SQLite with a bucket and `database.snapshot_hours` above 0.
    pub snapshot_database: Option<Arc<SnapshotDatabase>>,
    /// The detectors, while `[detection]` and go2rtc have them on.
    pub detect_motion: Option<Arc<DetectMotion>>,
    pub detect_sound: Option<Arc<DetectSound>>,
    pub detect_people: Option<Arc<DetectPeople>>,
    pub calibrate_sound: Arc<CalibrateSound>,
    pub show_calibration: Arc<ShowCalibration>,
    pub set_sound_threshold: Arc<SetSoundThreshold>,
    /// The bus and the sources that feed it, for `app` to start.
    pub bus: Option<(EventSender, EventReceiver)>,
    pub sources: Vec<Box<dyn Source>>,
}

impl Container {
    /// Connects to the database, brings its schema up to date, and builds every action.
    pub async fn new(config: &Config) -> Result<Self, String> {
        let url = config.database.url.as_deref().expect("the config's check fills in the database's URL");
        let password = config.database.password.as_ref().map(|password| password.expose());
        let db = Db::connect(url, password).await.map_err(|error| format!("Can't open the database: {error}"))?;
        let migrations: Vec<&db::Migration> = [
            &arming::MIGRATIONS[..],
            &alarm_ack::MIGRATIONS[..],
            &alarm_trigger::MIGRATIONS[..],
            &audit::MIGRATIONS[..],
            &calibration::MIGRATIONS[..],
            &chat_user::MIGRATIONS[..],
            &event::MIGRATIONS[..],
            &delivery::MIGRATIONS[..],
            &incident::MIGRATIONS[..],
            &incident_clip::MIGRATIONS[..],
            &incident_still::MIGRATIONS[..],
            &segment::MIGRATIONS[..],
            &session::MIGRATIONS[..],
            &service_state::MIGRATIONS[..],
            &sound_threshold::MIGRATIONS[..],
            &user_language::MIGRATIONS[..],
        ]
        .into_iter()
        .flatten()
        .collect();
        let migrated = db::migrate(&db, &migrations).await.map_err(|error| format!("Can't migrate the database: {error}"))?;
        tracing::info!(database = db.backend().as_str(), applied = migrated.applied.len(), "Database ready");
        if !migrated.newer.is_empty() {
            tracing::warn!(migrations = migrated.newer.join(", "), "A newer version ran on this database: its additions stay untouched");
        }

        let metrics =
            Arc::new(Metrics::new(arming::Mode::ALL.map(arming::Mode::as_str).to_vec(), EventKind::ALL.map(EventKind::as_str).to_vec()));
        let watched: Vec<Camera> = config
            .cameras
            .iter()
            .filter(|camera| camera.enabled)
            .map(|camera| Camera::from_config(camera, &config.camera_account))
            .collect();
        let turning: Vec<String> = watched.iter().filter(|camera| camera.ptz).map(|camera| camera.name.clone()).collect();
        let link = &config.link;
        let stream_names = watched.iter().flat_map(|camera| camera.streams.clone()).collect();
        let streams: Arc<dyn StreamControl> = match &config.go2rtc.url {
            Some(url) => Arc::new(Go2rtcStreams::new(Go2rtc::new(url), stream_names)),
            None => Arc::new(NoStreams::new()),
        };
        let router: Option<IpAddr> =
            link.router.as_deref().map(|router| router.parse().expect("the config's check takes only an IP address"));
        let board = Arc::new(LinkBoard::new(watched.iter().map(|camera| camera.name.clone()).collect(), router.is_some()));
        let (bus, bus_out) = events::bus();
        let signing_key = KeepSigningKey::new(db.clone()).run().await.map_err(|error| format!("Can't keep the signing key: {error}"))?;
        let signer = Arc::new(Signer::new(signing_key.as_bytes()));
        let (outbox, outbox_receiver) = outbox();
        let notify = &config.notify;
        let telegram = config
            .telegram
            .bot_token
            .as_ref()
            .map(|token| token.expose().trim())
            .filter(|token| !token.is_empty())
            .map(|token| Arc::new(Telegram::new(token, PathBuf::from(&config.storage.data_dir).join("telegram"))));
        let mut routes = Vec::new();
        for user in &config.telegram.users {
            let language = user.language.unwrap_or(notify.language);
            // A username stands for the ID it binds to at the first word: the delivery looks it up.
            let address = match (user.id, &user.username) {
                (Some(id), _) => id.to_string(),
                (None, Some(name)) => format!("@{name}"),
                (None, None) => continue,
            };
            if let Some(telegram) = &telegram {
                let channel: Arc<dyn Notifier> = telegram.clone();
                routes.push(Route { channel, recipient: Recipient { address, language }, min_severity: user.min_severity });
            }
        }
        if telegram.is_none() && !config.telegram.users.is_empty() {
            tracing::warn!("telegram.users are set, but no bot token: Telegram stays silent");
        }
        for webhook in &notify.webhooks {
            let channel: Arc<dyn Notifier> = Arc::new(Webhook::new(
                &webhook.name,
                &webhook.url,
                webhook.token.as_ref().map(|token| token.expose()),
                notify.web_url.as_deref(),
            ));
            let recipient = Recipient { address: webhook.name.clone(), language: webhook.language.unwrap_or(notify.language) };
            routes.push(Route { channel, recipient, min_severity: webhook.min_severity });
        }
        if routes.is_empty() {
            tracing::warn!("No channel for notifications: they reach only the log");
        }
        for route in &routes {
            tracing::info!(
                channel = route.channel.name(),
                language = route.recipient.language.as_str(),
                min_severity = route.min_severity.as_str(),
                "Notifications route"
            );
        }
        let (inbox_sender, inbox) = mpsc::channel(64);
        let (local_source, local_inbox) = local::local();
        let delays = arming::Delays {
            exit_ms: i64::from(config.arming.exit_delay_seconds) * 1000,
            entry_ms: i64::from(config.arming.entry_delay_seconds) * 1000,
            entry_zones: config.arming.entry_zones.clone(),
        };
        let version = env!("CARGO_PKG_VERSION");
        let default_triggers: Vec<EventKind> = config
            .alarm
            .triggers
            .iter()
            .map(|trigger| match trigger {
                AlarmTrigger::Motion => EventKind::Motion,
                AlarmTrigger::Person => EventKind::Person,
                AlarmTrigger::Sound => EventKind::Sound,
                AlarmTrigger::Contact => EventKind::Contact,
            })
            .collect();
        let bucket = Bucket::from_config(&config.storage)?;
        let data_dir = PathBuf::from(&config.storage.data_dir);
        let queue = data_dir.join("queue");
        let snapshot_database = match (db.backend(), bucket.clone(), config.database.snapshot_hours > 0.0) {
            (Backend::Sqlite, Some(bucket), true) => Some(Arc::new(SnapshotDatabase::new(
                db.clone(),
                bucket,
                PathBuf::from(&config.storage.data_dir),
                config.database.snapshot_hours,
                config.database.snapshot_keep,
            ))),
            (Backend::Sqlite, None, true) => {
                tracing::warn!("No bucket in [storage], so the database has no snapshots off the server");
                None
            }
            _ => None,
        };

        let arm = Arc::new(Arm::new(db.clone(), delays.clone(), streams.clone(), board.clone(), metrics.clone()));
        let disarm = Arc::new(Disarm::new(db.clone(), delays.clone(), streams.clone(), metrics.clone()));
        let pause_alerts = Arc::new(PauseAlerts::new(db.clone()));
        let show_mode = Arc::new(ShowMode::new(db.clone()));
        let detection = &config.detection;
        let media = config.go2rtc.rtsp_url.as_deref().map(|url| Arc::new(Media::new(url)));
        let scene = SceneChanges::new();
        let activity = Activity::new();
        let repeat_ms = i64::from(detection.repeat_seconds) * 1000;
        let detect_motion = media.clone().filter(|_| detection.motion).map(|media| {
            let settings = MotionSettings {
                fps: detection.fps,
                width: detection.width,
                height: detection.height,
                pixel_threshold: detection.pixel_threshold,
                min_area: detection.min_area_percent / 100.0,
                frames: detection.frames,
                light_change: detection.light_change_percent / 100.0,
                settle_ms: i64::from(detection.settle_seconds) * 1000,
                repeat_ms,
            };
            Arc::new(DetectMotion::new(db.clone(), watched.clone(), media, scene.clone(), activity.clone(), bus.clone(), settings))
        });
        let people = &config.people;
        let detect_people = media.clone().filter(|_| people.enabled && detect_motion.is_some()).and_then(|media| {
            let started = std::time::Instant::now();
            let load = || -> Result<Arc<dyn Detector>, String> {
                let detector = OnnxDetector::load(std::path::Path::new(&people.model), std::path::Path::new(&people.labels), people.input)?;
                Ok(Arc::new(detector))
            };
            // One model a camera lets cameras that move at once be looked at at once, each on a core of its own. One
            // shared model keeps it to one core, and the cameras take turns.
            let looked_at = watched.iter().filter(|camera| camera.enabled && camera.substream().is_some());
            let mut detectors: std::collections::HashMap<String, Arc<dyn Detector>> = std::collections::HashMap::new();
            let mut shared: Option<Arc<dyn Detector>> = None;
            for camera in looked_at {
                let detector = match &shared {
                    Some(detector) => Ok(detector.clone()),
                    None => load(),
                };
                match detector {
                    Ok(detector) => {
                        if !people.parallel {
                            shared = Some(detector.clone());
                        }
                        detectors.insert(camera.name.clone(), detector);
                    }
                    Err(error) => {
                        tracing::warn!("{error}: person detection is off");
                        return None;
                    }
                }
            }
            tracing::info!(
                model = people.model,
                input = people.input,
                parallel = people.parallel,
                models = if people.parallel { detectors.len() } else { detectors.len().min(1) },
                ms = started.elapsed().as_millis() as u64,
                "Person detection is on"
            );
            let settings = PeopleSettings {
                label: people.label.clone(),
                min_confidence: (people.confidence_percent / 100.0) as f32,
                fps: people.fps,
                width: people.width,
                height: people.height,
                hits: people.hits as usize,
                window: people.window as usize,
                watch_ms: i64::from(people.watch_seconds) * 1000,
                repeat_ms,
            };
            let snapshots = Arc::new(Snapshots::new(PathBuf::from(&config.storage.data_dir).join("snapshots")));
            Some(Arc::new(DetectPeople::new(
                db.clone(),
                watched.clone(),
                media,
                detectors,
                activity.clone(),
                snapshots,
                bus.clone(),
                settings,
            )))
        });
        let detect_sound = media.clone().filter(|_| detection.sound).map(|media| {
            Arc::new(DetectSound::new(db.clone(), watched.clone(), media, bus.clone(), detection.sound_threshold_db, repeat_ms))
        });
        let calibrate_sound = Arc::new(CalibrateSound::new(
            db.clone(),
            watched.clone(),
            media,
            outbox.clone(),
            detection.calibration_minutes,
            detection.sound_threshold_db,
        ));
        let set_sound_threshold = Arc::new(SetSoundThreshold::new(db.clone(), &watched));
        let show_calibration = Arc::new(ShowCalibration::new(db.clone(), &watched, detection.sound_threshold_db));
        let users = config.telegram.users.clone();
        let session_ttl_ms = i64::from(config.web.session_days) * 86_400_000;
        let oidc = match (&config.telegram.bot_token, &config.telegram.login_secret, &config.web.public_url) {
            (Some(token), Some(secret), Some(public_url)) => {
                let client_id = config::bot_id(token.expose()).expect("the config's check reads the bot's number");
                let redirect_uri = format!("{public_url}/api/auth/telegram/callback");
                tracing::info!(redirect_uri, "Sign-in in a browser is on");
                Some((Arc::new(TelegramOidc::new(client_id, secret.clone())), redirect_uri))
            }
            _ => None,
        };
        let cameras: Vec<Camera> = config.cameras.iter().map(|camera| Camera::from_config(camera, &config.camera_account)).collect();
        let go2rtc = config.go2rtc.url.as_deref().map(|url| Arc::new(Go2rtc::new(url)));
        let targets: Vec<Target> = watched
            .iter()
            .flat_map(|camera| {
                camera.streams.iter().enumerate().map(|(index, source)| Target {
                    camera: camera.name.clone(),
                    stream: if index == 0 { Stream::Main } else { Stream::Sub },
                    source: source.clone(),
                })
            })
            .collect();
        let record_video =
            go2rtc.clone().map(|go2rtc| (Arc::new(RecordVideo::new(db.clone(), go2rtc, queue.clone())), targets, streams.guarded()));
        let storage = &config.storage;
        let limits = Limits {
            buffer_ms: i64::from(config.recording.buffer_minutes) * 60_000,
            budget_bytes: (storage.budget_gb * 1e9) as i64,
            queue_bytes: (storage.upload_queue_gb * 1e9) as i64,
        };
        let retention_ms = i64::from(storage.incident_retention_days) * 86_400_000;
        let usage = Arc::new(UsageBoard::default());
        let take_snapshot = Arc::new(TakeSnapshot::new(db.clone(), cameras.clone(), go2rtc.clone()));
        let turn_camera = Arc::new(TurnCamera::new(db.clone(), cameras.clone(), Arc::new(Onvif::new()), scene.clone()));
        let clipper = Clipper::new(bucket.clone(), queue.clone(), data_dir.join("clips"), Arc::new(Remux::new("ffmpeg")));
        let export_clip = Arc::new(ExportClip::new(db.clone(), cameras.clone(), clipper.clone()));
        let serve_segment = Arc::new(ServeSegment::new(db.clone(), clipper.clone()));
        let show_alarm_triggers = Arc::new(ShowAlarmTriggers::new(db.clone(), default_triggers.clone()));
        let set_alarm_triggers = Arc::new(SetAlarmTriggers::new(db.clone(), default_triggers.clone()));
        let list_recipients = Arc::new(ListRecipients::new(db.clone(), users.clone()));
        let choose_language = Arc::new(ChooseLanguage::new(db.clone()));
        let commands = Arc::new(Commands {
            recognize_sender: Arc::new(RecognizeSender::new(db.clone(), users.clone(), notify.language, outbox.clone())),
            choose_language: choose_language.clone(),
            list_recipients: list_recipients.clone(),
            acknowledge_alarm: Arc::new(AcknowledgeAlarm::new(db.clone(), outbox.clone(), signer.clone(), turning.clone())),
            arm: arm.clone(),
            disarm: disarm.clone(),
            pause_alerts: pause_alerts.clone(),
            show_mode: show_mode.clone(),
            calibrate_sound: calibrate_sound.clone(),
            show_calibration: show_calibration.clone(),
            set_sound_threshold: set_sound_threshold.clone(),
            show_alarm_triggers: show_alarm_triggers.clone(),
            set_alarm_triggers: set_alarm_triggers.clone(),
            take_snapshot: take_snapshot.clone(),
            export_clip: export_clip.clone(),
            send_incident_stills: Arc::new(SendIncidentStills::new(db.clone(), bucket.clone(), queue.clone())),
            turn_camera: turn_camera.clone(),
            signer: signer.clone(),
            cameras: watched.iter().map(|camera| CameraButtons { name: camera.name.clone(), ptz: camera.ptz }).collect(),
            web_url: config.web.public_url.clone(),
            calibration_minutes: detection.calibration_minutes,
        });
        let pictures = go2rtc.clone().map(|go2rtc| Pictures { go2rtc, cameras: watched.clone(), folder: data_dir.join("alerts") });
        let incidents = &config.incidents;
        let follow_incidents = Arc::new(FollowIncidents::new(
            db.clone(),
            outbox.clone(),
            clipper,
            signer.clone(),
            watched.iter().map(|camera| camera.name.clone()).collect(),
            data_dir.join("alerts"),
            Timing {
                window_ms: i64::from(incidents.window_seconds) * 1000,
                sound_follow_ms: i64::from(incidents.sound_follow_seconds) * 1000,
                sound_clip_ms: i64::from(incidents.sound_clip_seconds) * 1000,
                alarm_clip_ms: i64::from(incidents.alarm_clip_seconds) * 1000,
            },
            retention_ms,
        ));

        let stills_queue = queue.clone();
        Ok(Self {
            authenticate: Arc::new(Authenticate::new(db.clone(), users.clone())),
            sign_in_mini_app: Arc::new(SignInMiniApp::new(
                db.clone(),
                config.telegram.bot_token.clone(),
                users.clone(),
                i64::from(config.web.init_data_max_age_seconds),
                session_ttl_ms,
            )),
            begin_browser_sign_in: Arc::new(BeginBrowserSignIn::new(oidc.clone())),
            show_me: Arc::new(ShowMe::new(db.clone(), users.clone(), notify.language, oidc.is_some())),
            choose_language,
            finish_browser_sign_in: Arc::new(FinishBrowserSignIn::new(db.clone(), oidc, users, session_ttl_ms)),
            sign_out: Arc::new(SignOut::new(db.clone())),
            list_cameras: Arc::new(ListCameras::new(cameras.clone())),
            list_incidents: Arc::new(ListIncidents::new(db.clone())),
            take_snapshot,
            turn_camera,
            watch_live: Arc::new(WatchLive::new(db.clone(), cameras.clone(), go2rtc)),
            list_recordings: Arc::new(ListRecordings::new(db.clone())),
            export_clip,
            play_recording: Arc::new(PlayRecording::new(db.clone(), cameras.clone())),
            serve_segment,
            pin_recordings: Arc::new(PinRecordings::new(db.clone(), retention_ms)),
            record_video,
            store_stills: Arc::new(StoreStills::new(db.clone(), bucket.clone(), stills_queue.clone(), retention_ms)),
            show_still: Arc::new(ShowStill::new(db.clone(), bucket.clone(), queue.clone())),
            store_recordings: Arc::new(StoreRecordings::new(
                db.clone(),
                bucket,
                queue,
                limits,
                outbox.clone(),
                metrics.clone(),
                usage.clone(),
            )),
            show_status: Arc::new(ShowStatus::new(board.clone(), usage, limits.budget_bytes, limits.queue_bytes)),
            scene,
            sign_in_limit: Limit {
                limit: Arc::new(RateLimit::new(SIGN_INS_PER_ADDRESS, SIGN_INS_IN_ALL, 60_000)),
                client_ip_header: config.web.client_ip_header.clone(),
            },
            check_health: Arc::new(CheckHealth::new(version)),
            arm,
            disarm,
            pause_alerts,
            show_mode,
            show_alarm_triggers,
            set_alarm_triggers,
            advance_mode: Arc::new(AdvanceMode::new(
                db.clone(),
                delays.clone(),
                metrics.clone(),
                outbox.clone(),
                signer.clone(),
                turning.clone(),
            )),
            handle_event: Arc::new(HandleEvent::new(
                db.clone(),
                delays,
                metrics.clone(),
                outbox.clone(),
                Buttons { signer, turning },
                default_triggers,
                pictures,
                stills_queue,
                Rules {
                    window_ms: i64::from(config.incidents.window_seconds) * 1000,
                    sound_follow_ms: i64::from(config.incidents.sound_follow_seconds) * 1000,
                },
            )),
            follow_incidents,
            report_event: Arc::new(ReportEvent::new(local_inbox)),
            resume_guard: Arc::new(ResumeGuard::new(db.clone(), version, streams.clone(), metrics.clone())),
            check_link: (
                Arc::new(CheckLink::new(
                    db.clone(),
                    watched,
                    config.go2rtc.url.is_some(),
                    router,
                    Duration::from_secs(link.lost_seconds.into()),
                    streams.clone(),
                    board,
                    bus.clone(),
                    outbox.clone(),
                    metrics.clone(),
                )),
                Duration::from_secs(link.check_seconds.into()),
            ),
            send_heartbeat: link.heartbeat_url.clone().map(|url| {
                (Arc::new(SendHeartbeat::new(Heartbeat::new(url), metrics.clone())), Duration::from_secs(link.heartbeat_seconds.into()))
            }),
            stop_service: Arc::new(StopService::new(db.clone(), streams)),
            serve_metrics: Arc::new(ServeMetrics::new(metrics)),
            deliver_notification: Arc::new(DeliverNotification::new(db, routes)),
            outbox: Some(outbox_receiver),
            commands,
            inbox: Some(inbox),
            inbox_sender,
            telegram,
            list_recipients,
            snapshot_database,
            show_calibration,
            detect_motion,
            detect_sound,
            detect_people,
            calibrate_sound,
            set_sound_threshold,
            bus: Some((bus, bus_out)),
            sources: vec![Box::new(local_source)],
        })
    }
}
