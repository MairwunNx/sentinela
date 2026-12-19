use crate::shared::infra::config::{CameraAccount, CameraConfig, CameraProfile};
use crate::shared::lib::secret::Secret;
use crate::shared::lib::url::percent_encode;

/// A camera as the rest of Sentinela sees it: a name, the zones it watches, and where its streams are.
#[derive(Debug, Clone)]
pub struct Camera {
    pub name: String,
    /// Off: listed, but no stream is pulled. Nothing about one camera holds back another.
    pub enabled: bool,
    pub zones: Vec<String>,
    /// Whether it turns: the bot and the web app show the arrows.
    pub ptz: bool,
    /// The main stream's URL. It may carry the password, so it is a secret.
    pub main: Secret,
    /// The substream's URL, if the camera has one.
    pub sub: Option<Secret>,
}

impl Camera {
    /// Builds the stream URLs from the camera's profile: Tapo has `/stream1` and `/stream2` on port 554, any other
    /// camera gives its full URLs. The camera's own account wins over the shared one.
    pub fn from_config(config: &CameraConfig, account: &CameraAccount) -> Self {
        let user = config.user.as_deref().or(account.user.as_deref());
        let password = config.password.as_ref().or(account.password.as_ref()).map(Secret::expose);
        let (main, sub) = match (&config.url, &config.address, config.profile) {
            (Some(url), _, _) => (url.clone(), config.sub_url.clone()),
            (None, Some(address), CameraProfile::Tapo) => {
                let host = if address.contains(':') { address.clone() } else { format!("{address}:554") };
                let base = format!("rtsp://{}{host}", user_info(user, password));
                (format!("{base}/stream1"), Some(format!("{base}/stream2")))
            }
            (None, _, _) => unreachable!("the config's check requires an address or a url"),
        };
        Self {
            name: config.name.clone(),
            enabled: config.enabled,
            zones: config.zones.clone(),
            ptz: config.ptz.unwrap_or(config.profile == CameraProfile::Tapo),
            main: Secret::new(main),
            sub: sub.map(Secret::new),
        }
    }
}

/// `user:password@` with both parts percent-encoded, or nothing without a user.
fn user_info(user: Option<&str>, password: Option<&str>) -> String {
    match (user, password) {
        (Some(user), Some(password)) => format!("{}:{}@", percent_encode(user), percent_encode(password)),
        (Some(user), None) => format!("{}@", percent_encode(user)),
        (None, _) => String::new(),
    }
}
