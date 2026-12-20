//! `sentinela.toml`: one file for every setting, between the code's defaults and the environment.
//!
//! The file comes from `SENTINELA_CONFIG`, else `sentinela.toml` in the working folder, else
//! `/etc/sentinela/sentinela.toml`. Without one, the defaults and the environment are enough. `SENTINELA_PROFILE`
//! lays a `[profiles.<name>]` table over the common part, `${…}` takes values from the environment, and
//! `SENTINELA__<PATH>` overrides any key. Read once at start, and checked strictly: a typo stops the start.

mod model;
mod schema;

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

use serde_json::{Map, Value};

use crate::shared::infra::db::Backend;
use crate::shared::lib::expand::expand;
use crate::shared::lib::tree::{self, Step};

pub use model::{AlarmTrigger, CameraAccount, CameraConfig, CameraProfile, Config, Storage, TelegramRole, TelegramUser};

/// The environment, as a map, so a load reads no global state.
pub type Env = BTreeMap<String, String>;

/// The process's environment. Variables that aren't UTF-8 are skipped.
pub fn environment() -> Env {
    std::env::vars_os().filter_map(|(name, value)| Some((name.into_string().ok()?, value.into_string().ok()?))).collect()
}

/// Where the file is looked for when `SENTINELA_CONFIG` doesn't name it.
pub const DEFAULT_PATHS: [&str; 2] = ["sentinela.toml", "/etc/sentinela/sentinela.toml"];

/// Variables under their own names, each the same as a `SENTINELA__` one. `CAMERAS` is handled apart.
const OWN_NAMES: [(&str, &str); 10] = [
    ("SENTINELA_PORT", "server.port"),
    ("CAMERA_USER", "camera_account.user"),
    ("CAMERA_PASSWORD", "camera_account.password"),
    ("TELEGRAM_BOT_TOKEN", "telegram.bot_token"),
    ("TELEGRAM_LOGIN_SECRET", "telegram.login_secret"),
    ("AWS_ACCESS_KEY_ID", "storage.access_key_id"),
    ("AWS_SECRET_ACCESS_KEY", "storage.secret_access_key"),
    ("DATABASE_URL", "database.url"),
    ("DATABASE_PASSWORD", "database.password"),
    ("HEARTBEAT_URL", "link.heartbeat_url"),
];

/// Why the start stops. The message names the field's path and never a secret's value.
#[derive(Debug)]
pub struct ConfigError(pub String);

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Where a value comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    Default,
    File,
    Env(String),
}

/// One setting after the load, for `sentinela config check`.
#[derive(Debug, Clone)]
pub struct Setting {
    pub path: String,
    pub value: Value,
    pub secret: bool,
    pub source: Source,
}

/// The settings and how they came together.
#[derive(Debug, Clone)]
pub struct Loaded {
    pub config: Config,
    /// The file's path, or none without a file.
    pub origin: Option<String>,
    pub profile: Option<String>,
    /// Worth a line in the log at start. They name paths and variables, never a value.
    pub warnings: Vec<String>,
    pub settings: Vec<Setting>,
}

/// The JSON Schema of `sentinela.toml`, for an editor and for the checks below.
pub fn schema() -> Value {
    let mut schema = schemars::schema_for!(Config).to_value();
    if let Value::Object(table) = &mut schema {
        table
            .insert("$id".into(), Value::String("https://raw.githubusercontent.com/MairwunNx/sentinela/main/sentinela.schema.json".into()));
    }
    schema
}

