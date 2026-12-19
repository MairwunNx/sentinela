//! The Telegram channel on frankenstein: alerts out, commands and button presses in through long polling, so no
//! port opens. Telegram's code lives here and nowhere else.

use std::time::Duration;

use frankenstein::AsyncTelegramApi;
use frankenstein::client_reqwest::Bot;
use frankenstein::methods::{
    AnswerCallbackQueryParams, EditMessageCaptionParams, EditMessageTextParams, GetUpdatesParams, SendMessageParams, SendPhotoParams,
    SendVideoParams,
};
use frankenstein::types::{AllowedUpdate, InlineKeyboardButton, InlineKeyboardMarkup, MaybeInaccessibleMessage, ReplyMarkup};
use frankenstein::updates::{Update, UpdateContent};
use frankenstein::{Error, ParseMode};
use tokio::sync::{mpsc, oneshot};

use super::command::{Inbound, Input};
use super::model::{Capabilities, MediaKind, Notification, Notifier, NotifyError, Recipient, Sending, Severity};

/// Telegram's limits: a photo up to 10 MB, any other file up to 50 MB, a caption up to 1024 characters.
const PHOTO_BYTES: u64 = 10 * 1024 * 1024;
const FILE_BYTES: u64 = 50 * 1024 * 1024;
const CAPTION_CHARS: usize = 1024;
/// How long a command may take before the sender hears nothing back.
const REPLY_WAIT: Duration = Duration::from_secs(30);

/// The bot. It never prints its token: the client's errors drop the URL that holds it.
pub struct Telegram {
    bot: Bot,
}

impl Telegram {
    pub fn new(token: &str) -> Self {
        Self { bot: Bot::new(token) }
    }

    /// Reads commands and presses until the task stops, and hands each to `inbox`. Who may send what is the app's
    /// call: here every update goes in with its sender.
    pub async fn listen(&self, inbox: mpsc::Sender<Inbound>) {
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

    async fn take(&self, update: Update, inbox: &mpsc::Sender<Inbound>) {
        match update.content {
            UpdateContent::Message(message) => {
                let (Some(text), Some(from)) = (message.text.clone(), message.from.as_ref()) else { return };
                if !text.starts_with('/') {
                    return;
                }
                let (reply, answer) = oneshot::channel();
                let inbound = Inbound { channel: "telegram", sender: from.id.to_string(), input: Input::Text(text), reply };
                if inbox.send(inbound).await.is_err() {
                    return;
                }
                let (bot, chat) = (self.bot.clone(), message.chat.id);
                tokio::spawn(async move {
                    let Ok(Ok(text)) = tokio::time::timeout(REPLY_WAIT, answer).await else { return };
                    let params = SendMessageParams::builder().chat_id(chat).text(text).build();
                    if let Err(error) = bot.send_message(&params).await {
                        tracing::warn!("Telegram: can't answer a command: {}", describe(&error));
                    }
                });
            }
            UpdateContent::CallbackQuery(query) => {
                let Some(data) = query.data.clone() else { return };
                let (reply, answer) = oneshot::channel();
                let inbound = Inbound { channel: "telegram", sender: query.from.id.to_string(), input: Input::Button(data), reply };
                if inbox.send(inbound).await.is_err() {
                    return;
                }
                let bot = self.bot.clone();
                let id = query.id.clone();
                let chat = match &query.message {
                    Some(MaybeInaccessibleMessage::Message(message)) => Some(message.chat.id),
                    Some(MaybeInaccessibleMessage::InaccessibleMessage(message)) => Some(message.chat.id),
                    None => None,
                };
                tokio::spawn(async move {
                    let text = match tokio::time::timeout(REPLY_WAIT, answer).await {
                        Ok(Ok(text)) => text,
                        _ => return,
                    };
                    // A toast holds 200 characters: a longer answer goes to the chat.
                    let toast = if text.chars().count() <= 200 { Some(text.clone()) } else { None };
                    let params = AnswerCallbackQueryParams::builder().callback_query_id(id).maybe_text(toast.clone()).build();
                    if let Err(error) = bot.answer_callback_query(&params).await {
                        tracing::warn!("Telegram: can't answer a press: {}", describe(&error));
                    }
                    if let (None, Some(chat)) = (toast, chat) {
                        let params = SendMessageParams::builder().chat_id(chat).text(text).build();
                        let _ = bot.send_message(&params).await;
                    }
                });
            }
            _ => {}
        }
    }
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
    let rows = notification
        .actions
        .iter()
        .map(|action| vec![InlineKeyboardButton::builder().text(action.label.get(to.language)).callback_data(action.token.clone()).build()])
        .collect();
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
    let message = format!("Telegram: {}", describe(error));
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
