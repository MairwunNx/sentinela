//! The webhook channel: each notification is a POST of JSON to your URL, for Home Assistant, n8n, or a script of
//! your own. It has no buttons, so each action becomes a link to the web app.

use std::time::Duration;

use serde_json::{Value, json};

use super::model::{ActionKind, Capabilities, MediaKind, Notification, Notifier, NotifyError, Recipient, Sending};

pub struct Webhook {
    name: String,
    url: String,
    /// Sent as `Authorization: Bearer …`.
    token: Option<String>,
    /// The web app's address, for the actions' links.
    web_url: Option<String>,
    client: reqwest::Client,
}

impl Webhook {
    pub fn new(name: &str, url: &str, token: Option<&str>, web_url: Option<&str>) -> Self {
        let client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(15))
            .build()
            .expect("the HTTP client builds");
        Self {
            name: format!("webhook:{name}"),
            url: url.to_owned(),
            token: token.map(str::to_owned),
            web_url: web_url.map(|url| url.trim_end_matches('/').to_owned()),
            client,
        }
    }

    fn body(&self, to: &Recipient, notification: &Notification, event: &str) -> Value {
        let actions: Vec<Value> = notification
            .actions
            .iter()
            .filter(|action| action.kind != ActionKind::Turn)
            .map(|action| {
                json!({
                    "action": action.kind.as_str(),
                    "label": action.label.get(to.language),
                    "url": self.web_url.as_ref().map(|web| format!("{web}/action?token={}", action.token)),
                })
            })
            .collect();
        let media: Vec<Value> = notification
            .media
            .iter()
            .filter_map(|media| {
                let kind = match media.kind {
                    MediaKind::Photo => "photo",
                    MediaKind::Video => "video",
                };
                media.link.as_ref().map(|link| json!({ "kind": kind, "url": link }))
            })
            .collect();
        json!({
            "source": "sentinela",
            "event": event,
            "severity": notification.severity.as_str(),
            "language": to.language.as_str(),
            "title": notification.title.get(to.language),
            "text": notification.body.get(to.language),
            "incident": notification.incident,
            "at": notification.at,
            "actions": actions,
            "media": media,
        })
    }

    async fn post(&self, body: Value) -> Result<(), NotifyError> {
        let mut request = self.client.post(&self.url).json(&body);
        if let Some(token) = &self.token {
            request = request.bearer_auth(token);
        }
        // The URL may carry a secret: the error leaves it out.
        let response = request.send().await.map_err(|error| NotifyError::temporary(format!("{}: {}", self.name, error.without_url())))?;
        let status = response.status();
        if status.is_success() {
            return Ok(());
        }
        let retry_after = response
            .headers()
            .get(reqwest::header::RETRY_AFTER)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.trim().parse::<u64>().ok())
            .map(Duration::from_secs);
        let permanent =
            status.is_client_error() && status != reqwest::StatusCode::TOO_MANY_REQUESTS && status != reqwest::StatusCode::REQUEST_TIMEOUT;
        Err(NotifyError { message: format!("{} answered {status}", self.name), permanent, retry_after })
    }
}

impl Notifier for Webhook {
    fn name(&self) -> &str {
        &self.name
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities {
            photo: false,
            video: false,
            max_upload_bytes: 0,
            buttons: false,
            edit: false,
            critical_repeat: false,
            two_way: false,
        }
    }

    fn send<'a>(&'a self, to: &'a Recipient, notification: &'a Notification) -> Sending<'a, Option<String>> {
        let event = if notification.closes { "close" } else { "notify" };
        Box::pin(async move { self.post(self.body(to, notification, event)).await.map(|()| None) })
    }
}
