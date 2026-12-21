use std::sync::Arc;

use tokio::sync::mpsc;

use crate::entities::audit::Actor;
use crate::entities::session::Role;
use crate::features::take_snapshot::CameraButtons;
use crate::features::turn_camera::{Direction, Turn};
use crate::features::{
    acknowledge_alarm, arm, calibrate_sound, choose_language, disarm, export_clip, list_recipients, pause_alerts, recognize_sender,
    send_incident_stills, set_alarm_triggers, set_sound_threshold, show_alarm_triggers, show_calibration, show_mode, take_snapshot,
    turn_camera,
};
use crate::shared::infra::notify::{Answer, Attachment, AttachmentKind, Button, Command, Inbound, Input, Language, Part, Reply, Text};
use crate::shared::lib::errors::AppError;
use crate::shared::lib::sign::Signer;
use crate::shared::lib::time::now_ms;

/// The siren `/tone` sends, to set as the chat's notification sound: Telegram takes an MP3 of up to 5 seconds.
const SIREN: &[u8] = include_bytes!("../../assets/siren.mp3");
/// How long a button under an answer works.
const BUTTON_MS: i64 = 24 * 60 * 60 * 1000;

/// The bot's commands for its menu and `/help`, in the order they show: the name, its sign, and what it does.
pub fn menu() -> Vec<(&'static str, &'static str, Text)> {
    vec![
        (
            "status",
            "📊",
            Text::new(
                "the guard's mode and who notifications miss",
                "el estado de la vigilancia y a quién no llegan los avisos",
                "режим охраны и кому не доходят уведомления",
            ),
        ),
        ("arm", "🛡", Text::new("arm", "activar la vigilancia", "поставить на охрану")),
        ("disarm", "🔓", Text::new("disarm", "desactivar la vigilancia", "снять с охраны")),
        (
            "snap",
            "📸",
            Text::new(
                "a picture of every camera, or /snap <camera>",
                "una foto de cada cámara, o /snap <cámara>",
                "снимки всех камер или /snap <камера>",
            ),
        ),
        (
            "clip",
            "🎞",
            Text::new(
                "the last minutes: /clip [camera] [minutes]",
                "los últimos minutos: /clip [cámara] [minutos]",
                "последние минуты: /clip [камера] [минуты]",
            ),
        ),
        ("live", "📺", Text::new("live video in the app", "vídeo en directo en la app", "живое видео в приложении")),
        ("archive", "🗂", Text::new("the recordings in the app", "las grabaciones en la app", "записи в приложении")),
        (
            "mute",
            "🔇",
            Text::new(
                "pause the alerts: /mute [minutes], /mute 0 ends it",
                "pausar los avisos: /mute [minutos], /mute 0 la quita",
                "пауза уведомлений: /mute [минуты], /mute 0 — снять",
            ),
        ),
        ("triggers", "🎯", Text::new("what raises the alarm", "qué dispara la alarma", "что поднимает тревогу")),
        ("calibrate", "🎧", Text::new("the sound thresholds", "los umbrales de sonido", "пороги звука")),
        ("tone", "🔔", Text::new("a siren for this chat's sound", "una sirena como sonido del chat", "сирена для звука этого чата")),
        ("language", "🌐", Text::new("your language", "tu idioma", "ваш язык")),
        ("help", "❓", Text::new("this help", "esta ayuda", "эта справка")),
    ]
}

/// The keyboard under the chat: each key's label in every language and the command it sends.
fn keys() -> Vec<Vec<(Text, &'static str)>> {
    vec![
        vec![(Text::new("🛡 Arm", "🛡 Activar", "🛡 На охрану"), "/arm"), (Text::new("🔓 Disarm", "🔓 Desactivar", "🔓 Снять"), "/disarm")],
        vec![(Text::new("📊 Status", "📊 Estado", "📊 Статус"), "/status"), (Text::new("📸 Snapshots", "📸 Fotos", "📸 Снимки"), "/snap")],
        vec![
            (Text::new("🔇 Pause 15 min", "🔇 Pausa 15 min", "🔇 Пауза 15 мин"), "/mute 15"),
            (Text::new("📺 Live", "📺 En directo", "📺 Живое видео"), "/live"),
        ],
        vec![(Text::new("🌐 Language", "🌐 Idioma", "🌐 Язык"), "/language"), (Text::new("❓ Help", "❓ Ayuda", "❓ Помощь"), "/help")],
    ]
}