/// Finds, reads, and checks the settings. Any [ConfigError] stops the start.
pub fn load(env: &Env) -> Result<Loaded, ConfigError> {
    let fail = |message: String| ConfigError(message);
    let mut warnings = Vec::new();
    let schema = schema();
    let lookup = |name: &str| env.get(name).cloned();

    let named = env.get("SENTINELA_CONFIG").map(|path| path.trim()).filter(|path| !path.is_empty());
    if let Some(path) = named
        && !Path::new(path).is_file()
    {
        return Err(fail(format!("SENTINELA_CONFIG names {path}, which isn't a file")));
    }
    let origin =
        named.map(str::to_owned).or_else(|| DEFAULT_PATHS.iter().find(|path| Path::new(path).is_file()).map(|path| (*path).to_owned()));
    let profile = env.get("SENTINELA_PROFILE").map(|name| name.trim().to_owned()).filter(|name| !name.is_empty());

    let file = match &origin {
        Some(path) => {
            let text = std::fs::read_to_string(path).map_err(|error| fail(format!("Can't read {path}: {error}")))?;
            let parsed: Value = toml::from_str(&text).map_err(|error| fail(format!("{path} isn't valid TOML: {}", error.message())))?;
            let Value::Object(mut parsed) = parsed else { unreachable!("a TOML document is a table") };
            let profiles = match parsed.remove("profiles") {
                None => Map::new(),
                Some(Value::Object(profiles)) => profiles,
                Some(_) => return Err(fail("profiles: must be a table of profiles".into())),
            };
            let base = Value::Object(parsed);
            let merged = match &profile {
                Some(name) => tree::merge(base, profile_of(&profiles, name, &mut Vec::new())?),
                None => {
                    if !profiles.is_empty() {
                        let names = profiles.keys().cloned().collect::<Vec<_>>().join(", ");
                        warnings
                            .push(format!("{path} has profiles ({names}), but SENTINELA_PROFILE picks none: only the common part applies"));
                    }
                    base
                }
            };
            expand_all(merged, &lookup, &mut Vec::new(), &mut warnings).map_err(fail)?
        }
        None if profile.is_some() => {
            return Err(fail(format!(
                "SENTINELA_PROFILE is {}, but there's no sentinela.toml (SENTINELA_CONFIG, {})",
                profile.unwrap_or_default(),
                DEFAULT_PATHS.join(", ")
            )));
        }
        None => Value::Object(Map::new()),
    };

    let defaults = serde_json::to_value(Config::default()).expect("the defaults serialize");
    let mut merged = tree::merge(defaults, file.clone());
    let overridden = apply_env(&mut merged, env).map_err(fail)?;
    schema::coerce(&mut merged, &schema);

    let config: Config = serde_path_to_error::deserialize(merged.clone()).map_err(|error| {
        let path = error.path().to_string();
        let at = if path == "." { String::new() } else { format!("{path}: ") };
        let steps: Vec<Step> = error
            .path()
            .iter()
            .filter_map(|segment| match segment {
                serde_path_to_error::Segment::Seq { index } => Some(Step::Index(*index)),
                serde_path_to_error::Segment::Map { key } => Some(Step::Key(key.clone())),
                _ => None,
            })
            .collect();
        // A type error quotes the value: never a secret's.
        if schema::is_secret(&schema, &steps) { fail(format!("{at}must be text")) } else { fail(format!("{at}{}", error.into_inner())) }
    })?;
    schema::check_ranges(&merged, &schema).map_err(fail)?;
    let config = validate(config, &mut warnings).map_err(fail)?;

    let effective = serde_json::to_value(&config).expect("the settings serialize");
    let settings = tree::leaves(&effective)
        .into_iter()
        .map(|(steps, value)| {
            let path = tree::path(&steps);
            let source = match overridden
                .iter()
                .find(|(at, _)| path == *at || path.starts_with(&format!("{at}.")) || path.starts_with(&format!("{at}[")))
            {
                Some((_, name)) => Source::Env(name.clone()),
                None if tree::get(&file, &steps).is_some() => Source::File,
                None => Source::Default,
            };
            Setting { path, value: value.clone(), secret: schema::is_secret(&schema, &steps), source }
        })
        .collect();
    Ok(Loaded { config, origin, profile, warnings, settings })
}

