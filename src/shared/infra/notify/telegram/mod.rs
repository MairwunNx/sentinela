//! The Telegram channel on frankenstein: alerts out, commands and button presses in through long polling, so no
//! port opens. Telegram's code lives here and nowhere else.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use frankenstein::AsyncTelegramApi;
use frankenstein::client_reqwest::Bot;
use frankenstein::input_media::{InputMedia, InputMediaPhoto, MediaGroupInputMedia};
use frankenstein::methods::{
    AnswerCallbackQueryParams, EditMessageCaptionParams, EditMessageMediaParams, EditMessageTextParams, GetUpdatesParams, SendAudioParams,
    SendMediaGroupParams, SendMessageParams, SendPhotoParams, SendVideoParams, SetChatMenuButtonParams, SetMyCommandsParams,
};
use frankenstein::types::{
    AllowedUpdate, BotCommand, InlineKeyboardButton, InlineKeyboardMarkup, KeyboardButton, MaybeInaccessibleMessage, MenuButton,
    MenuButtonWebApp, MessageEntity, ReplyKeyboardMarkup, ReplyMarkup, WebAppInfo,
};
use frankenstein::updates::{Update, UpdateContent};
use frankenstein::{Error, ParseMode};
use tokio::sync::{mpsc, oneshot};

use super::command::{Attachment, AttachmentKind, Button, Inbound, Input, Part, Reply};
use super::model::{
    ActionKind, Capabilities, Language, MediaKind, Notification, Notifier, NotifyError, Recipient, Sending, Severity, Text,
};
use crate::shared::lib::crypto::random_token;

/// Telegram's limits: a photo up to 10 MB, any other file up to 50 MB, a caption up to 1024 characters.
const PHOTO_BYTES: u64 = 10 * 1024 * 1024;
const FILE_BYTES: u64 = 50 * 1024 * 1024;
const CAPTION_CHARS: usize = 1024;
/// Photos in one album.
const ALBUM: usize = 10;
/// How long a command may take before the sender hears nothing back: a clip takes the longest.
const REPLY_WAIT: Duration = Duration::from_secs(120);

/// The bot. It never prints its token: the client's errors drop the URL that holds it.
pub struct Telegram {
    bot: Bot,
    /// Where a file waits for its upload: frankenstein uploads from a path.
    scratch: PathBuf,
}

impl Telegram {
    pub fn new(token: &str, scratch: PathBuf) -> Self {
        Self { bot: Bot::new(token), scratch }
    }

    /// Shows the commands in the menu of every chat, each in the language of the user's Telegram, and with `app`
    /// the menu button that opens the web app.
    pub async fn prepare(&self, commands: &[(&str, &str, Text)], app: Option<(Text, String)>) {
        for language in [None, Some(Language::En), Some(Language::Es), Some(Language::Ru)] {
            let list = commands
                .iter()
                .map(|(name, _, about)| BotCommand::builder().command(*name).description(about.get(language.unwrap_or_default())).build())
                .collect();
            let params = SetMyCommandsParams::builder()
                .commands(list)
                .maybe_language_code(language.map(|language| language.as_str().to_owned()))
                .build();
            if let Err(error) = self.bot.set_my_commands(&params).await {
                tracing::warn!("Telegram: can't set the commands' menu: {}", describe(&error));
            }
        }
        let menu = match app {
            Some((label, url)) => MenuButton::WebApp(MenuButtonWebApp { text: label.en.clone(), web_app: WebAppInfo { url } }),
            None => MenuButton::Commands,
        };
        let params = SetChatMenuButtonParams::builder().menu_button(menu).build();
        if let Err(error) = self.bot.set_chat_menu_button(&params).await {
            tracing::warn!("Telegram: can't set the menu button: {}", describe(&error));
        }
    }

    /// Reads commands and presses until the task stops, and hands each to `inbox`. Who may send what is the app's
    /// call: here every update goes in with its sender.
    pub async fn listen(self: Arc<Self>, inbox: mpsc::Sender<Inbound>) {
        let mut offset: Option<i64> = None;
        loop {
            let params = GetUpdatesParams::builder()
                .maybe_offset(offset)
                .timeout(50)
                .allowed_updates(vec![AllowedUpdate::Message, AllowedUpdate::CallbackQuery])
                .build();
            match self.bot.get_updates(&params).await {
                Ok(response) => {
                    for update in response.result {
                        offset = Some(i64::from(update.update_id) + 1);
                        self.take(update, &inbox).await;
                    }
                }
                Err(error) => {
                    tracing::warn!("Telegram: can't read updates: {}", describe(&error));
                    tokio::time::sleep(Duration::from_secs(5)).await;
                }
            }
        }
    }