fn keyboard() -> Vec<Vec<Text>> {
    keys().into_iter().map(|row| row.into_iter().map(|(label, _)| label).collect()).collect()
}

/// The command behind a key's label, in any language.
fn pressed_key(text: &str) -> Option<&'static str> {
    let text = text.trim();
    keys()
        .into_iter()
        .flatten()
        .find(|(label, _)| [&label.en, &label.es, &label.ru].iter().any(|label| *label == text))
        .map(|(_, command)| command)
}

/// `/help`: every command with what it does, and buttons for the usual next steps.
fn help() -> Answer {
    let line = |language: fn(&Text) -> &String, dash: &str| {
        menu().iter().map(|(name, sign, about)| format!("{sign} /{name} {dash} {}", language(about))).collect::<Vec<_>>().join("\n")
    };
    let text = Text::new(
        format!("🛡 Sentinela guards your home while you're away and writes here.\n\n{}", line(|text| &text.en, "–")),
        format!("🛡 Sentinela vigila tu casa mientras no estás y te escribe aquí.\n\n{}", line(|text| &text.es, "–")),
        format!("🛡 Sentinela охраняет дом, пока вас нет, и пишет сюда.\n\n{}", line(|text| &text.ru, "—")),
    );
    let buttons = vec![
        vec![
            Button::press(Text::new("📊 Status", "📊 Estado", "📊 Статус"), "status"),
            Button::press(Text::new("📸 Snapshots", "📸 Fotos", "📸 Снимки"), "snapshots"),
        ],
        vec![
            Button::press(Text::new("🎯 Triggers", "🎯 Disparadores", "🎯 Триггеры"), "triggers"),
            Button::press(Text::new("🌐 Language", "🌐 Idioma", "🌐 Язык"), "language"),
        ],
    ];
    Answer::part(Part::text(text).with_buttons(buttons))
}

/// The label of the menu button that opens the web app.
pub fn app_button() -> Text {
    Text::new("Open", "Abrir", "Открыть")
}

/// Maps the commands and button presses of every two-way channel to the features, as `routes.rs` maps HTTP: a
/// press in Telegram and a button in the web app run the same action.
pub struct Commands {
    pub recognize_sender: Arc<recognize_sender::RecognizeSender>,
    pub choose_language: Arc<choose_language::ChooseLanguage>,
    pub list_recipients: Arc<list_recipients::ListRecipients>,
    pub acknowledge_alarm: Arc<acknowledge_alarm::AcknowledgeAlarm>,
    pub arm: Arc<arm::Arm>,
    pub disarm: Arc<disarm::Disarm>,
    pub pause_alerts: Arc<pause_alerts::PauseAlerts>,
    pub show_mode: Arc<show_mode::ShowMode>,
    pub calibrate_sound: Arc<calibrate_sound::CalibrateSound>,
    pub show_calibration: Arc<show_calibration::ShowCalibration>,
    pub set_sound_threshold: Arc<set_sound_threshold::SetSoundThreshold>,
    pub show_alarm_triggers: Arc<show_alarm_triggers::ShowAlarmTriggers>,
    pub set_alarm_triggers: Arc<set_alarm_triggers::SetAlarmTriggers>,
    pub take_snapshot: Arc<take_snapshot::TakeSnapshot>,
    pub export_clip: Arc<export_clip::ExportClip>,
    pub send_incident_stills: Arc<send_incident_stills::SendIncidentStills>,
    pub turn_camera: Arc<turn_camera::TurnCamera>,
    pub signer: Arc<Signer>,
    /// The enabled cameras, for `/snap` and `/clip`.
    pub cameras: Vec<CameraButtons>,
    /// `web.public_url`: `/live` opens the web app there, on the live video.
    pub web_url: Option<String>,
    /// `detection.calibration_minutes`, for the button under `/calibrate`.
    pub calibration_minutes: u32,
}

