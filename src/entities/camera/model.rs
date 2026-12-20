use crate::shared::infra::config::{CameraAccount, CameraConfig, CameraProfile};
use crate::shared::infra::onvif::OnvifTarget;
use crate::shared::lib::picture::Rect;
use crate::shared::lib::secret::Secret;
use crate::shared::lib::url::percent_encode;

/// A camera as the rest of Sentinela sees it: a name, the zones it watches, and where its streams are.
#[derive(Debug, Clone)]
pub struct Camera {
    pub name: String,
    /// Off: listed, but no stream is pulled. Nothing about one camera holds back another.
    pub enabled: bool,
    pub zones: Vec<String>,
    /// Parts of the picture the motion detector ignores.
    pub mask: Vec<Rect>,
    /// Parts of the picture that belong to one of `zones`.
    pub areas: Vec<(String, Rect)>,
    /// Whether it turns: the bot and the web app show the arrows.
    pub ptz: bool,
    /// Where its ONVIF service turns it, only for a camera that turns.
    pub onvif: Option<OnvifTarget>,
    /// The main stream's URL. It may carry the password, so it is a secret.
    pub main: Secret,
    /// The substream's URL, if the camera has one.
    pub sub: Option<Secret>,
    /// `host:port` of its RTSP server, without the account: what the link check connects to.
    pub rtsp_address: String,
    /// go2rtc's names of its streams: `<name>` for the main one, `<name>-sub` for the substream.
    pub streams: Vec<String>,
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
        let rtsp_address = rtsp_address(&main);
        let ptz = config.ptz.unwrap_or(config.profile == CameraProfile::Tapo);
        let onvif = ptz.then(|| {
            let default_port = if config.profile == CameraProfile::Tapo { 2020 } else { 80 };
            let host = rtsp_address.rsplit_once(':').map_or(rtsp_address.as_str(), |(host, _)| host);
            OnvifTarget {
                address: format!("{host}:{}", config.onvif_port.unwrap_or(default_port)),
                user: user.map(str::to_owned),
                password: password.map(Secret::new),
            }
        });
        let mut streams = vec![config.name.clone()];
        if sub.is_some() {
            streams.push(format!("{}-sub", config.name));
        }
        Self {
            rtsp_address,
            streams,
            name: config.name.clone(),
            enabled: config.enabled,
            zones: config.zones.clone(),
            mask: config.mask.clone(),
            areas: config.areas.iter().map(|area| (area.zone.clone(), area.rect)).collect(),
            ptz,
            onvif,
            main: Secret::new(main),
            sub: sub.map(Secret::new),
        }
    }
}

impl Camera {
    /// go2rtc's name of the substream, if the camera has one: what the detectors read.
    pub fn substream(&self) -> Option<&str> {
        self.streams.get(1).map(String::as_str)
    }

    /// Whether a point of the picture, in fractions of its width and height, lies under a mask.
    pub fn masked(&self, (x, y): (f64, f64)) -> bool {
        self.mask.iter().any(|rect| covers(rect, (x, y)))
    }

    /// The zone a point of the picture belongs to: the first area that covers it, or else the first zone no area
    /// names, the rest of the picture.
    pub fn zone_at(&self, (x, y): (f64, f64)) -> Option<String> {
        if let Some((zone, _)) = self.areas.iter().find(|(_, rect)| covers(rect, (x, y))) {
            return Some(zone.clone());
        }
        self.zones.iter().find(|zone| !self.areas.iter().any(|(named, _)| named == *zone)).cloned()
    }
}

fn covers(rect: &Rect, (x, y): (f64, f64)) -> bool {
    x >= rect[0] && x < rect[2] && y >= rect[1] && y < rect[3]
}

/// The host and port of an RTSP URL, 554 when it names none.
fn rtsp_address(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let authority = &rest[..rest.find(['/', '?']).unwrap_or(rest.len())];
    let host = authority.rsplit_once('@').map_or(authority, |(_, host)| host);
    let has_port = host.rsplit_once(':').is_some_and(|(_, port)| port.bytes().all(|byte| byte.is_ascii_digit()) && !host.ends_with(']'));
    if has_port { host.to_owned() } else { format!("{host}:554") }
}

/// `user:password@` with both parts percent-encoded, or nothing without a user.
fn user_info(user: Option<&str>, password: Option<&str>) -> String {
    match (user, password) {
        (Some(user), Some(password)) => format!("{}:{}@", percent_encode(user), percent_encode(password)),
        (Some(user), None) => format!("{}@", percent_encode(user)),
        (None, _) => String::new(),
    }
}