    async fn take(self: &Arc<Self>, update: Update, inbox: &mpsc::Sender<Inbound>) {
        match update.content {
            UpdateContent::Message(message) => {
                // A command, or the label of a key of the keyboard under the chat.
                let (Some(text), Some(from)) = (message.text.clone(), message.from.as_ref()) else { return };
                let (reply, answer) = oneshot::channel();
                let inbound = Inbound {
                    channel: "telegram",
                    sender: from.id.to_string(),
                    username: from.username.clone(),
                    input: Input::Text(text),
                    reply,
                };
                if inbox.send(inbound).await.is_err() {
                    return;
                }
                let (telegram, chat) = (self.clone(), message.chat.id);
                tokio::spawn(async move {
                    let Ok(Ok(reply)) = tokio::time::timeout(REPLY_WAIT, answer).await else { return };
                    for part in &reply.answer.parts {
                        telegram.send_part(chat, part, reply.language).await;
                    }
                });
            }
            UpdateContent::CallbackQuery(query) => {
                let Some(data) = query.data.clone() else { return };
                let (reply, answer) = oneshot::channel();
                let inbound = Inbound {
                    channel: "telegram",
                    sender: query.from.id.to_string(),
                    username: query.from.username.clone(),
                    input: Input::Button(data),
                    reply,
                };
                if inbox.send(inbound).await.is_err() {
                    return;
                }
                let telegram = self.clone();
                let id = query.id.clone();
                let pressed = match &query.message {
                    Some(MaybeInaccessibleMessage::Message(message)) => Some(Pressed {
                        chat: message.chat.id,
                        message_id: message.message_id,
                        photo: message.photo.is_some(),
                        caption: message.caption.clone(),
                        caption_entities: message.caption_entities.clone(),
                        markup: message.reply_markup.as_deref().cloned(),
                    }),
                    Some(MaybeInaccessibleMessage::InaccessibleMessage(message)) => Some(Pressed {
                        chat: message.chat.id,
                        message_id: message.message_id,
                        photo: false,
                        caption: None,
                        caption_entities: None,
                        markup: None,
                    }),
                    None => None,
                };
                tokio::spawn(async move {
                    let Ok(Ok(reply)) = tokio::time::timeout(REPLY_WAIT, answer).await else { return };
                    telegram.answer_press(id, pressed, reply).await;
                });
            }
            _ => {}
        }
    }

    /// A short answer with nothing else shows as a toast. An answer that edits rewrites the pressed message with
    /// its first part, and the rest comes as new messages. A picture under a picture, such as a camera that turned,
    /// takes its place and keeps the message's caption and buttons.
    async fn answer_press(&self, id: String, pressed: Option<Pressed>, reply: Reply) {
        let Reply { answer, language } = reply;
        let mut parts = answer.parts.iter();
        let only = match answer.parts.as_slice() {
            [part] if part.files.is_empty() && part.buttons.is_empty() && part.keyboard.is_empty() && !answer.edit => {
                Some(part.text.get(language))
            }
            _ => None,
        };
        // A toast holds 200 characters: a longer answer goes to the chat.
        let toast = only.filter(|text| text.chars().count() <= 200).map(str::to_owned);
        let params = AnswerCallbackQueryParams::builder().callback_query_id(id).maybe_text(toast.clone()).build();
        if let Err(error) = self.bot.answer_callback_query(&params).await {
            tracing::warn!("Telegram: can't answer a press: {}", describe(&error));
        }
        if toast.is_some() {
            return;
        }
        let Some(pressed) = pressed else { return };
        let (chat, message_id) = (pressed.chat, pressed.message_id);
        if answer.edit
            && pressed.photo
            && let Some(Part { files, .. }) = answer.parts.first()
            && let [file] = files.as_slice()
            && file.kind == AttachmentKind::Photo
        {
            match self.replace_photo(&pressed, file).await {
                Ok(()) => {
                    parts.next();
                }
                Err(error) => tracing::warn!("Telegram: can't replace the picture, sending a new one: {}", describe(&error)),
            }
        } else if answer.edit
            && let Some(first) = answer.parts.first().filter(|part| part.files.is_empty())
        {
            parts.next();
            let params = EditMessageTextParams::builder()
                .chat_id(chat)
                .message_id(message_id)
                .text(first.text.get(language))
                .maybe_reply_markup(buttons(&first.buttons, language))
                .build();
            match self.bot.edit_message_text(&params).await {
                Ok(_) => {}
                Err(Error::Api(response)) if response.description.contains("message is not modified") => {}
                Err(error) => tracing::warn!("Telegram: can't rewrite the pressed message: {}", describe(&error)),
            }
        }
        for part in parts {
            self.send_part(chat, part, language).await;
        }
    }

