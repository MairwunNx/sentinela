//! ONVIF's PTZ service, which turns a camera (https://www.onvif.org/profiles/specifications/). Every call is SOAP
//! over HTTP with a WS-Security digest of the camera's account. The camera's device service names where its media
//! and PTZ services live, and the media service names the profile to turn: both are asked once per camera and kept.
//! Tapo answers on port 2020, at `/onvif/device_service` and `/onvif/service`.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

use aws_lc_rs::digest::{SHA1_FOR_LEGACY_USE_ONLY, digest};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use crate::shared::lib::secret::Secret;
use crate::shared::lib::time::{now_ms, utc_iso};

/// How long one call may take: a camera on the far side of the tunnel answers in well under a second.
const CALL_TIMEOUT: Duration = Duration::from_secs(4);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(3);

/// Where a camera's ONVIF service answers, and the account it takes.
#[derive(Debug, Clone)]
pub struct OnvifTarget {
    /// `host:port`, such as `192.168.1.20:2020`.
    pub address: String,
    pub user: Option<String>,
    pub password: Option<Secret>,
}

/// The PTZ service of a camera and the profile it turns.
#[derive(Clone)]
struct Endpoint {
    ptz: String,
    profile: String,
}

pub struct Onvif {
    client: reqwest::Client,
    /// Each camera's endpoint by its address, once asked.
    endpoints: Mutex<HashMap<String, Endpoint>>,
}

impl Default for Onvif {
    fn default() -> Self {
        Self::new()
    }
}

impl Onvif {
    pub fn new() -> Self {
        let client =
            reqwest::Client::builder().timeout(CALL_TIMEOUT).connect_timeout(CONNECT_TIMEOUT).build().expect("the HTTP client starts");
        Self { client, endpoints: Mutex::new(HashMap::new()) }
    }

    /// Starts turning at `pan` and `tilt`, each from -1 to 1: right and up are positive. The camera stops by itself
    /// after `timeout`, rounded up to whole seconds, unless a [Onvif::stop] or another turn comes first.
    pub async fn turn(&self, target: &OnvifTarget, pan: f32, tilt: f32, timeout: Duration) -> Result<(), String> {
        let endpoint = self.endpoint(target).await?;
        let body = format!(
            r#"<ContinuousMove xmlns="{PTZ}"><ProfileToken>{}</ProfileToken><Velocity><PanTilt xmlns="{SCHEMA}" x="{pan:.3}" y="{tilt:.3}"/></Velocity><Timeout>PT{}S</Timeout></ContinuousMove>"#,
            escape(&endpoint.profile),
            whole_seconds(timeout),
        );
        self.call_or_forget(target, &endpoint.ptz, &body).await.map(drop)
    }

    /// Stops turning.
    pub async fn stop(&self, target: &OnvifTarget) -> Result<(), String> {
        let endpoint = self.endpoint(target).await?;
        let body = format!(
            r#"<Stop xmlns="{PTZ}"><ProfileToken>{}</ProfileToken><PanTilt>true</PanTilt><Zoom>false</Zoom></Stop>"#,
            escape(&endpoint.profile)
        );
        self.call_or_forget(target, &endpoint.ptz, &body).await.map(drop)
    }

    /// A call that forgets the endpoint when it fails, so the next one asks the camera again: it may have restarted
    /// with other services.
    async fn call_or_forget(&self, target: &OnvifTarget, url: &str, body: &str) -> Result<String, String> {
        let result = self.call(target, url, body).await;
        if result.is_err() {
            self.endpoints.lock().expect("the endpoints' lock holds").remove(&target.address);
        }
        result
    }

    async fn endpoint(&self, target: &OnvifTarget) -> Result<Endpoint, String> {
        if let Some(endpoint) = self.endpoints.lock().expect("the endpoints' lock holds").get(&target.address) {
            return Ok(endpoint.clone());
        }
        let device = format!("http://{}/onvif/device_service", target.address);
        let capabilities = self
            .call(
                target,
                &device,
                r#"<GetCapabilities xmlns="http://www.onvif.org/ver10/device/wsdl"><Category>All</Category></GetCapabilities>"#,
            )
            .await?;
        let service = |section: &str| {
            element(&capabilities, section).and_then(|inner| element(inner, "XAddr")).map(|url| local_url(&target.address, url.trim()))
        };
        let ptz = service("PTZ").ok_or("it has no PTZ service")?;
        let media = service("Media").ok_or("it has no media service")?;
        let profiles = self.call(target, &media, r#"<GetProfiles xmlns="http://www.onvif.org/ver10/media/wsdl"/>"#).await?;
        let profile = ptz_profile(&profiles).ok_or("none of its profiles turns")?;
        let endpoint = Endpoint { ptz, profile };
        self.endpoints.lock().expect("the endpoints' lock holds").insert(target.address.clone(), endpoint.clone());
        Ok(endpoint)
    }

    /// Sends one SOAP request and returns the answer, or what went wrong in words a person reads.
    async fn call(&self, target: &OnvifTarget, url: &str, body: &str) -> Result<String, String> {
        let envelope = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?><s:Envelope xmlns:s="http://www.w3.org/2003/05/soap-envelope"><s:Header>{}</s:Header><s:Body>{body}</s:Body></s:Envelope>"#,
            security(target)
        );
        let request = self.client.post(url).header("Content-Type", "application/soap+xml; charset=utf-8").body(envelope);
        let response = request.send().await.map_err(|error| failure(&error, &target.address))?;
        let status = response.status();
        let text = response.text().await.map_err(|_| "its answer broke off".to_owned())?;
        if status.is_success() && !text.contains(":Fault>") {
            return Ok(text);
        }
        if status == reqwest::StatusCode::UNAUTHORIZED || text.contains("NotAuthorized") || text.contains("FailedAuthentication") {
            return Err("it refused the account: check the user name and the password".into());
        }
        let reason = element(&text, "Text").or_else(|| element(&text, "Reason")).map(str::trim).filter(|reason| !reason.is_empty());
        Err(match reason {
            Some(reason) => format!("it refused: {reason}"),
            None => format!("it answered {status}"),
        })
    }
}

