use axum::http::{StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use rust_embed::RustEmbed;

/// The build of `web/`. A release binary carries it inside, a debug build reads it from the disk.
#[derive(RustEmbed)]
#[folder = "web/dist/"]
#[allow_missing = true]
struct Assets;

/// The sign-in page, the one page a visitor without a session gets, whatever the path. It takes the Mini App's
/// launch data, or links to Telegram's sign-in in a browser.
pub fn login_page() -> Response {
    let headers = [(header::CACHE_CONTROL, "no-store"), (header::VARY, "Cookie")];
    match Assets::get("login.html") {
        Some(page) => ([(header::CONTENT_TYPE, "text/html; charset=utf-8")], headers, page.data).into_response(),
        None => (StatusCode::UNAUTHORIZED, headers, "Sign in: the web app isn't built, run `bun run build` in web/.").into_response(),
    }
}

/// Serves a file of the web app, and `index.html` for any other path, so the app's own router takes it.
pub async fn serve(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    match Assets::get(path).filter(|_| !path.is_empty()) {
        Some(file) => {
            let cache = if path.starts_with("assets/") { "public, max-age=31536000, immutable" } else { "no-cache" };
            ([(header::CONTENT_TYPE, file.metadata.mimetype().to_owned()), (header::CACHE_CONTROL, cache.to_owned())], file.data)
                .into_response()
        }
        None => match Assets::get("index.html") {
            Some(index) => {
                ([(header::CONTENT_TYPE, "text/html; charset=utf-8"), (header::CACHE_CONTROL, "no-cache")], index.data).into_response()
            }
            None => (StatusCode::NOT_FOUND, "The web app isn't built: run `bun run build` in web/.").into_response(),
        },
    }
}