/// A profile with the ones it `extends` under it.
fn profile_of(profiles: &Map<String, Value>, name: &str, seen: &mut Vec<String>) -> Result<Value, ConfigError> {
    if seen.iter().any(|seen| seen == name) {
        seen.push(name.to_owned());
        return Err(ConfigError(format!("profiles: {} extends itself", seen.join(" → "))));
    }
    let Some(profile) = profiles.get(name) else {
        let known = if profiles.is_empty() {
            "no profiles".to_owned()
        } else {
            format!("only {}", profiles.keys().cloned().collect::<Vec<_>>().join(", "))
        };
        return Err(ConfigError(format!("SENTINELA_PROFILE is {name}, but sentinela.toml has {known}")));
    };
    let Value::Object(own) = profile else { return Err(ConfigError(format!("profiles.{name}: must be a table"))) };
    let mut own = own.clone();
    seen.push(name.to_owned());
    match own.remove("extends") {
        None => Ok(Value::Object(own)),
        Some(Value::String(parent)) => Ok(tree::merge(profile_of(profiles, &parent, seen)?, Value::Object(own))),
        Some(_) => Err(ConfigError(format!("profiles.{name}.extends: must be a profile's name"))),
    }
}

/// Expands `${…}` in every text of the file.
fn expand_all(
    node: Value,
    lookup: &impl Fn(&str) -> Option<String>,
    at: &mut Vec<Step>,
    warnings: &mut Vec<String>,
) -> Result<Value, String> {
    Ok(match node {
        Value::String(text) => Value::String(expand(&text, lookup, &tree::path(at), warnings)?),
        Value::Array(items) => Value::Array(
            items
                .into_iter()
                .enumerate()
                .map(|(index, item)| {
                    at.push(Step::Index(index));
                    let item = expand_all(item, lookup, at, warnings);
                    at.pop();
                    item
                })
                .collect::<Result<_, _>>()?,
        ),
        Value::Object(table) => Value::Object(
            table
                .into_iter()
                .map(|(key, value)| {
                    at.push(Step::Key(key.clone()));
                    let value = expand_all(value, lookup, at, warnings);
                    at.pop();
                    Ok((key, value?))
                })
                .collect::<Result<_, String>>()?,
        ),
        other => other,
    })
}

/// Lays the environment over the tree and returns each path it set with the variable that set it. Own names go
/// first, `CAMERAS` next, `SENTINELA__<PATH>` last, so the most specific wins. Empty variables count as unset.
fn apply_env(tree: &mut Value, env: &Env) -> Result<Vec<(String, String)>, String> {
    let mut set = Vec::new();
    for (name, path) in OWN_NAMES {
        if let Some(value) = env.get(name).filter(|value| !value.trim().is_empty()) {
            let steps: Vec<Step> = path.split('.').map(|key| Step::Key(key.into())).collect();
            tree::set(tree, &steps, Value::String(value.clone())).map_err(|error| format!("{name}: {error}"))?;
            set.push((path.to_owned(), name.to_owned()));
        }
    }
    if let Some(cameras) = env.get("CAMERAS").filter(|value| !value.trim().is_empty()) {
        set.extend(apply_cameras(tree, cameras)?);
    }
    for (name, value) in env {
        let Some(rest) = name.strip_prefix("SENTINELA__") else { continue };
        if value.trim().is_empty() {
            continue;
        }
        let steps = rest
            .split("__")
            .map(|part| match part.parse::<usize>() {
                _ if part.is_empty() => Err(format!("{name}: an empty part in the path")),
                Ok(index) => Ok(Step::Index(index)),
                Err(_) => Ok(Step::Key(part.to_ascii_lowercase())),
            })
            .collect::<Result<Vec<_>, _>>()?;
        if !matches!(steps.first(), Some(Step::Key(_))) {
            return Err(format!("{name}: the path starts with a table's name"));
        }
        tree::set(tree, &steps, Value::String(value.clone())).map_err(|error| format!("{name}: {error}"))?;
        set.push((tree::path(&steps), name.clone()));
    }
    Ok(set)
}