/// Who sent a command.
struct Asker<'a> {
    id: &'a str,
    name: String,
    role: Role,
}

impl Commands {
    /// Answers each command apart, so a slow one never holds up the next.
    pub async fn run(self: Arc<Self>, mut inbox: mpsc::Receiver<Inbound>) {
        while let Some(inbound) = inbox.recv().await {
            let commands = self.clone();
            tokio::spawn(async move {
                let reply = commands.answer(inbound.channel, &inbound.sender, inbound.username.as_deref(), inbound.input).await;
                let _ = inbound.reply.send(reply);
            });
        }
    }

    async fn answer(&self, channel: &'static str, sender: &str, username: Option<&str>, input: Input) -> Reply {
        let recognized = match self.recognize_sender.run(channel, sender, username).await {
            Ok(recognized) => recognized,
            Err(error) => {
                tracing::error!(channel, "Can't tell who wrote: {error}");
                return Reply { answer: Answer::text(broke()), language: Language::En };
            }
        };
        let Some(known) = recognized else {
            let text = Text::same("Sentinela doesn't know you. / Sentinela no te conoce. / Sentinela вас не знает.");
            return Reply { answer: Answer::text(text), language: Language::En };
        };
        let mut language = known.language;
        let command = match input {
            Input::Text(text) => Command::parse_text(pressed_key(&text).unwrap_or(&text)),
            Input::Button(token) => match self.signer.verify(&token, now_ms() / 1000) {
                Ok(payload) => Command::parse_payload(&payload),
                Err(why) => {
                    tracing::warn!(channel, sender, "A button refused: {why}");
                    let text = Text::new(
                        "This button no longer works: use /status.",
                        "Este botón ya no funciona: usa /status.",
                        "Эта кнопка больше не работает: отправьте /status.",
                    );
                    return Reply { answer: Answer::text(text), language };
                }
            },
        };
        let Some(command) = command else {
            return Reply { answer: help(), language };
        };
        if changes_something(&command) && known.role != Role::Admin {
            tracing::warn!(channel, sender, ?command, "A viewer tried to change something: refused");
            return Reply { answer: Answer::text(only_watch()), language };
        }
        tracing::info!(channel, sender, ?command, "Command");
        let from = Asker { id: sender, name: known.name, role: known.role };
        let chosen = match &command {
            Command::Language { language } => *language,
            _ => None,
        };
        let mut answer = match self.dispatch(&from, command).await {
            Ok(mut answer) => {
                // A new language: this answer and the keyboard under the chat already speak it.
                if let Some(chosen) = chosen {
                    language = chosen;
                    answer.parts.push(
                        Part::text(Text::new("⌨️ The keys are below.", "⌨️ Las teclas están abajo.", "⌨️ Кнопки — внизу."))
                            .with_keyboard(keyboard()),
                    );
                }
                answer
            }
            Err(error) => Answer::text(refusal(channel, sender, error)),
        };
        let expires = (now_ms() + BUTTON_MS) / 1000;
        for payload in answer.payloads_mut() {
            *payload = self.signer.sign(payload, expires);
        }
        Reply { answer, language }
    }

