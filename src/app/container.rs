use std::path::PathBuf;
use std::sync::Arc;

use tokio::sync::mpsc;

use crate::entities::{alarm_trigger, arming, audit, delivery, event, incident, segment, service_state, session};
use crate::features::{
    advance_mode::AdvanceMode,
    arm::Arm,
    deliver_notification::{DeliverNotification, Route},
    disarm::Disarm,
    handle_event::HandleEvent,
    health::CheckHealth,
    keep_signing_key::KeepSigningKey,
    pause_alerts::PauseAlerts,
    report_event::ReportEvent,
    resume_guard::ResumeGuard,
    serve_metrics::ServeMetrics,
    set_alarm_triggers::SetAlarmTriggers,
    show_alarm_triggers::ShowAlarmTriggers,
    show_mode::ShowMode,
    snapshot_database::SnapshotDatabase,
    stop_service::StopService,
};
use crate::shared::infra::bucket::Bucket;
use crate::shared::infra::config::{AlarmTrigger, Config, TelegramRole};
use crate::shared::infra::db::{self, Backend, Db};
use crate::shared::infra::events::{self, EventKind, EventReceiver, EventSender, Source};
use crate::shared::infra::metrics::Metrics;
use crate::shared::infra::notify::telegram::Telegram;
use crate::shared::infra::notify::webhook::Webhook;
use crate::shared::infra::notify::{Inbound, Notifier, OutboxReceiver, Permission, Recipient, outbox};
use crate::shared::infra::sources::local;
use crate::shared::infra::streams::{NoStreams, StreamControl};
use crate::shared::lib::sign::Signer;

use super::commands::{Commands, Senders};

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
    /// Only for SQLite with a bucket and `database.snapshot_hours` above 0.
    pub snapshot_database: Option<Arc<SnapshotDatabase>>,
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
            &alarm_trigger::MIGRATIONS[..],
            &audit::MIGRATIONS[..],
            &event::MIGRATIONS[..],
            &delivery::MIGRATIONS[..],
            &incident::MIGRATIONS[..],
            &segment::MIGRATIONS[..],
            &session::MIGRATIONS[..],
            &service_state::MIGRATIONS[..],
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
        let streams: Arc<dyn StreamControl> = Arc::new(NoStreams);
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
            .map(|token| Arc::new(Telegram::new(token)));
        let mut routes = Vec::new();
        let mut senders = Senders::new();
        for user in &config.telegram.users {
            let Some(id) = user.id else { continue };
            let language = user.language.unwrap_or(notify.language);
            let permission = match user.role {
                TelegramRole::Admin => Permission::Control,
                TelegramRole::Viewer => Permission::Watch,
            };
            senders.insert(("telegram", id.to_string()), (permission, language));
            if let Some(telegram) = &telegram {
                let channel: Arc<dyn Notifier> = telegram.clone();
                routes.push(Route { channel, recipient: Recipient { address: id.to_string(), language }, min_severity: user.min_severity });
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
        let snapshot_database = match (db.backend(), bucket, config.database.snapshot_hours > 0.0) {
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

        let arm = Arc::new(Arm::new(db.clone(), delays.clone(), streams.clone(), metrics.clone()));
        let disarm = Arc::new(Disarm::new(db.clone(), delays.clone(), streams.clone(), metrics.clone()));
        let pause_alerts = Arc::new(PauseAlerts::new(db.clone()));
        let show_mode = Arc::new(ShowMode::new(db.clone()));
        let commands = Arc::new(Commands {
            arm: arm.clone(),
            disarm: disarm.clone(),
            pause_alerts: pause_alerts.clone(),
            show_mode: show_mode.clone(),
            signer: signer.clone(),
            senders,
        });

        Ok(Self {
            check_health: Arc::new(CheckHealth::new(version)),
            arm,
            disarm,
            pause_alerts,
            show_mode,
            show_alarm_triggers: Arc::new(ShowAlarmTriggers::new(db.clone(), default_triggers.clone())),
            set_alarm_triggers: Arc::new(SetAlarmTriggers::new(db.clone(), default_triggers.clone())),
            advance_mode: Arc::new(AdvanceMode::new(db.clone(), delays.clone(), metrics.clone(), outbox.clone(), signer.clone())),
            handle_event: Arc::new(HandleEvent::new(db.clone(), delays, metrics.clone(), outbox, signer, default_triggers)),
            report_event: Arc::new(ReportEvent::new(local_inbox)),
            resume_guard: Arc::new(ResumeGuard::new(db.clone(), version, streams.clone(), metrics.clone())),
            stop_service: Arc::new(StopService::new(db.clone(), streams)),
            serve_metrics: Arc::new(ServeMetrics::new(metrics)),
            deliver_notification: Arc::new(DeliverNotification::new(db, routes)),
            outbox: Some(outbox_receiver),
            commands,
            inbox: Some(inbox),
            inbox_sender,
            telegram,
            snapshot_database,
            bus: Some(events::bus()),
            sources: vec![Box::new(local_source)],
        })
    }
}
