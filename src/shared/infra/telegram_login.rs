//! Signing in through Telegram: the Mini App's launch data, signed with the bot's token, and Telegram's OpenID
//! Connect in a browser, an `id_token` signed with Telegram's keys (https://core.telegram.org/widgets/login).

use std::sync::Arc;
use std::time::Duration;

use aws_lc_rs::signature::{RSA_PKCS1_2048_8192_SHA256, RsaPublicKeyComponents};
use serde::Deserialize;
use tokio::sync::Mutex;

use crate::shared::lib::crypto::{base64url, from_base64url, hmac_sha256, same, sha256, to_hex};
use crate::shared::lib::secret::Secret;
use crate::shared::lib::time::now_ms;
use crate::shared::lib::url::{parse_query, percent_encode};

const ISSUER: &str = "https://oauth.telegram.org";
const AUTHORIZE: &str = "https://oauth.telegram.org/auth";
const TOKEN: &str = "https://oauth.telegram.org/token";
const JWKS: &str = "https://oauth.telegram.org/.well-known/jwks.json";
/// Telegram's keys stay this long in memory, unless a token names a key the cache lacks.
const KEYS_TTL_MS: i64 = 3_600_000;
/// Clocks differ: a token a minute past its `exp` still passes.
const LEEWAY_S: i64 = 60;

/// Who signed in, as Telegram tells it.
#[derive(Debug, Clone)]
pub struct Identity {
    pub id: i64,
    pub username: Option<String>,
}

/// Checks the Mini App's `initData` (https://core.telegram.org/bots/webapps): the HMAC of its fields with a key
/// derived from the bot's token, and that Telegram signed it no longer than `max_age_s` ago.
pub fn verify_init_data(bot_token: &Secret, init_data: &str, max_age_s: i64) -> Result<Identity, String> {
    let mut fields = parse_query(init_data).ok_or("the launch data isn't a query string")?;
    let at = fields.iter().position(|(key, _)| key == "hash").ok_or("the launch data has no hash")?;
    let (_, hash) = fields.remove(at);
    fields.sort_by(|left, right| left.0.cmp(&right.0));
    let check = fields.iter().map(|(key, value)| format!("{key}={value}")).collect::<Vec<_>>().join("\n");
    let secret = hmac_sha256(b"WebAppData", bot_token.expose().as_bytes());
    let expected = to_hex(&hmac_sha256(&secret, check.as_bytes()));
    if !same(expected.as_bytes(), hash.to_ascii_lowercase().as_bytes()) {
        return Err("the launch data's signature doesn't match the bot".into());
    }
    let field = |name: &str| fields.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str());
    let auth_date: i64 = field("auth_date").and_then(|date| date.parse().ok()).ok_or("the launch data has no auth_date")?;
    let age = now_ms() / 1000 - auth_date;
    if age > max_age_s {
        return Err(format!("the launch data is {age} s old, more than {max_age_s} s"));
    }
    if age < -LEEWAY_S {
        return Err("the launch data comes from the future".into());
    }
    #[derive(Deserialize)]
    struct User {
        id: i64,
        username: Option<String>,
    }
    let user: User = serde_json::from_str(field("user").ok_or("the launch data has no user")?)
        .map_err(|error| format!("the launch data's user: {error}"))?;
    Ok(Identity { id: user.id, username: user.username })
}

/// What starts a sign-in in a browser: where to send the visitor, and what the callback must see again.
pub struct Started {
    pub url: String,
    pub state: String,
    pub verifier: String,
}

/// Telegram's OpenID Connect: the authorization code flow with PKCE, for the bot whose number is the client ID.
pub struct TelegramOidc {
    http: reqwest::Client,
    client_id: i64,
    secret: Secret,
    keys: Arc<Mutex<Keys>>,
}

#[derive(Default)]
struct Keys {
    fetched_at: i64,
    keys: Vec<Jwk>,
}

#[derive(Deserialize, Clone)]
struct Jwk {
    kty: String,
    kid: Option<String>,
    n: Option<String>,
    e: Option<String>,
}