    async fn dispatch(&self, from: &Asker<'_>, command: Command) -> Result<Answer, AppError> {
        let (actor, role) = (Actor::Bot, from.role);
        match command {
            Command::Start => {
                let hello = Part::text(Text::new(
                    format!("👋 Hello, {}. Alerts come here from now on. The keys below do the usual things.", from.name),
                    format!("👋 Hola, {}. Los avisos llegan aquí a partir de ahora. Las teclas de abajo hacen lo habitual.", from.name),
                    format!("👋 Здравствуйте, {}. Теперь тревоги приходят сюда. Кнопки внизу — для частых действий.", from.name),
                ))
                .with_keyboard(keyboard());
                let mut answer = help();
                answer.parts.insert(0, hello);
                Ok(answer)
            }
            Command::Help => {
                let mut answer = help();
                // The keyboard comes back with the help, in case it was hidden.
                answer.parts.insert(
                    0,
                    Part::text(Text::new("⌨️ The keys are below.", "⌨️ Las teclas están abajo.", "⌨️ Кнопки — внизу."))
                        .with_keyboard(keyboard()),
                );
                Ok(answer)
            }
            Command::Arm { force } => arm::command(&self.arm, actor, role, force).await,
            Command::Disarm { incident } => disarm::command(&self.disarm, actor, role, &from.name, incident).await.map(Answer::text),
            Command::Mute { minutes, incident } => {
                pause_alerts::command(&self.pause_alerts, actor, role, minutes, incident).await.map(Answer::text)
            }
            Command::Status => {
                let mut answer = show_mode::command(&self.show_mode, role).await?;
                if let (Some(silent), Some(part)) = (list_recipients::command(&self.list_recipients).await?, answer.parts.first_mut()) {
                    part.text = Text::join(&[part.text.clone(), silent], "\n");
                }
                Ok(answer)
            }
            Command::Snapshots { camera } => {
                take_snapshot::command(&self.take_snapshot, actor, from.id, &self.cameras, camera.as_deref()).await
            }
            Command::Clip { camera, minutes } => {
                let camera = camera.or_else(|| self.cameras.first().map(|camera| camera.name.clone()));
                let camera = camera.ok_or_else(|| AppError::NotFound("no camera is on".into()))?;
                export_clip::command(&self.export_clip, actor, from.id, &camera, minutes).await
            }
            Command::Turn { camera, direction } => {
                let direction = match direction.as_str() {
                    "left" => Direction::Left,
                    "right" => Direction::Right,
                    "up" => Direction::Up,
                    _ => Direction::Down,
                };
                self.turn_camera.run(actor, role, from.id, &camera, Turn::Step(direction)).await?;
                // The new picture takes the place of the one the arrows sit under.
                take_snapshot::command(&self.take_snapshot, actor, from.id, &self.cameras, Some(&camera)).await.map(Answer::editing)
            }
            Command::Stills { since } => send_incident_stills::command(&self.send_incident_stills, since).await,
            Command::Ack { since } => acknowledge_alarm::command(&self.acknowledge_alarm, actor, from.id, &from.name, since).await,
            Command::CalibrationView => show_calibration::command(&self.show_calibration, self.calibration_minutes).await,
            Command::Calibrate { minutes } => calibrate_sound::command(&self.calibrate_sound, actor, role, minutes).await.map(Answer::text),
            Command::CalibrateApply => set_sound_threshold::command(&self.set_sound_threshold, actor, role, None).await.map(Answer::text),
            Command::CalibrateSet { camera, threshold_db } => {
                set_sound_threshold::command(&self.set_sound_threshold, actor, role, Some((camera, threshold_db))).await.map(Answer::text)
            }
            Command::Triggers => show_alarm_triggers::command(&self.show_alarm_triggers).await,
            Command::Toggle { kind } => set_alarm_triggers::command(&self.set_alarm_triggers, actor, role, &kind).await,
            Command::Language { language } => match from.id.parse() {
                Ok(id) => choose_language::command(&self.choose_language, id, language).await,
                Err(_) => Err(AppError::InvalidInput(format!("{} isn't a Telegram ID", from.id))),
            },
            Command::Tone => {
                let file = Attachment { kind: AttachmentKind::Audio, name: "sentinela-siren.mp3".into(), bytes: SIREN.to_vec() };
                Ok(Answer::part(Part::file(
                    Text::new(
                        "Make it this chat's sound: tap the file and choose “Save for notifications”, then in the chat's profile open Notifications → Sound. An alarm then rings with the siren.",
                        "Hazlo el sonido de este chat: toca el archivo y elige «Guardar para notificaciones», luego en el perfil del chat abre Notificaciones → Sonido. Así la alarma suena con la sirena.",
                        "Сделайте его звуком этого чата: нажмите на файл и выберите «Сохранить для уведомлений», затем в профиле чата откройте «Уведомления → Звук». Тогда тревога зазвучит сиреной.",
                    ),
                    file,
                )))
            }
            Command::Live => Ok(self.open(Text::new("📺 Live video", "📺 Vídeo en directo", "📺 Живое видео"), "/")),
            Command::Archive => Ok(self.open(Text::new("🗂 Recordings", "🗂 Grabaciones", "🗂 Записи"), "/?view=archive")),
        }
    }