/// `CAMERAS=hallway=192.168.1.20,garden=192.168.1.21`, the list the tunnel stack reads too. A camera the file
/// already has under that name takes the address and keeps its other fields; a new one joins with the defaults.
fn apply_cameras(tree: &mut Value, cameras: &str) -> Result<Vec<(String, String)>, String> {
    let list = tree.get_mut("cameras").and_then(Value::as_array_mut).ok_or("cameras: must be a list")?;
    let mut set = Vec::new();
    for pair in cameras.split(',').map(str::trim).filter(|pair| !pair.is_empty()) {
        let Some((name, address)) = pair.split_once('=') else {
            return Err(format!("CAMERAS: {pair} isn't name=address"));
        };
        let (name, address) = (name.trim(), address.trim());
        match list.iter().position(|camera| camera.get("name").and_then(Value::as_str) == Some(name)) {
            Some(index) => {
                let camera = list[index].as_object_mut().ok_or_else(|| format!("cameras[{index}]: must be a table"))?;
                camera.remove("url");
                camera.insert("address".into(), Value::String(address.into()));
                set.push((format!("cameras[{index}].address"), "CAMERAS".into()));
            }
            None => {
                set.push((format!("cameras[{}]", list.len()), "CAMERAS".into()));
                list.push(serde_json::json!({ "name": name, "address": address }));
            }
        }
    }
    Ok(set)
}