impl TelegramOidc {
    pub fn new(client_id: i64, secret: Secret) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .user_agent(concat!("sentinela/", env!("CARGO_PKG_VERSION")))
            .build()
            .expect("the HTTP client builds");
        Self { http, client_id, secret, keys: Arc::new(Mutex::new(Keys::default())) }
    }

    /// The address of Telegram's sign-in page, with a fresh state and PKCE verifier. Telegram also wants
    /// `origin`, the site's scheme and host, which the docs don't list: without it the page says “origin required”.
    pub fn start(&self, redirect_uri: &str, state: String, verifier: String) -> Started {
        let challenge = base64url(&sha256(verifier.as_bytes()));
        let origin = redirect_uri.find("://").and_then(|at| redirect_uri[at + 3..].find('/').map(|slash| &redirect_uri[..at + 3 + slash]));
        let url = format!(
            "{AUTHORIZE}?client_id={}&redirect_uri={}&response_type=code&scope=openid%20profile&state={}&code_challenge={challenge}&code_challenge_method=S256&origin={}",
            self.client_id,
            percent_encode(redirect_uri),
            percent_encode(&state),
            percent_encode(origin.unwrap_or(redirect_uri)),
        );
        Started { url, state, verifier }
    }

    /// Trades the code for an `id_token`, checks its signature, issuer, audience, and time, and says who it names.
    pub async fn finish(&self, code: &str, verifier: &str, redirect_uri: &str) -> Result<Identity, String> {
        let body = format!(
            "grant_type=authorization_code&code={}&redirect_uri={}&client_id={}&code_verifier={}",
            percent_encode(code),
            percent_encode(redirect_uri),
            self.client_id,
            percent_encode(verifier)
        );
        let response = self
            .http
            .post(TOKEN)
            .basic_auth(self.client_id, Some(self.secret.expose()))
            .header("content-type", "application/x-www-form-urlencoded")
            .body(body)
            .send()
            .await
            .map_err(|error| format!("Telegram's token endpoint: {error}"))?;
        let status = response.status();
        let bytes = response.bytes().await.map_err(|error| format!("Telegram's token endpoint: {error}"))?;
        if !status.is_success() {
            let reason = serde_json::from_slice::<serde_json::Value>(&bytes)
                .ok()
                .and_then(|body| body.get("error").and_then(|error| error.as_str()).map(str::to_owned))
                .unwrap_or_default();
            return Err(format!("Telegram's token endpoint answered {status} {reason}"));
        }
        #[derive(Deserialize)]
        struct Tokens {
            id_token: String,
        }
        let tokens: Tokens = serde_json::from_slice(&bytes).map_err(|error| format!("Telegram's token endpoint: {error}"))?;
        self.verify(&tokens.id_token).await
    }

    /// Checks an `id_token`: RS256 with a key of Telegram's JWKS, `iss`, `aud`, `exp`, then reads `id`.
    async fn verify(&self, token: &str) -> Result<Identity, String> {
        let mut parts = token.split('.');
        let (Some(header), Some(payload), Some(signature), None) = (parts.next(), parts.next(), parts.next(), parts.next()) else {
            return Err("the id_token isn't a JWT".into());
        };
        #[derive(Deserialize)]
        struct Header {
            alg: String,
            kid: Option<String>,
        }
        let decode = |part: &str| from_base64url(part).ok_or_else(|| "the id_token isn't Base64URL".to_owned());
        let head: Header = serde_json::from_slice(&decode(header)?).map_err(|error| format!("the id_token's header: {error}"))?;
        if head.alg != "RS256" {
            return Err(format!("the id_token is signed with {}: set RS256 in @BotFather, Login Widget, Advanced", head.alg));
        }
        let key = self.key(head.kid.as_deref()).await?;
        let (Some(n), Some(e)) = (key.n.as_deref().and_then(from_base64url), key.e.as_deref().and_then(from_base64url)) else {
            return Err("Telegram's RSA key lacks n or e".into());
        };
        let signed = format!("{header}.{payload}");
        RsaPublicKeyComponents { n: &n, e: &e }
            .verify(&RSA_PKCS1_2048_8192_SHA256, signed.as_bytes(), &decode(signature)?)
            .map_err(|_| "the id_token's signature doesn't match Telegram's key".to_owned())?;
        #[derive(Deserialize)]
        struct Claims {
            iss: String,
            aud: serde_json::Value,
            exp: i64,
            id: Option<serde_json::Value>,
            preferred_username: Option<String>,
        }
        let claims: Claims = serde_json::from_slice(&decode(payload)?).map_err(|error| format!("the id_token's claims: {error}"))?;
        if claims.iss != ISSUER {
            return Err(format!("the id_token comes from {}, not {ISSUER}", claims.iss));
        }
        let ours = |value: &serde_json::Value| match value {
            serde_json::Value::String(text) => text == &self.client_id.to_string(),
            serde_json::Value::Number(number) => number.as_i64() == Some(self.client_id),
            _ => false,
        };
        let audience_matches = match &claims.aud {
            serde_json::Value::Array(items) => items.iter().any(ours),
            other => ours(other),
        };
        if !audience_matches {
            return Err("the id_token is for another bot".into());
        }
        if claims.exp + LEEWAY_S < now_ms() / 1000 {
            return Err("the id_token has expired".into());
        }
        let id = match &claims.id {
            Some(serde_json::Value::Number(number)) => number.as_i64(),
            Some(serde_json::Value::String(text)) => text.parse().ok(),
            _ => None,
        }
        .ok_or("the id_token has no user ID: ask for the profile scope")?;
        Ok(Identity { id, username: claims.preferred_username })
    }

    /// The key a token names, from the cache or a fresh copy of the JWKS.
    async fn key(&self, kid: Option<&str>) -> Result<Jwk, String> {
        let mut keys = self.keys.lock().await;
        let find = |keys: &[Jwk]| keys.iter().find(|key| key.kty == "RSA" && (kid.is_none() || key.kid.as_deref() == kid)).cloned();
        let now = now_ms();
        if now - keys.fetched_at < KEYS_TTL_MS
            && let Some(key) = find(&keys.keys)
        {
            return Ok(key);
        }
        #[derive(Deserialize)]
        struct Set {
            keys: Vec<Jwk>,
        }
        let response = self.http.get(JWKS).send().await.map_err(|error| format!("Telegram's keys: {error}"))?;
        let set: Set = serde_json::from_slice(&response.bytes().await.map_err(|error| format!("Telegram's keys: {error}"))?)
            .map_err(|error| format!("Telegram's keys: {error}"))?;
        *keys = Keys { fetched_at: now, keys: set.keys };
        find(&keys.keys).ok_or_else(|| "Telegram's keys lack the one the id_token names".into())
    }
}
