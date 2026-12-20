use super::super::model::ArmingState;
use crate::shared::infra::notify::Severity;

/// Whether a pause keeps a notification of `severity` from the people now. A pause silences warnings and news,
/// never a CRITICAL alert: an alarm, a home gone silent, a sound with someone moving after it.
pub fn mutes(state: &ArmingState, severity: Severity, now: i64) -> bool {
    severity < Severity::Critical && state.pause_until.is_some_and(|until| now < until)
}