    /// Puts a new photo into the pressed message, with the caption and the buttons it had.
    async fn replace_photo(&self, pressed: &Pressed, file: &Attachment) -> Result<(), Error> {
        let path = match self.stage(file).await {
            Ok(path) => path,
            Err(error) => {
                tracing::warn!("Telegram: can't stage {}: {error}", file.name);
                return Ok(());
            }
        };
        let photo = InputMediaPhoto::builder()
            .media(path.clone())
            .maybe_caption(pressed.caption.clone())
            .maybe_caption_entities(pressed.caption_entities.clone())
            .build();
        let params = EditMessageMediaParams::builder()
            .chat_id(pressed.chat)
            .message_id(pressed.message_id)
            .media(InputMedia::Photo(photo))
            .maybe_reply_markup(pressed.markup.clone())
            .build();
        let done = self.bot.edit_message_media(&params).await.map(|_| ());
        forget(&path).await;
        done
    }

    /// One part of an answer: a photo, a clip, or a sound with the text as its caption, an album of photos with the
    /// text after it, or a plain message.
    async fn send_part(&self, chat: i64, part: &Part, language: Language) {
        let text = part.text.get(language).to_owned();
        let markup = markup(part, language);
        let single = match part.files.as_slice() {
            [file] if text.chars().count() <= CAPTION_CHARS => Some(file),
            _ => None,
        };
        let result = match single {
            Some(file) => self.send_file(chat, file, text, markup).await,
            None => {
                for album in part.files.chunks(ALBUM) {
                    self.send_album(chat, album).await;
                }
                if text.is_empty() {
                    return;
                }
                let params = SendMessageParams::builder().chat_id(chat).text(text).maybe_reply_markup(markup).build();
                self.bot.send_message(&params).await.map(|_| ())
            }
        };
        if let Err(error) = result {
            tracing::warn!("Telegram: can't answer a command: {}", describe(&error));
        }
    }

    async fn send_file(&self, chat: i64, file: &Attachment, text: String, markup: Option<ReplyMarkup>) -> Result<(), Error> {
        let path = match self.stage(file).await {
            Ok(path) => path,
            Err(error) => {
                tracing::warn!("Telegram: can't stage {}: {error}", file.name);
                return Ok(());
            }
        };
        let sent = match file.kind {
            AttachmentKind::Photo => {
                let params = SendPhotoParams::builder().chat_id(chat).photo(path.clone()).caption(text).maybe_reply_markup(markup).build();
                self.bot.send_photo(&params).await.map(|_| ())
            }
            AttachmentKind::Video => {
                let params = SendVideoParams::builder()
                    .chat_id(chat)
                    .video(path.clone())
                    .caption(text)
                    .supports_streaming(true)
                    .maybe_reply_markup(markup)
                    .build();
                self.bot.send_video(&params).await.map(|_| ())
            }
            AttachmentKind::Audio => {
                let params = SendAudioParams::builder()
                    .chat_id(chat)
                    .audio(path.clone())
                    .caption(text)
                    .title(file.name.clone())
                    .performer("Sentinela")
                    .maybe_reply_markup(markup)
                    .build();
                self.bot.send_audio(&params).await.map(|_| ())
            }
        };
        forget(&path).await;
        sent
    }

    /// Up to 10 photos as one album, each captioned with its name.
    async fn send_album(&self, chat: i64, files: &[Attachment]) {
        let mut staged = Vec::new();
        for file in files {
            match self.stage(file).await {
                Ok(path) => staged.push((file, path)),
                Err(error) => tracing::warn!("Telegram: can't stage {}: {error}", file.name),
            }
        }
        let media = staged
            .iter()
            .map(|(file, path)| {
                let caption = file.name.rsplit_once('.').map_or(file.name.as_str(), |(stem, _)| stem).to_owned();
                MediaGroupInputMedia::Photo(InputMediaPhoto::builder().media(path.clone()).caption(caption).build())
            })
            .collect();
        let params = SendMediaGroupParams::builder().chat_id(chat).media(media).build();
        if let Err(error) = self.bot.send_media_group(&params).await {
            tracing::warn!("Telegram: can't send an album: {}", describe(&error));
        }
        for (_, path) in &staged {
            forget(path).await;
        }
    }