/// Rules the types can't hold: names, a camera's address or URL, unknown zones.
fn validate(mut config: Config, warnings: &mut Vec<String>) -> Result<Config, String> {
    if !is_log_filter(&config.log.level) {
        return Err(format!("log.level: {} isn't a level or a filter such as info,sentinela=debug", config.log.level));
    }
    if config.storage.data_dir.trim().is_empty() {
        return Err("storage.data_dir: must name a folder".into());
    }
    let mut names = Vec::new();
    for (index, camera) in config.cameras.iter_mut().enumerate() {
        let at = format!("cameras[{index}]");
        if !is_name(&camera.name) {
            return Err(format!("{at}.name: {:?} must be 1–32 lower-case letters, digits, and hyphens", camera.name));
        }
        if names.contains(&camera.name) {
            return Err(format!("{at}.name: {} is already taken by another camera", camera.name));
        }
        names.push(camera.name.clone());
        for (zone_index, zone) in camera.zones.iter().enumerate() {
            if !is_name(zone) {
                return Err(format!("{at}.zones[{zone_index}]: {zone:?} must be 1–32 lower-case letters, digits, and hyphens"));
            }
        }
        for (mask_index, rect) in camera.mask.iter().enumerate() {
            check_rect(rect).map_err(|why| format!("{at}.mask[{mask_index}]: {why}"))?;
        }
        for (area_index, area) in camera.areas.iter().enumerate() {
            check_rect(&area.rect).map_err(|why| format!("{at}.areas[{area_index}].rect: {why}"))?;
            if !camera.zones.contains(&area.zone) {
                return Err(format!("{at}.areas[{area_index}].zone: {} isn't one of the camera's zones", area.zone));
            }
        }
        camera.ptz = Some(camera.ptz.unwrap_or(camera.profile == CameraProfile::Tapo));
        if camera.onvif_port == Some(0) {
            return Err(format!("{at}.onvif_port: a port from 1 to 65535"));
        }
        camera.address = camera.address.take().filter(|address| !address.trim().is_empty());
        camera.url = camera.url.take().filter(|url| !url.trim().is_empty());
        camera.sub_url = camera.sub_url.take().filter(|url| !url.trim().is_empty());
        match (&camera.address, &camera.url) {
            (Some(_), Some(_)) => return Err(format!("{at}: give address or url, not both")),
            (None, None) => return Err(format!("{at}: needs an address, or a url for a camera without a profile")),
            (Some(address), None) => {
                if camera.profile == CameraProfile::Generic {
                    return Err(format!("{at}.url: the generic profile needs the full URL, not an address"));
                }
                if address.contains(['/', '@', ' ']) {
                    return Err(format!("{at}.address: a host or an IP address with an optional port, such as 192.168.1.20:554"));
                }
                if camera.sub_url.is_some() {
                    return Err(format!("{at}.sub_url: goes with url; the profile builds the substream from the address"));
                }
            }
            (None, Some(_)) => {}
        }
        for (field, url) in [("url", &camera.url), ("sub_url", &camera.sub_url)] {
            if let Some(url) = url
                && !(url.starts_with("rtsp://") || url.starts_with("rtsps://"))
            {
                return Err(format!("{at}.{field}: must start with rtsp:// or rtsps://"));
            }
        }
    }
    for (index, zone) in config.arming.entry_zones.iter().enumerate() {
        if !config.cameras.iter().any(|camera| camera.zones.contains(zone)) && !config.cameras.is_empty() {
            warnings.push(format!("arming.entry_zones[{index}]: no camera watches zone {zone}, so no entry delay applies there"));
        }
    }
    for (index, user) in config.telegram.users.iter_mut().enumerate() {
        let at = format!("telegram.users[{index}]");
        user.username = user.username.take().map(|name| name.trim().trim_start_matches('@').to_owned()).filter(|name| !name.is_empty());
        match (user.id, &user.username) {
            (Some(_), Some(_)) => return Err(format!("{at}: give id or username, not both")),
            (None, None) => return Err(format!("{at}: needs an id or a username")),
            (Some(id), None) if id <= 0 => return Err(format!("{at}.id: a user's ID is a positive number")),
            (None, Some(name))
                if !(5..=32).contains(&name.len()) || !name.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_') =>
            {
                return Err(format!("{at}.username: {name:?} must be 5–32 letters, digits, and underscores"));
            }
            _ => {}
        }
    }
    if config.alarm.triggers.is_empty() {
        return Err("alarm.triggers: name at least one, such as person: without one nothing raises the alarm".into());
    }
    let mut triggers = Vec::new();
    for trigger in config.alarm.triggers.drain(..) {
        if !triggers.contains(&trigger) {
            triggers.push(trigger);
        }
    }
    config.alarm.triggers = triggers;
    let mut seen = Vec::new();
    for (index, user) in config.telegram.users.iter().enumerate() {
        let key = user.id.map(|id| id.to_string()).or_else(|| user.username.as_ref().map(|name| name.to_ascii_lowercase()));
        if seen.contains(&key) {
            return Err(format!("telegram.users[{index}]: already listed"));
        }
        seen.push(key);
    }
    if !config.cameras.iter().any(|camera| camera.enabled) {
        warnings.push("cameras: none is on, so there's nothing to guard".into());
    }
    let people = &config.people;
    if people.hits > people.window {
        return Err(format!("people.hits: {} can't be more than people.window, {}", people.hits, people.window));
    }
    if people.label.trim().is_empty() {
        return Err("people.label: must name the model's label for a person".into());
    }
    if people.enabled && !config.detection.motion {
        warnings.push("people.enabled: person detection waits for motion, and detection.motion is off".into());
    } else if people.enabled {
        for (key, path) in [("people.model", &people.model), ("people.labels", &people.labels)] {
            if !std::path::Path::new(path).is_file() {
                warnings.push(format!("{key}: no file at {path}, so person detection is off"));
            }
        }
    }
    let notify = &mut config.notify;
    notify.web_url = notify.web_url.take().map(|url| url.trim().trim_end_matches('/').to_owned()).filter(|url| !url.is_empty());
    if let Some(url) = &notify.web_url
        && !(url.starts_with("https://") || url.starts_with("http://"))
    {
        return Err("notify.web_url: must start with https:// or http://".into());
    }
    let mut hooks: Vec<&str> = Vec::new();
    for (index, webhook) in notify.webhooks.iter().enumerate() {
        let at = format!("notify.webhooks[{index}]");
        if !is_name(&webhook.name) {
            return Err(format!("{at}.name: {:?} must be 1–32 lower-case letters, digits, and hyphens", webhook.name));
        }
        if hooks.contains(&webhook.name.as_str()) {
            return Err(format!("{at}.name: {} is already taken by another webhook", webhook.name));
        }
        hooks.push(&webhook.name);
        if !(webhook.url.starts_with("https://") || webhook.url.starts_with("http://")) {
            return Err(format!("{at}.url: must start with https:// or http://"));
        }
    }
    if !notify.webhooks.is_empty() && notify.web_url.is_none() {
        warnings.push("notify.web_url: unset, so the webhooks get no links for their actions".into());
    }
    let storage = &mut config.storage;
    storage.endpoint = storage.endpoint.take().filter(|endpoint| !endpoint.trim().is_empty());
    storage.bucket = storage.bucket.take().filter(|bucket| !bucket.trim().is_empty());
    if let Some(endpoint) = &storage.endpoint
        && !(endpoint.starts_with("https://") || endpoint.starts_with("http://"))
    {
        return Err("storage.endpoint: must start with https:// or http://".into());
    }
    if let Some(bucket) = &storage.bucket
        && !(3..=63).contains(&bucket.len())
    {
        return Err(format!("storage.bucket: {bucket:?} must be 3–63 characters"));
    }
    for secret in [
        &mut config.camera_account.password,
        &mut config.telegram.bot_token,
        &mut config.telegram.login_secret,
        &mut storage.access_key_id,
        &mut storage.secret_access_key,
        &mut config.database.password,
        &mut config.link.heartbeat_url,
    ] {
        *secret = secret.take().filter(|secret| !secret.expose().is_empty());
    }
    config.camera_account.user = config.camera_account.user.take().filter(|user| !user.is_empty());
    let go2rtc = &mut config.go2rtc;
    go2rtc.url = go2rtc.url.take().map(|url| url.trim().trim_end_matches('/').to_owned()).filter(|url| !url.is_empty());
    if let Some(url) = &go2rtc.url
        && !(url.starts_with("http://") || url.starts_with("https://"))
    {
        return Err("go2rtc.url: must start with http:// or https://".into());
    }
    go2rtc.rtsp_url = go2rtc.rtsp_url.take().map(|url| url.trim().trim_end_matches('/').to_owned()).filter(|url| !url.is_empty());
    if let Some(url) = &go2rtc.rtsp_url
        && !url.starts_with("rtsp://")
    {
        return Err("go2rtc.rtsp_url: must start with rtsp://".into());
    }
    if go2rtc.rtsp_url.is_none() {
        go2rtc.rtsp_url = go2rtc.url.as_deref().and_then(rtsp_beside);
    }
    if go2rtc.url.is_none() && config.cameras.iter().any(|camera| camera.enabled) {
        warnings.push("go2rtc.url: empty, so no stream is pulled while the home is guarded and only the cameras' ports are checked".into());
    }
    let link = &mut config.link;
    link.router = link.router.take().map(|router| router.trim().to_owned()).filter(|router| !router.is_empty());
    if let Some(router) = &link.router
        && router.parse::<std::net::Ipv4Addr>().is_err()
    {
        return Err(format!("link.router: {router:?} must be an IPv4 address, such as 10.77.0.2"));
    }
    if let Some(url) = &link.heartbeat_url
        && !(url.expose().starts_with("https://") || url.expose().starts_with("http://"))
    {
        return Err("link.heartbeat_url: must start with https:// or http://".into());
    }
    if link.lost_seconds < link.check_seconds * 2 {
        return Err(format!(
            "link.lost_seconds: {} is less than two checks of {} s, so one late answer would count as a lost link",
            link.lost_seconds, link.check_seconds
        ));
    }
    let database = &mut config.database;
    let url = database.url.take().map(|url| url.trim().to_owned()).filter(|url| !url.is_empty());
    let url = url.unwrap_or_else(|| format!("sqlite://{}/sentinela.db", config.storage.data_dir.trim_end_matches('/')));
    let backend = Backend::of(&url).ok_or("database.url: must start with sqlite://, postgres://, or mysql://")?;
    if backend == Backend::Sqlite {
        if database.password.is_some() {
            warnings.push("database.password: SQLite has no password, so it's ignored".into());
        }
    } else if url_has_password(&url) && database.password.is_some() {
        return Err("database.url: holds a password, and database.password gives another: keep one, in DATABASE_PASSWORD".into());
    }
    database.url = Some(url);
    validate_web(&mut config, warnings)?;
    let storage = &config.storage;
    let set = [storage.endpoint.is_some(), storage.bucket.is_some(), storage.access_key_id.is_some(), storage.secret_access_key.is_some()];
    if set.contains(&true) && set.contains(&false) {
        warnings.push(
            "storage: the bucket needs endpoint, bucket, access_key_id, and secret_access_key: without all four nothing is uploaded".into(),
        );
    } else if !set.contains(&true) {
        warnings.push("storage: no bucket yet, so recordings only wait in the upload queue".into());
    }
    Ok(config)
}

