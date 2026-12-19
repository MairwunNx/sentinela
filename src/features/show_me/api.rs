use std::sync::Arc;

use axum::extract::State;
use axum::{Extension, Json};
use serde::Serialize;

use super::action::ShowMe;
use crate::entities::session::SignedIn;

#[derive(Serialize)]
pub struct MeBody {
    user_id: i64,
    username: Option<String>,
    role: &'static str,
    expires_at: i64,
    csrf: String,
    browser_sign_in: bool,
}

/// `GET /api/me`.
pub async fn handle(State(show_me): State<Arc<ShowMe>>, Extension(signed_in): Extension<SignedIn>) -> Json<MeBody> {
    let me = show_me.run(signed_in);
    Json(MeBody {
        user_id: me.signed_in.user_id,
        username: me.signed_in.username,
        role: me.signed_in.role.as_str(),
        expires_at: me.signed_in.expires_at,
        csrf: me.signed_in.csrf,
        browser_sign_in: me.browser_sign_in,
    })
}
