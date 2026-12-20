use std::collections::HashMap;
use std::sync::Arc;

use tokio::sync::mpsc;

use crate::entities::audit::Actor;
use crate::entities::session::Role;
use crate::features::{arm, calibrate_sound, disarm, pause_alerts, set_sound_threshold, show_mode};
use crate::shared::infra::notify::{Command, Inbound, Input, Language, Permission, Text};
use crate::shared::lib::errors::AppError;
use crate::shared::lib::sign::Signer;
use crate::shared::lib::time::now_ms;

/// Who may talk to the service on a channel: (channel, sender) to what they may do and their language.
pub type Senders = HashMap<(&'static str, String), (Permission, Language)>;

/// Maps the commands and button presses of every two-way channel to the features, as `routes.rs` maps HTTP: a
/// press in Telegram and a button in the web app run the same action.
pub struct Commands {
    pub arm: Arc<arm::Arm>,
    pub disarm: Arc<disarm::Disarm>,
    pub pause_alerts: Arc<pause_alerts::PauseAlerts>,
    pub show_mode: Arc<show_mode::ShowMode>,
    pub calibrate_sound: Arc<calibrate_sound::CalibrateSound>,
    pub set_sound_threshold: Arc<set_sound_threshold::SetSoundThreshold>,
    pub signer: Arc<Signer>,
    pub senders: Senders,
}

impl Commands {
    /// Answers each command apart, so a slow one never holds up the next.
    pub async fn run(self: Arc<Self>, mut inbox: mpsc::Receiver<Inbound>) {
        while let Some(inbound) = inbox.recv().await {
            let commands = self.clone();
            tokio::spawn(async move {
                let answer = commands.answer(inbound.channel, &inbound.sender, inbound.input).await;
                let _ = inbound.reply.send(answer);
            });
        }
    }

    async fn answer(&self, channel: &'static str, sender: &str, input: Input) -> String {
        let Some(&(permission, language)) = self.senders.get(&(channel, sender.to_owned())) else {
            tracing::warn!(channel, sender, "A stranger sent a command: refused");
            return "Sentinela doesn't know you. / Sentinela no te conoce. / Sentinela вас не знает.".into();
        };
        let command = match input {
            Input::Text(text) => Command::parse_text(&text),
            Input::Button(token) => match self.signer.verify(&token, now_ms() / 1000) {
                Ok(payload) => Command::parse_payload(&payload),
                Err(why) => {
                    tracing::warn!(channel, sender, "A button refused: {why}");
                    let text = Text::new(
                        "This button no longer works: use /status.",
                        "Este botón ya no funciona: usa /status.",
                        "Эта кнопка больше не работает: отправьте /status.",
                    );
                    return text.get(language).to_owned();
                }
            },
        };
        let Some(command) = command else {
            let text = Text::new(
                "Commands: /arm, /disarm, /mute [minutes], /status, /calibrate [minutes | apply].",
                "Comandos: /arm, /disarm, /mute [minutos], /status, /calibrate [minutos | apply].",
                "Команды: /arm, /disarm, /mute [минуты], /status, /calibrate [минуты | apply].",
            );
            return text.get(language).to_owned();
        };
        if changes_the_guard(&command) && permission != Permission::Control {
            tracing::warn!(channel, sender, ?command, "A viewer tried to control the guard: refused");
            let text = Text::new("You may only watch.", "Solo puedes mirar.", "Вам можно только смотреть.");
            return text.get(language).to_owned();
        }
        tracing::info!(channel, sender, ?command, "Command");
        let role = match permission {
            Permission::Control => Role::Admin,
            Permission::Watch => Role::Viewer,
        };
        let result = match command {
            Command::Arm => arm::command(&self.arm, Actor::Bot, role).await,
            Command::Disarm => disarm::command(&self.disarm, Actor::Bot, role).await,
            Command::Mute { minutes } => pause_alerts::command(&self.pause_alerts, Actor::Bot, role, minutes).await,
            Command::Status => show_mode::command(&self.show_mode).await,
            Command::Calibrate { minutes } => calibrate_sound::command(&self.calibrate_sound, Actor::Bot, role, minutes).await,
            Command::CalibrateApply => set_sound_threshold::command(&self.set_sound_threshold, Actor::Bot, role).await,
            Command::Snapshots | Command::Ack => Ok(Text::new(
                "Not yet: this comes with the bot.",
                "Todavía no: llega con el bot.",
                "Пока нет: это появится вместе с ботом.",
            )),
        };
        match result {
            Ok(text) => text.get(language).to_owned(),
            Err(AppError::Refused(why) | AppError::Rejected(why)) => {
                let why = why.get(language);
                Text::new(format!("Can't: {why}."), format!("No se puede: {why}."), format!("Не получилось: {why}."))
                    .get(language)
                    .to_owned()
            }
            Err(AppError::Forbidden(why)) => {
                tracing::warn!(channel, sender, "A command refused: {why}");
                Text::new("You may only watch.", "Solo puedes mirar.", "Вам можно только смотреть.").get(language).to_owned()
            }
            // A refusal in English only: the sender gets a plain answer in their language, the log keeps why.
            Err(error @ (AppError::Conflict(_) | AppError::InvalidInput(_) | AppError::NotFound(_) | AppError::Unauthorized(_))) => {
                tracing::warn!(channel, sender, "A command refused: {error}");
                Text::new("Can't do that now.", "No se puede ahora.", "Сейчас это не получится.").get(language).to_owned()
            }
            Err(error) => {
                tracing::error!(channel, "A command failed: {error}");
                Text::new("Something broke: see the log.", "Algo falló: mira el registro.", "Что-то сломалось: смотрите журнал.")
                    .get(language)
                    .to_owned()
            }
        }
    }
}

/// Commands that change something, so only those who control the guard may send them.
fn changes_the_guard(command: &Command) -> bool {
    matches!(command, Command::Arm | Command::Disarm | Command::Mute { .. } | Command::Calibrate { .. } | Command::CalibrateApply)
}
