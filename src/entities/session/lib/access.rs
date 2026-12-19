use super::super::model::Role;
use crate::shared::infra::config::TelegramUser;
use crate::shared::lib::errors::AppError;

/// The role `telegram.users` gives a Telegram account, by its ID or, for a user listed by username, by that.
/// None: the account isn't listed, and may not sign in.
pub fn role_of(users: &[TelegramUser], id: i64, username: Option<&str>) -> Option<Role> {
    users
        .iter()
        .find(|user| match (user.id, &user.username, username) {
            (Some(listed), _, _) => listed == id,
            (None, Some(listed), Some(name)) => listed.eq_ignore_ascii_case(name),
            _ => false,
        })
        .map(|user| Role::from(user.role))
}

/// Only an admin changes the guard: a viewer watches.
pub fn require_admin(role: Role) -> Result<(), AppError> {
    match role {
        Role::Admin => Ok(()),
        Role::Viewer => Err(AppError::Forbidden("a viewer watches and changes nothing: ask an admin".into())),
    }
}