    /// A button that opens the web app at `path` inside the chat. A view goes in the query: Telegram takes the hash
    /// for its launch data.
    fn open(&self, label: Text, path: &str) -> Answer {
        let Some(url) = &self.web_url else {
            return Answer::text(Text::new(
                "📺 The web app has no address yet. To open it here:\n\n\
                 1. Publish Sentinela's port 8080 over HTTPS, say, through a Cloudflare Tunnel or a reverse proxy.\n\
                 2. Put that address in sentinela.toml:\n   [web]\n   public_url = \"https://sec.example.com\"\n\
                 3. Restart Sentinela, and /live opens the live video.\n\n\
                 Details: https://github.com/MairwunNx/sentinela/wiki/Web",
                "📺 La web aún no tiene dirección. Para abrirla aquí:\n\n\
                 1. Publica el puerto 8080 de Sentinela por HTTPS, por ejemplo con un Cloudflare Tunnel o un proxy inverso.\n\
                 2. Pon esa dirección en sentinela.toml:\n   [web]\n   public_url = \"https://sec.example.com\"\n\
                 3. Reinicia Sentinela, y /live abre el vídeo en directo.\n\n\
                 Detalles: https://github.com/MairwunNx/sentinela/wiki/Web",
                "📺 У веб-приложения ещё нет адреса. Чтобы открыть его здесь:\n\n\
                 1. Опубликуйте порт 8080 Sentinela по HTTPS, например через Cloudflare Tunnel или обратный прокси.\n\
                 2. Впишите этот адрес в sentinela.toml:\n   [web]\n   public_url = \"https://sec.example.com\"\n\
                 3. Перезапустите Sentinela — и /live откроет живое видео.\n\n\
                 Подробнее: https://github.com/MairwunNx/sentinela/wiki/Web",
            ));
        };
        let text = Text::new("Opens in Telegram:", "Se abre en Telegram:", "Откроется в Telegram:");
        Answer::part(Part::text(text).with_buttons(vec![vec![Button::Open { label, url: format!("{url}{path}") }]]))
    }
}

/// Commands that change something, so only an admin may send them.
fn changes_something(command: &Command) -> bool {
    matches!(
        command,
        Command::Arm { .. }
            | Command::Disarm { .. }
            | Command::Mute { .. }
            | Command::Calibrate { .. }
            | Command::CalibrateApply
            | Command::CalibrateSet { .. }
            | Command::Triggers
            | Command::Toggle { .. }
            | Command::Turn { .. }
    )
}

fn only_watch() -> Text {
    Text::new("You may only watch.", "Solo puedes mirar.", "Вам можно только смотреть.")
}

fn broke() -> Text {
    Text::new("Something broke: see the log.", "Algo falló: mira el registro.", "Что-то сломалось: смотрите журнал.")
}

/// A failed command as the sender reads it.
fn refusal(channel: &str, sender: &str, error: AppError) -> Text {
    match error {
        AppError::Refused(why) | AppError::Rejected(why) => {
            Text::new(format!("Can't: {}.", why.en), format!("No se puede: {}.", why.es), format!("Не получилось: {}.", why.ru))
        }
        AppError::Forbidden(why) => {
            tracing::warn!(channel, sender, "A command refused: {why}");
            only_watch()
        }
        // A refusal in English only: the sender gets a plain answer in their language, the log keeps why.
        error @ (AppError::Conflict(_) | AppError::InvalidInput(_) | AppError::NotFound(_) | AppError::Unauthorized(_)) => {
            tracing::warn!(channel, sender, "A command refused: {error}");
            Text::new("Can't do that now.", "No se puede ahora.", "Сейчас это не получится.")
        }
        error @ (AppError::Unavailable(_) | AppError::Upstream(_)) => {
            tracing::warn!(channel, sender, "A command failed: {error}");
            Text::new(
                "A camera or a service didn't answer: try again in a minute.",
                "Una cámara o un servicio no respondió: prueba en un minuto.",
                "Камера или сервис не ответили: попробуйте через минуту.",
            )
        }
        AppError::Db(error) => {
            tracing::error!(channel, "A command failed: {error}");
            broke()
        }
    }
}
