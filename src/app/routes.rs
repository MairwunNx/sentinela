use std::sync::Arc;

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router, middleware};
use serde::Serialize;

use crate::features::{
    arm, authenticate, begin_browser_sign_in, calibrate_sound, choose_language, disarm, export_clip, finish_browser_sign_in, health,
    list_cameras, list_incidents, list_recordings, pause_alerts, pin_recordings, play_recording, report_event, serve_metrics,
    serve_segment, set_alarm_triggers, set_sound_threshold, show_alarm_triggers, show_calibration, show_me, show_mode, show_status,
    show_still, sign_in_mini_app, sign_out, take_snapshot, turn_camera, watch_live,
};
use crate::shared::api::{csrf, local_only::local_only, rate_limit::rate_limit, web};
use crate::shared::lib::errors::AppError;

use super::container::Container;

/// The public port. Each handler gets only its own action as state. `/local/…` answers only the machine itself,
/// `/api/…` only a signed-in visitor, `/api/auth/…` anyone, within a limit. Every other path goes to the web app,
/// or to the sign-in page without a session.
pub fn router(container: &Container) -> Router {
    let local = Router::new()
        .route("/local/mode", get(show_mode::handle).with_state(container.show_mode.clone()))
        .route("/local/arm", post(arm::handle).with_state(container.arm.clone()))
        .route("/local/disarm", post(disarm::handle).with_state(container.disarm.clone()))
        .route("/local/pause", post(pause_alerts::handle).with_state(container.pause_alerts.clone()))
        .route("/local/events", post(report_event::handle).with_state(container.report_event.clone()))
        .route("/local/recordings", get(list_recordings::handle).with_state(container.list_recordings.clone()))
        .route("/local/recordings/pin", post(pin_recordings::handle).with_state(container.pin_recordings.clone()))
        .route(
            "/local/triggers",
            get(show_alarm_triggers::handle)
                .with_state(container.show_alarm_triggers.clone())
                .merge(put(set_alarm_triggers::handle).with_state(container.set_alarm_triggers.clone())),
        )
        .route(
            "/local/calibration",
            get(show_calibration::handle)
                .with_state(container.show_calibration.clone())
                .merge(post(calibrate_sound::handle).with_state(container.calibrate_sound.clone())),
        )
        .route("/local/calibration/thresholds", put(set_sound_threshold::handle).with_state(container.set_sound_threshold.clone()))
        .layer(middleware::from_fn(local_only));
    let sign_in = Router::new()
        .route("/auth/mini-app", post(sign_in_mini_app::handle).with_state(container.sign_in_mini_app.clone()))
        .route("/auth/telegram", get(begin_browser_sign_in::handle).with_state(container.begin_browser_sign_in.clone()))
        .route("/auth/telegram/callback", get(finish_browser_sign_in::handle).with_state(container.finish_browser_sign_in.clone()))
        .route_layer(middleware::from_fn_with_state(container.sign_in_limit.clone(), rate_limit));
    let signed_in = Router::new()
        .route("/me", get(show_me::handle).with_state(container.show_me.clone()))
        .route("/me/language", put(choose_language::handle).with_state(container.choose_language.clone()))
        .route("/auth/sign-out", post(sign_out::handle).with_state(container.sign_out.clone()))
        .route("/mode", get(show_mode::handle).with_state(container.show_mode.clone()))
        .route("/mode/arm", post(arm::handle_web).with_state(container.arm.clone()))
        .route("/mode/disarm", post(disarm::handle_web).with_state(container.disarm.clone()))
        .route("/mode/pause", post(pause_alerts::handle_web).with_state(container.pause_alerts.clone()))
        .route(
            "/triggers",
            get(show_alarm_triggers::handle)
                .with_state(container.show_alarm_triggers.clone())
                .merge(put(set_alarm_triggers::handle_web).with_state(container.set_alarm_triggers.clone())),
        )
        .route("/status", get(show_status::handle).with_state(container.show_status.clone()))
        .route("/cameras", get(list_cameras::handle).with_state(container.list_cameras.clone()))
        .route("/cameras/{name}/snapshot", get(take_snapshot::handle).with_state(container.take_snapshot.clone()))
        .route("/cameras/{name}/live", get(watch_live::handle).with_state(container.watch_live.clone()))
        .route("/cameras/{name}/turn/{how}", post(turn_camera::handle).with_state(container.turn_camera.clone()))
        .route("/cameras/{name}/clip", get(export_clip::handle).with_state(container.export_clip.clone()))
        .route("/recordings", get(list_recordings::handle).with_state(container.list_recordings.clone()))
        .route("/cameras/{name}/archive.m3u8", get(play_recording::handle).with_state(container.play_recording.clone()))
        .route("/recordings/segments/{id}", get(serve_segment::handle).with_state(container.serve_segment.clone()))
        .route("/recordings/segments/{id}/init", get(serve_segment::handle_init).with_state(container.serve_segment.clone()))
        .route("/incidents", get(list_incidents::handle).with_state(container.list_incidents.clone()))
        .route("/stills/{id}", get(show_still::handle).with_state(container.show_still.clone()))
        .route(
            "/calibration",
            get(show_calibration::handle)
                .with_state(container.show_calibration.clone())
                .merge(post(calibrate_sound::handle_web).with_state(container.calibrate_sound.clone())),
        )
        .route("/calibration/thresholds", put(set_sound_threshold::handle_web).with_state(container.set_sound_threshold.clone()))
        .route_layer(middleware::from_fn(csrf::require_token))
        .route_layer(middleware::from_fn_with_state(container.authenticate.clone(), authenticate::require_session));
    let api = sign_in.merge(signed_in).fallback(api_not_found).layer(middleware::from_fn(csrf::same_origin));
    let site =
        Router::new().fallback(web::serve).layer(middleware::from_fn_with_state(container.authenticate.clone(), authenticate::gate_site));
    Router::new()
        .route("/health", get(health::handle).with_state(container.check_health.clone()))
        .merge(local)
        .nest("/api", api)
        .fallback_service(site)
}