    /// Writes a file where the upload reads it, under a name nobody else takes.
    async fn stage(&self, file: &Attachment) -> Result<PathBuf, String> {
        let folder = self.scratch.join(random_token(8));
        tokio::fs::create_dir_all(&folder).await.map_err(|error| error.to_string())?;
        let path = folder.join(&file.name);
        tokio::fs::write(&path, &file.bytes).await.map_err(|error| error.to_string())?;
        Ok(path)
    }
}

/// The message a button sat under, as the press brings it.
struct Pressed {
    chat: i64,
    message_id: i32,
    photo: bool,
    caption: Option<String>,
    caption_entities: Option<Vec<MessageEntity>>,
    markup: Option<InlineKeyboardMarkup>,
}

/// Deletes a staged file and its folder.
async fn forget(path: &std::path::Path) {
    if let Some(folder) = path.parent() {
        let _ = tokio::fs::remove_dir_all(folder).await;
    }
}

/// The buttons under a part, or else the keyboard it brings.
fn markup(part: &Part, language: Language) -> Option<ReplyMarkup> {
    if let Some(buttons) = buttons(&part.buttons, language) {
        return Some(ReplyMarkup::InlineKeyboardMarkup(buttons));
    }
    if part.keyboard.is_empty() {
        return None;
    }
    let keyboard = part
        .keyboard
        .iter()
        .map(|row| row.iter().map(|label| KeyboardButton::builder().text(label.get(language)).build()).collect())
        .collect();
    Some(ReplyMarkup::ReplyKeyboardMarkup(
        ReplyKeyboardMarkup::builder().keyboard(keyboard).is_persistent(true).resize_keyboard(true).build(),
    ))
}

/// The rows of buttons of an answer: a press brings back its signed payload, an `Open` starts the web app.
fn buttons(rows: &[Vec<Button>], language: Language) -> Option<InlineKeyboardMarkup> {
    if rows.is_empty() {
        return None;
    }
    let rows = rows
        .iter()
        .map(|row| {
            row.iter()
                .map(|button| match button {
                    Button::Press { label, payload } => {
                        InlineKeyboardButton::builder().text(label.get(language)).callback_data(payload.clone()).build()
                    }
                    Button::Open { label, url } => {
                        InlineKeyboardButton::builder().text(label.get(language)).web_app(WebAppInfo { url: url.clone() }).build()
                    }
                })
                .collect()
        })
        .collect();
    Some(InlineKeyboardMarkup::builder().inline_keyboard(rows).build())
}

impl Notifier for Telegram {
    fn name(&self) -> &str {
        "telegram"
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities {
            photo: true,
            video: true,
            max_upload_bytes: FILE_BYTES,
            buttons: true,
            edit: true,
            critical_repeat: false,
            two_way: true,
        }
    }

    fn send<'a>(&'a self, to: &'a Recipient, notification: &'a Notification) -> Sending<'a, Option<String>> {
        Box::pin(async move {
            let chat = chat_of(to)?;
            let text = render(to, notification);
            let keyboard = keyboard(to, notification);
            let silent = notification.severity == Severity::Info;
            let media = notification.media.first().filter(|media| match media.kind {
                MediaKind::Photo => media.bytes <= PHOTO_BYTES,
                MediaKind::Video => media.bytes <= FILE_BYTES,
            });
            let message = match media {
                Some(media) if text.chars().count() <= CAPTION_CHARS => match media.kind {
                    MediaKind::Photo => {
                        let params = SendPhotoParams::builder()
                            .chat_id(chat)
                            .photo(media.path.clone())
                            .caption(text)
                            .parse_mode(ParseMode::Html)
                            .disable_notification(silent)
                            .maybe_reply_markup(keyboard.map(ReplyMarkup::InlineKeyboardMarkup))
                            .build();
                        self.bot.send_photo(&params).await
                    }
                    MediaKind::Video => {
                        let params = SendVideoParams::builder()
                            .chat_id(chat)
                            .video(media.path.clone())
                            .caption(text)
                            .parse_mode(ParseMode::Html)
                            .supports_streaming(true)
                            .disable_notification(silent)
                            .maybe_reply_markup(keyboard.map(ReplyMarkup::InlineKeyboardMarkup))
                            .build();
                        self.bot.send_video(&params).await
                    }
                },
                _ => {
                    let params = SendMessageParams::builder()
                        .chat_id(chat)
                        .text(text)
                        .parse_mode(ParseMode::Html)
                        .disable_notification(silent)
                        .maybe_reply_markup(keyboard.map(ReplyMarkup::InlineKeyboardMarkup))
                        .build();
                    self.bot.send_message(&params).await
                }
            }
            .map_err(|error| failure(&error))?;
            Ok(Some(message.result.message_id.to_string()))
        })
    }

    fn update<'a>(&'a self, to: &'a Recipient, message_id: &'a str, notification: &'a Notification) -> Sending<'a, ()> {
        Box::pin(async move { self.edit(to, message_id, notification, keyboard(to, notification)).await })
    }

    fn close<'a>(&'a self, to: &'a Recipient, message_id: &'a str, notification: &'a Notification) -> Sending<'a, ()> {
        Box::pin(async move { self.edit(to, message_id, notification, None).await })
    }
}