/// The web app's address, the header with the visitor's address, and what the sign-in needs.
fn validate_web(config: &mut Config, warnings: &mut Vec<String>) -> Result<(), String> {
    let web = &mut config.web;
    web.public_url = web.public_url.take().map(|url| url.trim().trim_end_matches('/').to_owned()).filter(|url| !url.is_empty());
    if let Some(url) = &web.public_url {
        let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://"));
        match rest {
            None => return Err("web.public_url: must start with https://, or http:// for a test on your own machine".into()),
            Some(host) if host.is_empty() || host.contains(['/', '?', '#', '@', ' ']) => {
                return Err("web.public_url: the scheme and the host only, such as https://sec.example.com".into());
            }
            Some(_) => {}
        }
    }
    web.client_ip_header = web.client_ip_header.take().map(|name| name.trim().to_ascii_lowercase()).filter(|name| !name.is_empty());
    if let Some(name) = &web.client_ip_header
        && !name.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    {
        return Err(format!("web.client_ip_header: {name:?} isn't a header's name"));
    }
    let telegram = &config.telegram;
    if let Some(token) = &telegram.bot_token
        && bot_id(token.expose()).is_none()
    {
        return Err("telegram.bot_token: isn't a token from @BotFather, which starts with the bot's number and a colon".into());
    }
    if telegram.users.is_empty() {
        warnings.push("telegram.users: nobody is listed, so nobody can sign in to the web app".into());
    } else if telegram.bot_token.is_none() {
        warnings.push("telegram.bot_token: unset, so nobody can sign in to the web app".into());
    } else if telegram.login_secret.is_some() && config.web.public_url.is_none() {
        warnings.push("web.public_url: unset, so the sign-in in a browser is off: only the Mini App signs in".into());
    }
    Ok(())
}

