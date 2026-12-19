//! The cookies of the sign-in. `__Host-` names: the browser keeps them only from HTTPS (or localhost), for the
//! whole site and this host alone.

use axum::http::{HeaderMap, HeaderValue, header};

/// The session's token: HttpOnly, so no script reads it.
pub const SESSION: &str = "__Host-sentinela";
/// The state and the PKCE verifier between the start of a browser's sign-in and Telegram's callback.
pub const LOGIN: &str = "__Host-sentinela-login";

/// The value of cookie `name`, if the request has it.
pub fn read(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|line| line.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(key, _)| *key == name)
        .map(|(_, value)| value.to_owned())
}

/// `Set-Cookie` for a value that lives `max_age_s` seconds: HttpOnly, Secure, SameSite=Lax. Lax, not Strict,
/// because the browser's sign-in comes back from Telegram's page and must find the login cookie.
pub fn set(name: &str, value: &str, max_age_s: i64) -> HeaderValue {
    HeaderValue::from_str(&format!("{name}={value}; Max-Age={max_age_s}; Path=/; HttpOnly; Secure; SameSite=Lax"))
        .expect("cookie values are Base64URL")
}

/// `Set-Cookie` that drops the cookie.
pub fn clear(name: &str) -> HeaderValue {
    set(name, "", 0)
}