impl Telegram {
    /// Rewrites the text, or the caption of a photo or a clip. Without `keyboard` the buttons go.
    async fn edit(
        &self,
        to: &Recipient,
        message_id: &str,
        notification: &Notification,
        keyboard: Option<InlineKeyboardMarkup>,
    ) -> Result<(), NotifyError> {
        let chat = chat_of(to)?;
        let message_id: i32 = message_id.parse().map_err(|_| NotifyError::permanent("Telegram: a message ID is a number"))?;
        let text = render(to, notification);
        let params = EditMessageTextParams::builder()
            .chat_id(chat)
            .message_id(message_id)
            .text(text.clone())
            .parse_mode(ParseMode::Html)
            .maybe_reply_markup(keyboard.clone())
            .build();
        let result = match self.bot.edit_message_text(&params).await {
            Err(Error::Api(response)) if response.description.contains("no text in the message") => {
                let params = EditMessageCaptionParams::builder()
                    .chat_id(chat)
                    .message_id(message_id)
                    .caption(text)
                    .parse_mode(ParseMode::Html)
                    .maybe_reply_markup(keyboard)
                    .build();
                self.bot.edit_message_caption(&params).await.map(|_| ())
            }
            other => other.map(|_| ()),
        };
        match result {
            Err(Error::Api(response)) if response.description.contains("message is not modified") => Ok(()),
            other => other.map_err(|error| failure(&error)),
        }
    }
}

fn chat_of(to: &Recipient) -> Result<i64, NotifyError> {
    to.address.parse().map_err(|_| NotifyError::permanent(format!("Telegram: {} isn't a chat's ID", to.address)))
}

/// The title in bold under a sign of the severity, then the text, then links to media the chat can't carry.
fn render(to: &Recipient, notification: &Notification) -> String {
    let sign = match notification.severity {
        Severity::Info => "ℹ️",
        Severity::Warning => "⚠️",
        Severity::Critical => "🚨",
    };
    let mut text = format!("{sign} <b>{}</b>\n{}", escape(notification.title.get(to.language)), escape(notification.body.get(to.language)));
    for media in notification.media.iter().skip(1) {
        if let Some(link) = &media.link {
            text.push_str(&format!("\n{}", escape(link)));
        }
    }
    text
}

fn keyboard(to: &Recipient, notification: &Notification) -> Option<InlineKeyboardMarkup> {
    if notification.actions.is_empty() {
        return None;
    }
    // One button a row, but the arrows of a turn share theirs.
    let mut rows: Vec<Vec<InlineKeyboardButton>> = Vec::new();
    let mut previous = None;
    for action in &notification.actions {
        let button = InlineKeyboardButton::builder().text(action.label.get(to.language)).callback_data(action.token.clone()).build();
        match rows.last_mut() {
            Some(row) if action.kind == ActionKind::Turn && previous == Some(ActionKind::Turn) => row.push(button),
            _ => rows.push(vec![button]),
        }
        previous = Some(action.kind);
    }
    Some(InlineKeyboardMarkup::builder().inline_keyboard(rows).build())
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Telegram's answer, without the request's URL, which holds the token.
fn describe(error: &Error) -> String {
    match error {
        Error::Api(response) => format!("{} ({})", response.description, response.error_code),
        other => other.to_string(),
    }
}

fn failure(error: &Error) -> NotifyError {
    let message = match error {
        Error::Api(response) if response.error_code == 403 || response.description.contains("chat not found") => {
            format!("Telegram: can't receive notifications, no /start yet or the bot is blocked ({})", response.description)
        }
        _ => format!("Telegram: {}", describe(error)),
    };
    match error {
        Error::Api(response) => NotifyError {
            message,
            permanent: response.error_code != 429 && response.error_code < 500,
            retry_after: response
                .parameters
                .and_then(|parameters| parameters.retry_after)
                .map(|seconds| Duration::from_secs(seconds.into())),
        },
        _ => NotifyError::temporary(message),
    }
}
