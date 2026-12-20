use crate::shared::infra::events::{Event, EventKind, Severity};
use crate::shared::infra::sources::local::LocalInbox;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

/// Sends an event by hand through the `local` source, as a detector would.
pub struct ReportEvent {
    inbox: LocalInbox,
}

pub struct Report {
    pub kind: EventKind,
    pub camera: Option<String>,
    pub zone: Option<String>,
    pub confidence: Option<f32>,
}

impl ReportEvent {
    pub fn new(inbox: LocalInbox) -> Self {
        Self { inbox }
    }

    pub async fn run(&self, report: Report) -> Result<(), AppError> {
        let confidence = report.confidence.unwrap_or(1.0);
        if !(0.0..=1.0).contains(&confidence) {
            return Err(AppError::InvalidInput("confidence is from 0 to 1".into()));
        }
        let event = Event {
            source: "local".into(),
            camera: report.camera,
            zone: report.zone,
            kind: report.kind,
            confidence,
            at: now_ms(),
            severity: Severity::Info,
            detail: None,
            picture: None,
        };
        if self.inbox.send(event).await { Ok(()) } else { Err(AppError::Conflict("the local source has stopped".into())) }
    }
}
