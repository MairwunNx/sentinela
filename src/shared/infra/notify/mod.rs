//! Notifications: the message the features build, the port every channel implements, and the commands that come
//! back. Features hand a [Notification] to the [Outbox] and know no channel. Each channel (Telegram, a webhook,
//! later ntfy or e-mail) is an adapter in its own folder that implements [Notifier] and states its [Capabilities].

mod command;
mod model;
mod outbox;
pub mod telegram;
pub mod webhook;

pub use command::{Answer, Attachment, AttachmentKind, Button, Command, Inbound, Input, Part, Reply};
pub use model::{Action, ActionKind, Language, Media, MediaKind, Notification, Notifier, NotifyError, Recipient, Severity, Text};
pub use outbox::{Outbox, OutboxReceiver, outbox};