const PTZ: &str = "http://www.onvif.org/ver20/ptz/wsdl";
const SCHEMA: &str = "http://www.onvif.org/ver10/schema";

/// Why a request found no answer, in words a person reads.
fn failure(error: &reqwest::Error, address: &str) -> String {
    if error.is_connect() {
        format!("no connection to {address}")
    } else if error.is_timeout() {
        format!("no answer from {address} in {} s", CALL_TIMEOUT.as_secs())
    } else {
        format!("the request to {address} broke off")
    }
}

/// The WS-Security header: the digest is SHA-1 of a fresh nonce, the time, and the password, so the password never
/// crosses the wire.
fn security(target: &OnvifTarget) -> String {
    let Some(user) = &target.user else { return String::new() };
    let mut nonce = [0u8; 16];
    getrandom::fill(&mut nonce).expect("the system gives random bytes");
    let created = utc_iso(now_ms());
    let password = target.password.as_ref().map_or("", Secret::expose);
    let mut input = nonce.to_vec();
    input.extend_from_slice(created.as_bytes());
    input.extend_from_slice(password.as_bytes());
    let digest = STANDARD.encode(digest(&SHA1_FOR_LEGACY_USE_ONLY, &input));
    format!(
        concat!(
            r#"<Security s:mustUnderstand="1" xmlns="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-secext-1.0.xsd">"#,
            r#"<UsernameToken><Username>{}</Username>"#,
            r#"<Password Type="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-username-token-profile-1.0#PasswordDigest">{}</Password>"#,
            r#"<Nonce EncodingType="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-soap-message-security-1.0#Base64Binary">{}</Nonce>"#,
            r#"<Created xmlns="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-utility-1.0.xsd">{}</Created>"#,
            r#"</UsernameToken></Security>"#
        ),
        escape(user),
        digest,
        STANDARD.encode(nonce),
        created
    )
}

/// The token of the first media profile with a PTZ configuration, or of the first profile at all.
fn ptz_profile(profiles: &str) -> Option<String> {
    let mut first = None;
    let mut rest = profiles;
    while let Some(start) = find_open(rest, "Profiles") {
        let tag_end = rest[start..].find('>')? + start;
        let token = attribute(&rest[start..tag_end], "token");
        let body_end = rest[tag_end..].find(":Profiles>").map_or(rest.len(), |end| end + tag_end);
        if let Some(token) = token {
            if rest[tag_end..body_end].contains("PTZConfiguration") {
                return Some(token);
            }
            first.get_or_insert(token);
        }
        rest = &rest[body_end..];
    }
    first
}

/// The text inside the first element with this local name, whatever its prefix.
fn element<'a>(xml: &'a str, name: &str) -> Option<&'a str> {
    let start = find_open(xml, name)?;
    let open_end = xml[start..].find('>')? + start + 1;
    if xml[..open_end].ends_with("/>") {
        return Some("");
    }
    let close = [format!("</{name}>"), format!(":{name}>")];
    let mut at = open_end;
    loop {
        let found = xml[at..].find("</")? + at;
        let tag_end = xml[found..].find('>')? + found + 1;
        let tag = &xml[found..tag_end];
        if tag == close[0] || tag.ends_with(&close[1]) {
            return Some(&xml[open_end..found]);
        }
        at = tag_end;
    }
}

/// Where `<name` or `<prefix:name` opens, followed by a space, `>`, or `/`.
fn find_open(xml: &str, name: &str) -> Option<usize> {
    let mut at = 0;
    while let Some(found) = xml[at..].find('<') {
        let start = at + found;
        let rest = &xml[start + 1..];
        let tag = &rest[..rest.find([' ', '>', '/', '\t', '\r', '\n']).unwrap_or(rest.len())];
        let local = tag.rsplit_once(':').map_or(tag, |(_, local)| local);
        if local == name && !rest.starts_with('/') {
            return Some(start);
        }
        at = start + 1;
    }
    None
}

/// The value of `name="…"` in an opening tag.
fn attribute(tag: &str, name: &str) -> Option<String> {
    let key = format!(" {name}=\"");
    let start = tag.find(&key)? + key.len();
    let end = tag[start..].find('"')? + start;
    Some(tag[start..end].to_owned())
}

/// The camera's own URL with its host swapped for the address Sentinela reaches it at: through a tunnel or a NAT
/// the camera names an address of its own network.
fn local_url(address: &str, url: &str) -> String {
    let path = url.split_once("://").map_or(url, |(_, rest)| rest.find('/').map_or("/", |slash| &rest[slash..]));
    format!("http://{address}{path}")
}

/// Whole seconds, at least one: Tapo refuses a fraction in a duration.
fn whole_seconds(duration: Duration) -> u64 {
    duration.as_millis().div_ceil(1000).max(1) as u64
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
