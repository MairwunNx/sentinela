//! The guard's state machine, as a pure function: the features feed it commands and save what it returns.

use crate::entities::arming::model::{ArmingState, Mode};
use crate::shared::lib::text::Text;

/// What can change the mode.
#[derive(Debug, Clone)]
pub enum Command {
    Arm,
    Disarm,
    /// Time passes: a delay may end.
    Tick,
    /// Someone is inside: a person, an opened door. `zone` decides between the entry delay and the alarm.
    Intrusion {
        camera: Option<String>,
        zone: Option<String>,
    },
}

/// The delays from the config.
#[derive(Debug, Clone)]
pub struct Delays {
    pub exit_ms: i64,
    pub entry_ms: i64,
    pub entry_zones: Vec<String>,
}

/// The next state, `Ok(None)` when the command changes nothing, or why it's refused, in every language.
pub fn next(state: &ArmingState, command: &Command, now: i64, delays: &Delays) -> Result<Option<ArmingState>, Text> {
    let to = |mode: Mode, deadline: Option<i64>, trigger: Option<String>| ArmingState {
        mode,
        since: now,
        deadline,
        pause_until: state.pause_until,
        trigger,
    };
    Ok(match (state.mode, command) {
        (Mode::Disarmed, Command::Arm) if delays.exit_ms == 0 => Some(to(Mode::Armed, None, None)),
        (Mode::Disarmed, Command::Arm) => Some(to(Mode::Arming, Some(now + delays.exit_ms), None)),
        (_, Command::Arm) => {
            return Err(Text::new("the guard is on already", "la vigilancia ya está activada", "охрана уже включена"));
        }
        (Mode::Disarmed, Command::Disarm) => {
            return Err(Text::new("the guard is off already", "la vigilancia ya está desactivada", "охрана уже снята"));
        }
        // Disarming also ends a pause: the next arming starts with notifications on.
        (_, Command::Disarm) => Some(ArmingState { pause_until: None, ..to(Mode::Disarmed, None, None) }),
        (Mode::Arming, Command::Tick) if state.deadline.is_none_or(|deadline| now >= deadline) => Some(to(Mode::Armed, None, None)),
        (Mode::EntryDelay, Command::Tick) if state.deadline.is_none_or(|deadline| now >= deadline) => {
            Some(to(Mode::Alarm, None, state.trigger.clone()))
        }
        (Mode::Armed, Command::Intrusion { camera, zone }) => {
            let trigger = Some([camera.as_deref(), zone.as_deref()].into_iter().flatten().collect::<Vec<_>>().join("/"))
                .filter(|text| !text.is_empty());
            let entry = zone.as_ref().is_some_and(|zone| delays.entry_zones.contains(zone));
            if entry && delays.entry_ms > 0 {
                Some(to(Mode::EntryDelay, Some(now + delays.entry_ms), trigger))
            } else {
                Some(to(Mode::Alarm, None, trigger))
            }
        }
        // An entry zone's delay runs on: an intrusion elsewhere cuts it short.
        (Mode::EntryDelay, Command::Intrusion { zone, .. }) if !zone.as_ref().is_some_and(|zone| delays.entry_zones.contains(zone)) => {
            Some(to(Mode::Alarm, None, state.trigger.clone()))
        }
        _ => None,
    })
}
