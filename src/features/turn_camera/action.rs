use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::entities::audit::{self, Actor, AuditEntry};
use crate::entities::camera::Camera;
use crate::entities::session::{self, Role};
use crate::shared::infra::db::Db;
use crate::shared::infra::onvif::{Onvif, OnvifTarget};
use crate::shared::infra::scene::SceneChanges;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

/// How fast the camera turns, from 0 to 1 of its top speed. A Tapo C210 turns about 10° a second at this speed,
/// evenly both ways. Faster, it overshoots and turns one way further than the other.
const SPEED: f32 = 0.3;
/// How long one step turns: about 12° left or right on a Tapo C210, and 10° up or down.
const STEP: Duration = Duration::from_millis(1200);
/// How long a move lasts without another request: the web app repeats the move while the button stays pressed, so
/// a release that never came stops the camera after this. The camera itself stops a moment later at the latest.
pub const HOLD: Duration = Duration::from_millis(1500);
/// What the camera adds to [HOLD] to stop by itself, when even the stop can't reach it.
const CAMERA_TIMEOUT: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Up => "up",
            Self::Down => "down",
        }
    }

    /// The pan and tilt of ONVIF's velocity space: right and up are positive.
    fn velocity(self) -> (f32, f32) {
        match self {
            Self::Left => (-SPEED, 0.0),
            Self::Right => (SPEED, 0.0),
            Self::Up => (0.0, SPEED),
            Self::Down => (0.0, -SPEED),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Turn {
    /// A short turn that stops by itself.
    Step(Direction),
    /// Turns while the button stays pressed: each repeat keeps it going for [HOLD] more.
    Move(Direction),
    Stop,
}

/// The move under way on each camera. Each request takes a new number, so a late timer stops only its own move.
#[derive(Default)]
struct Moves {
    serial: u64,
    current: HashMap<String, (u64, Option<Direction>)>,
}

/// Turns a camera through ONVIF for an admin, in any mode. The journal notes each step and each move with who asked
/// and where from, and the detectors hear that the view changed after each step, move, and stop.
pub struct TurnCamera {
    db: Db,
    cameras: Vec<Camera>,
    onvif: Arc<Onvif>,
    scene: SceneChanges,
    moves: Arc<Mutex<Moves>>,
}

impl TurnCamera {
    pub fn new(db: Db, cameras: Vec<Camera>, onvif: Arc<Onvif>, scene: SceneChanges) -> Self {
        Self { db, cameras, onvif, scene, moves: Arc::default() }
    }

    /// `user` is who asked on that channel: a Telegram ID for the bot and the web app.
    pub async fn run(&self, actor: Actor, role: Role, user: &str, name: &str, turn: Turn) -> Result<(), AppError> {
        session::require_admin(role)?;
        let camera =
            self.cameras.iter().find(|camera| camera.name == name).ok_or_else(|| AppError::NotFound(format!("no camera {name}")))?;
        if !camera.enabled {
            return Err(AppError::Conflict(format!("camera {name} is off")));
        }
        let target = camera.onvif.as_ref().ok_or_else(|| AppError::Conflict(format!("camera {name} doesn't turn")))?;
        let unavailable = |error: String| AppError::Unavailable(format!("camera {name} didn't turn: {error}"));
        let (serial, renewed) = self.begin(name, turn);
        match turn {
            Turn::Step(direction) => {
                self.journal(actor, user, name, direction, "step").await?;
                let (pan, tilt) = direction.velocity();
                let turned = self.onvif.turn(target, pan, tilt, STEP).await;
                self.scene.changed(name);
                if let Err(error) = turned {
                    self.stop_later(name, target);
                    return Err(unavailable(error));
                }
                tokio::time::sleep(STEP).await;
                let stopped = self.onvif.stop(target).await;
                self.scene.changed(name);
                stopped.map_err(unavailable)?;
            }
            Turn::Move(direction) => {
                if !renewed {
                    self.journal(actor, user, name, direction, "move").await?;
                }
                let (pan, tilt) = direction.velocity();
                let turned = self.onvif.turn(target, pan, tilt, HOLD + CAMERA_TIMEOUT).await;
                self.scene.changed(name);
                if let Err(error) = turned {
                    self.stop_later(name, target);
                    return Err(unavailable(error));
                }
                self.stop_unless_renewed(name, target, serial);
            }
            Turn::Stop => {
                let stopped = self.onvif.stop(target).await;
                self.scene.changed(name);
                stopped.map_err(unavailable)?;
            }
        }
        Ok(())
    }

    /// Takes a new number for the camera's move. True when a move the same way was already under way.
    fn begin(&self, name: &str, turn: Turn) -> (u64, bool) {
        let mut moves = self.moves.lock().expect("the moves' lock holds");
        moves.serial += 1;
        let serial = moves.serial;
        let direction = match turn {
            Turn::Move(direction) => Some(direction),
            Turn::Step(_) | Turn::Stop => None,
        };
        let previous = moves.current.insert(name.to_owned(), (serial, direction));
        let renewed = direction.is_some() && previous.is_some_and(|(_, before)| before == direction);
        (serial, renewed)
    }

    /// A turn that failed may still have reached the camera, which then must not run on: one more stop, without
    /// keeping the answer waiting for a camera that may not answer at all.
    fn stop_later(&self, name: &str, target: &OnvifTarget) {
        let (onvif, name, target) = (self.onvif.clone(), name.to_owned(), target.clone());
        tokio::spawn(async move {
            if onvif.stop(&target).await.is_ok() {
                tracing::info!(camera = name, "A turn failed, but the stop after it went through");
            }
        });
    }

    /// Stops the camera after [HOLD] unless another request for it came meanwhile.
    fn stop_unless_renewed(&self, name: &str, target: &OnvifTarget, serial: u64) {
        let (onvif, scene, moves) = (self.onvif.clone(), self.scene.clone(), self.moves.clone());
        let (name, target) = (name.to_owned(), target.clone());
        tokio::spawn(async move {
            tokio::time::sleep(HOLD).await;
            {
                let mut moves = moves.lock().expect("the moves' lock holds");
                if moves.current.get(&name).is_none_or(|(current, _)| *current != serial) {
                    return;
                }
                moves.current.remove(&name);
            }
            tracing::warn!(camera = name, "No release came for the turn: stopped");
            if let Err(error) = onvif.stop(&target).await {
                tracing::warn!(camera = name, "Can't stop the turn: {error}");
            }
            scene.changed(&name);
        });
    }

    async fn journal(&self, actor: Actor, user: &str, name: &str, direction: Direction, how: &str) -> Result<(), AppError> {
        let detail = Some(format!("{name} {} {how}, user {user}", direction.as_str()));
        let mut tx = self.db.begin().await?;
        audit::create(&mut tx, &AuditEntry { at: now_ms(), actor, action: "turn", from_mode: None, to_mode: None, detail }).await?;
        tx.commit().await?;
        tracing::info!(actor = actor.as_str(), user, camera = name, direction = direction.as_str(), how, "Camera turned");
        Ok(())
    }
}