async fn api_not_found() -> Response {
    (StatusCode::NOT_FOUND, Json(ErrorBody { error: "no such endpoint".into(), texts: None })).into_response()
}

/// The metrics port: Prometheus reads it, no proxy publishes it, because the metrics show the guard's mode.
pub fn metrics_router(serve_metrics: Arc<serve_metrics::ServeMetrics>) -> Router {
    Router::new().route("/metrics", get(serve_metrics::handle).with_state(serve_metrics))
}

#[derive(Serialize)]
struct ErrorBody {
    /// In English.
    error: String,
    /// A refusal a person reads, in every language, so the web app shows it in the reader's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    texts: Option<TextsBody>,
}

#[derive(Serialize)]
struct TextsBody {
    en: String,
    es: String,
    ru: String,
}

/// The one place where the shared errors become HTTP codes.
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = match &self {
            AppError::InvalidInput(_) => StatusCode::BAD_REQUEST,
            AppError::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            AppError::Forbidden(_) => StatusCode::FORBIDDEN,
            AppError::NotFound(_) => StatusCode::NOT_FOUND,
            AppError::Conflict(_) | AppError::Refused(_) => StatusCode::CONFLICT,
            AppError::Rejected(_) => StatusCode::BAD_REQUEST,
            AppError::Db(error) => {
                tracing::error!("The database failed: {error}");
                StatusCode::INTERNAL_SERVER_ERROR
            }
            AppError::Upstream(error) => {
                tracing::error!("{error}");
                StatusCode::BAD_GATEWAY
            }
            AppError::Unavailable(error) => {
                tracing::warn!("{error}");
                StatusCode::SERVICE_UNAVAILABLE
            }
        };
        let shown = !status.is_server_error() || status == StatusCode::SERVICE_UNAVAILABLE;
        let error = if shown { self.to_string() } else { "internal error".to_owned() };
        let texts = match self {
            AppError::Refused(text) | AppError::Rejected(text) => Some(TextsBody { en: text.en, es: text.es, ru: text.ru }),
            _ => None,
        };
        (status, Json(ErrorBody { error, texts })).into_response()
    }
}
