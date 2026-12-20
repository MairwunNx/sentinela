use std::sync::Arc;

use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::{Extension, Json};
use serde::{Deserialize, Serialize};

use super::action::ChooseLanguage;
use crate::entities::session::SignedIn;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::text::Language;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LanguageRequest {
    language: Language,
}

#[derive(Serialize)]
pub struct LanguageBody {
    language: &'static str,
}

/// `PUT /api/me/language` with `{"language": "es"}`: en, es, or ru.
pub async fn handle(
    State(choose_language): State<Arc<ChooseLanguage>>,
    Extension(signed_in): Extension<SignedIn>,
    request: Result<Json<LanguageRequest>, JsonRejection>,
) -> Result<Json<LanguageBody>, AppError> {
    let Json(request) = request.map_err(|error| AppError::InvalidInput(error.body_text()))?;
    let language = choose_language.run(signed_in.user_id, request.language).await?;
    Ok(Json(LanguageBody { language: language.as_str() }))
}