/// `[left, top, right, bottom]` within the picture, with some width and height.
fn check_rect(rect: &[f64; 4]) -> Result<(), String> {
    if rect.iter().any(|edge| !(0.0..=1.0).contains(edge)) {
        return Err("each edge is a fraction of the picture from 0 to 1".into());
    }
    if rect[0] >= rect[2] || rect[1] >= rect[3] {
        return Err("left must be less than right, and top less than bottom".into());
    }
    Ok(())
}

/// go2rtc's RTSP server beside its API: the API's host with port 8554.
fn rtsp_beside(api: &str) -> Option<String> {
    let rest = api.split_once("://")?.1;
    let authority = &rest[..rest.find(['/', '?']).unwrap_or(rest.len())];
    let host = match authority.rsplit_once(':') {
        Some((host, port)) if port.bytes().all(|byte| byte.is_ascii_digit()) && !authority.ends_with(']') => host,
        _ => authority,
    };
    (!host.is_empty()).then(|| format!("rtsp://{host}:8554"))
}

/// The bot's number: the part of its token before the colon.
pub fn bot_id(token: &str) -> Option<i64> {
    token.split_once(':').and_then(|(id, _)| id.parse::<i64>().ok()).filter(|id| *id > 0)
}

/// `info`, or directives such as `info,sentinela=debug`: each a level or `target=level`.
fn is_log_filter(filter: &str) -> bool {
    const LEVELS: [&str; 6] = ["trace", "debug", "info", "warn", "error", "off"];
    filter.split(',').map(str::trim).all(|directive| match directive.split_once('=') {
        Some((target, level)) => {
            !target.is_empty()
                && target.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"_:-".contains(&byte))
                && LEVELS.contains(&level.to_ascii_lowercase().as_str())
        }
        None => LEVELS.contains(&directive.to_ascii_lowercase().as_str()),
    })
}

/// `scheme://user:password@host…`.
fn url_has_password(url: &str) -> bool {
    let Some((_, rest)) = url.split_once("://") else { return false };
    let authority = &rest[..rest.find(['/', '?']).unwrap_or(rest.len())];
    authority.rfind('@').is_some_and(|at| authority[..at].contains(':'))
}

fn is_name(name: &str) -> bool {
    (1..=32).contains(&name.len()) && name.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}
