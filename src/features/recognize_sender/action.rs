use crate::entities::audit::{self, Actor, AuditEntry};
use crate::entities::chat_user::{self, ChatUser};
use crate::entities::session::Role;
use crate::entities::user_language;
use crate::shared::infra::config::TelegramUser;
use crate::shared::infra::db::{Db, Tx};
use crate::shared::infra::notify::{Language, Notification, Outbox, Severity, Text};
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

/// A sender `telegram.users` lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sender {
    pub role: Role,
    pub language: Language,
    /// How others read who it is: `@name` or the ID.
    pub name: String,
}

/// Tells who wrote to a two-way channel. A listed ID is known at once. A listed username binds to the ID of the
/// first person who writes under it: the database keeps that ID, so a new username changes nothing, and a stranger
/// who takes the old username later gets no access. The first admin hears of each binding. A stranger's attempt lands
/// in the journal.
pub struct RecognizeSender {
    db: Db,
    users: Vec<TelegramUser>,
    default_language: Language,
    outbox: Outbox,
}

impl RecognizeSender {
    pub fn new(db: Db, users: Vec<TelegramUser>, default_language: Language, outbox: Outbox) -> Self {
        Self { db, users, default_language, outbox }
    }

    /// The sender, or None for a stranger. Each word also marks that the sender can now get notifications.
    pub async fn run(&self, channel: &str, user_id: &str, username: Option<&str>) -> Result<Option<Sender>, AppError> {
        let now = now_ms();
        let mut tx = self.db.begin().await?;
        let known = chat_user::read(&mut tx, channel, user_id).await?;
        let by_id = user_id.parse::<i64>().ok().and_then(|id| self.users.iter().find(|user| user.id == Some(id)));
        let by_binding = known.as_ref().and_then(|row| row.listed_as.as_deref()).and_then(|name| self.listed(name));
        let mut bound = None;
        let user = match (by_id, by_binding, username) {
            (Some(user), _, _) | (None, Some(user), _) => Some(user),
            (None, None, Some(name)) => match self.listed(name) {
                // A username binds once: whoever holds it later is a stranger.
                Some(user) if chat_user::read_listed(&mut tx, channel, name).await?.is_none() => {
                    bound = Some(name.to_ascii_lowercase());
                    Some(user)
                }
                _ => None,
            },
            (None, None, None) => None,
        };
        let Some(user) = user else {
            let detail = format!("{channel} {user_id} @{}", username.unwrap_or("-"));
            audit::create(
                &mut tx,
                &AuditEntry { at: now, actor: Actor::Bot, action: "stranger", from_mode: None, to_mode: None, detail: Some(detail) },
            )
            .await?;
            tx.commit().await?;
            tracing::warn!(channel, sender = user_id, username = username.unwrap_or("-"), "A stranger wrote: refused");
            return Ok(None);
        };
        match known {
            Some(mut row) => {
                row.username = username.map(str::to_owned);
                row.listed_as = row.listed_as.or(bound.clone());
                row.last_seen = now;
                chat_user::update(&mut tx, &row).await?;
            }
            None => {
                let row = ChatUser {
                    channel: channel.to_owned(),
                    user_id: user_id.to_owned(),
                    username: username.map(str::to_owned),
                    listed_as: bound.clone(),
                    first_seen: now,
                    last_seen: now,
                };
                chat_user::create(&mut tx, &row).await?;
                tracing::info!(channel, sender = user_id, "A listed user wrote for the first time: notifications reach them now");
            }
        }
        let name = username.map_or_else(|| user_id.to_owned(), |name| format!("@{name}"));
        if let Some(listed) = &bound {
            let detail = format!("@{listed} is {channel} {user_id}");
            audit::create(
                &mut tx,
                &AuditEntry { at: now, actor: Actor::Bot, action: "bind", from_mode: None, to_mode: None, detail: Some(detail) },
            )
            .await?;
        }
        let chosen = match user_id.parse::<i64>() {
            Ok(id) => user_language::read(&mut tx, id).await?,
            Err(_) => None,
        };
        let first_admin = if bound.is_some() { self.first_admin(&mut tx, channel).await? } else { None };
        tx.commit().await?;
        if let Some(listed) = bound {
            tracing::info!(channel, sender = user_id, username = listed, "A username bound to its ID");
            let mut notification = Notification::new(
                Severity::Info,
                Text::new("A new recipient", "Un destinatario nuevo", "Новый получатель"),
                Text::new(
                    format!("@{listed} is bound as ID {user_id}."),
                    format!("@{listed} queda vinculado al ID {user_id}."),
                    format!("@{listed} привязан как ID {user_id}."),
                ),
                now,
            );
            notification.to = first_admin;
            self.outbox.post(notification);
        }
        let language = chosen.or(user.language).unwrap_or(self.default_language);
        Ok(Some(Sender { role: Role::from(user.role), language, name }))
    }

    fn listed(&self, name: &str) -> Option<&TelegramUser> {
        self.users.iter().find(|user| user.username.as_deref().is_some_and(|listed| listed.eq_ignore_ascii_case(name)))
    }

    /// The address of the first admin of the list whose ID is known: by the list, or by a binding.
    async fn first_admin(&self, tx: &mut Tx, channel: &str) -> Result<Option<String>, AppError> {
        for user in self.users.iter().filter(|user| Role::from(user.role) == Role::Admin) {
            if let Some(id) = user.id {
                return Ok(Some(id.to_string()));
            }
            if let Some(name) = &user.username
                && let Some(row) = chat_user::read_listed(tx, channel, name).await?
            {
                return Ok(Some(row.user_id));
            }
        }
        Ok(None)
    }
}
