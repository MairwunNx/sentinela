use std::sync::Arc;

use axum::extract::State;
use axum::{Extension, Json};
use serde::Serialize;

use super::action::ShowMe;
use crate::entities::session::SignedIn;
use crate::shared::lib::errors::AppError;

#[derive(Serialize)]
pub struct MeBody {
    user_id: i64,
    username: Option<String>,
    role: &'static str,
    expires_at: i64,
    csrf: String,
    /// en, es, or ru.
    language: &'static str,
    /// `chosen` in the web app, or `config`.
    language_source: &'static str,
    browser_sign_in: bool,
}

/// `GET /api/me`.
pub async fn handle(State(show_me): State<Arc<ShowMe>>, Extension(signed_in): Extension<SignedIn>) -> Result<Json<MeBody>, AppError> {
    let me = show_me.run(signed_in).await?;
    Ok(Json(MeBody {
        user_id: me.signed_in.user_id,
        username: me.signed_in.username,
        role: me.signed_in.role.as_str(),
        expires_at: me.signed_in.expires_at,
        csrf: me.signed_in.csrf,
        language: me.language.as_str(),
        language_source: if me.language_chosen { "chosen" } else { "config" },
        browser_sign_in: me.browser_sign_in,
    }))
}
