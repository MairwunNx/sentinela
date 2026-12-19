use std::path::Path;
use std::sync::Arc;

use crate::entities::{arming, audit, event, incident, segment, service_state, session};
use crate::features::{
    advance_mode::AdvanceMode, arm::Arm, disarm::Disarm, handle_event::HandleEvent, health::CheckHealth, pause_alerts::PauseAlerts,
    report_event::ReportEvent, resume_guard::ResumeGuard, serve_metrics::ServeMetrics, show_mode::ShowMode, stop_service::StopService,
};
use crate::shared::infra::config::Config;
use crate::shared::infra::db::{self, Db};
use crate::shared::infra::events::{self, EventKind, EventReceiver, EventSender, Source};
use crate::shared::infra::metrics::Metrics;
use crate::shared::infra::notify::{LogNotifier, Notifier};
use crate::shared::infra::sources::local;
use crate::shared::infra::streams::{NoStreams, StreamControl};

/// The composition root: wires the layers bottom up, shared, entities, features.
pub struct Container {
    pub check_health: Arc<CheckHealth>,
    pub arm: Arc<Arm>,
    pub disarm: Arc<Disarm>,
    pub pause_alerts: Arc<PauseAlerts>,
    pub show_mode: Arc<ShowMode>,
    pub advance_mode: Arc<AdvanceMode>,
    pub handle_event: Arc<HandleEvent>,
    pub report_event: Arc<ReportEvent>,
    pub resume_guard: Arc<ResumeGuard>,
    pub stop_service: Arc<StopService>,
    pub serve_metrics: Arc<ServeMetrics>,
    /// The bus and the sources that feed it, for `app` to start.
    pub bus: Option<(EventSender, EventReceiver)>,
    pub sources: Vec<Box<dyn Source>>,
}

impl Container {
    /// Opens the database, brings its schema up to date, and builds every action.
    pub fn new(config: &Config) -> Result<Self, String> {
        let path = Path::new(&config.storage.data_dir).join("sentinela.db");
        let db = Db::open(&path).map_err(|error| format!("Can't open {}: {error}", path.display()))?;
        let migrations: Vec<&db::Migration> = [
            &arming::MIGRATIONS[..],
            &audit::MIGRATIONS[..],
            &event::MIGRATIONS[..],
            &incident::MIGRATIONS[..],
            &segment::MIGRATIONS[..],
            &session::MIGRATIONS[..],
            &service_state::MIGRATIONS[..],
        ]
        .into_iter()
        .flatten()
        .collect();
        let migrated = db::migrate(&db, &migrations).map_err(|error| format!("Can't migrate {}: {error}", path.display()))?;
        tracing::info!(database = %path.display(), applied = migrated.applied.len(), "Database ready");
        if !migrated.newer.is_empty() {
            tracing::warn!(migrations = migrated.newer.join(", "), "A newer version ran on this database: its additions stay untouched");
        }

        let metrics =
            Arc::new(Metrics::new(arming::Mode::ALL.map(arming::Mode::as_str).to_vec(), EventKind::ALL.map(EventKind::as_str).to_vec()));
        let streams: Arc<dyn StreamControl> = Arc::new(NoStreams);
        let notifier: Arc<dyn Notifier> = Arc::new(LogNotifier);
        let (local_source, local_inbox) = local::local();
        let delays = arming::Delays {
            exit_ms: i64::from(config.arming.exit_delay_seconds) * 1000,
            entry_ms: i64::from(config.arming.entry_delay_seconds) * 1000,
            entry_zones: config.arming.entry_zones.clone(),
        };
        let version = env!("CARGO_PKG_VERSION");

        Ok(Self {
            check_health: Arc::new(CheckHealth::new(version)),
            arm: Arc::new(Arm::new(db.clone(), delays.clone(), streams.clone(), metrics.clone())),
            disarm: Arc::new(Disarm::new(db.clone(), delays.clone(), streams.clone(), metrics.clone())),
            pause_alerts: Arc::new(PauseAlerts::new(db.clone())),
            show_mode: Arc::new(ShowMode::new(db.clone())),
            advance_mode: Arc::new(AdvanceMode::new(db.clone(), delays.clone(), metrics.clone(), notifier.clone())),
            handle_event: Arc::new(HandleEvent::new(db.clone(), delays, metrics.clone(), notifier.clone())),
            report_event: Arc::new(ReportEvent::new(local_inbox)),
            resume_guard: Arc::new(ResumeGuard::new(db.clone(), version, streams.clone(), metrics.clone(), notifier)),
            stop_service: Arc::new(StopService::new(db, streams)),
            serve_metrics: Arc::new(ServeMetrics::new(metrics)),
            bus: Some(events::bus()),
            sources: vec![Box::new(local_source)],
        })
    }
}
