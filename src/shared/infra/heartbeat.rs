//! A ping out to a dead man's switch such as healthchecks.io: the service is alive while the pings come. When they
//! stop, the outside service tells you, even when the whole server is gone.

use std::time::Duration;

use crate::shared::lib::secret::Secret;

pub struct Heartbeat {
    client: reqwest::Client,
    url: Secret,
}

impl Heartbeat {
    pub fn new(url: Secret) -> Self {
        let client = reqwest::Client::builder().timeout(Duration::from_secs(10)).build().expect("the HTTP client starts");
        Self { client, url }
    }

    /// One GET. The error never names the URL: its path is the check's key.
    pub async fn beat(&self) -> Result<(), String> {
        let response = self.client.get(self.url.expose()).send().await.map_err(|error| match error.is_timeout() {
            true => "the heartbeat timed out".to_owned(),
            false => "the heartbeat's service can't be reached".to_owned(),
        })?;
        if response.status().is_success() { Ok(()) } else { Err(format!("the heartbeat's service answered {}", response.status())) }
    }
}
