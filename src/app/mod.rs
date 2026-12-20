mod commands;
mod container;
mod routes;

use std::net::SocketAddr;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use tokio::sync::watch;

use crate::features::{
    advance_mode, check_config, check_link, deliver_notification, detect_motion, detect_people, detect_sound, follow_incidents,
    handle_event, record_video, send_heartbeat, show_config_schema, snapshot_database, store_recordings, store_stills,
};
use crate::shared::infra::config::{self, Config};
use crate::shared::infra::log;

const USAGE: &str = "Usage:
  sentinela                   run the service
  sentinela config check      check sentinela.toml and print every value with where it comes from
  sentinela config schema     print the JSON Schema of sentinela.toml";

/// Runs the service, or one of the config commands.
pub fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let env = config::environment();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [] => serve(&env),
        ["config", "check"] => check_config::run(&check_config::CheckConfig::new(), config::load(&env)),
        ["config", "schema"] => show_config_schema::run(&show_config_schema::ShowConfigSchema::new()),
        ["help" | "--help" | "-h"] => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

/// Loads the config, which stops the start on any mistake, then serves until Ctrl+C or SIGTERM.
fn serve(env: &config::Env) -> ExitCode {
    let loaded = match config::load(env) {
        Ok(loaded) => loaded,
        Err(error) => {
            eprintln!("Sentinela can't start: {error}");
            return ExitCode::from(2);
        }
    };
    log::init(&loaded.config.log.level);
    match (&loaded.origin, &loaded.profile) {
        (Some(origin), profile) => tracing::info!(file = %origin, profile = profile.as_deref().unwrap_or("none"), "Config read"),
        (None, _) => tracing::info!("No sentinela.toml: the defaults and the environment only"),
    }
    for warning in &loaded.warnings {
        tracing::warn!("{warning}");
    }
    let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build().expect("the runtime starts");
    runtime.block_on(run(loaded.config))
}

/// How long a stop may take before the process exits anyway: `docker stop` kills at 10 seconds.
const STOP_BUDGET: Duration = Duration::from_secs(8);
/// How long the recorder may take to close its segments at a stop.
const CLOSE_SEGMENTS: Duration = Duration::from_secs(3);
/// When the last upload at a stop gives up: what's left waits in the queue for the next start.
const LAST_UPLOAD: Duration = Duration::from_millis(8500);

async fn run(config: Config) -> ExitCode {
    let mut container = match container::Container::new(&config).await {
        Ok(container) => container,
        Err(error) => {
            tracing::error!("Sentinela can't start: {error}");
            return ExitCode::FAILURE;
        }
    };
    match container.resume_guard.run().await {
        Ok(resumed) => {
            if !resumed.clean_stop {
                tracing::warn!("The last run didn't stop cleanly");
            }
            tracing::info!(
                mode = resumed.state.mode.as_str(),
                previous_version = resumed.previous_version.as_deref().unwrap_or("none"),
                "Guard resumed"
            );
        }
        Err(error) => {
            tracing::error!("Can't resume the guard: {error}");
            return ExitCode::FAILURE;
        }
    }
    // Delays that ran out while the service was down end now, not a second later.
    if let Err(error) = container.advance_mode.run().await {
        tracing::error!("Can't advance the guard's mode: {error}");
    }

    let (stop, stopped) = watch::channel(false);
    let (bus, bus_out) = container.bus.take().expect("the bus starts once");
    let mut tasks = Vec::new();
    tasks.push(tokio::spawn(advance_mode::run(container.advance_mode.clone(), stopped.clone())));
    tasks.push(tokio::spawn(handle_event::run(container.handle_event.clone(), bus_out)));
    tasks.push(tokio::spawn(follow_incidents::run(container.follow_incidents.clone(), stopped.clone())));
    let outbox = container.outbox.take().expect("the outbox starts once");
    tasks.push(tokio::spawn(deliver_notification::run(container.deliver_notification.clone(), outbox)));
    let inbox = container.inbox.take().expect("the inbox starts once");
    tasks.push(tokio::spawn(container.commands.clone().run(inbox)));
    if let Some(telegram) = container.telegram.clone() {
        let inbox = container.inbox_sender.clone();
        let app = config.web.public_url.clone().map(|url| (commands::app_button(), url));
        tracing::info!("Telegram listens for commands");
        tasks.push(tokio::spawn(async move {
            telegram.prepare(&commands::menu(), app).await;
            telegram.listen(inbox).await
        }));
        match container.list_recipients.run().await {
            Ok(recipients) => {
                for silent in recipients.iter().filter(|recipient| !recipient.reachable) {
                    tracing::warn!(
                        user = silent.name,
                        role = silent.role.as_str(),
                        "Can't receive notifications: never wrote to the bot, so it may not write first"
                    );
                }
            }
            Err(error) => tracing::error!("Can't list the recipients: {error}"),
        }
    }
    let mut views = container.scene.subscribe();
    tasks.push(tokio::spawn(async move {
        loop {
            match views.recv().await {
                Ok(camera) => tracing::debug!(camera, "The camera's view changed"),
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {}
                Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
            }
        }
    }));
    let (link, every) = container.check_link.clone();
    tasks.push(tokio::spawn(check_link::run(link, every, stopped.clone())));
    if let Some((heartbeat, every)) = container.send_heartbeat.clone() {
        tasks.push(tokio::spawn(send_heartbeat::run(heartbeat, every, stopped.clone())));
    }
    if let Some(detect) = container.detect_motion.clone() {
        tasks.push(tokio::spawn(detect_motion::run(detect, stopped.clone())));
    }
    if let Some(detect) = container.detect_sound.clone() {
        tasks.push(tokio::spawn(detect_sound::run(detect, stopped.clone())));
    }
    if let Some(detect) = container.detect_people.clone() {
        tasks.push(tokio::spawn(detect_people::run(detect, stopped.clone())));
    }
    if let Some(snapshot) = &container.snapshot_database {
        tasks.push(tokio::spawn(snapshot_database::run(snapshot.clone(), stopped.clone())));
    }
    let recorder = container
        .record_video
        .take()
        .map(|(record_video, targets, guarded)| tokio::spawn(record_video::run(record_video, targets, guarded, stopped.clone())));
    tasks.push(tokio::spawn(store_recordings::run(container.store_recordings.clone(), stopped.clone())));
    tasks.push(tokio::spawn(store_stills::run(container.store_stills.clone(), stopped.clone())));
    for source in container.sources.drain(..) {
        tracing::info!(source = source.name(), "Source starts");
        tasks.push(tokio::spawn(source.run(bus.clone())));
    }
    drop(bus);

    let router = routes::router(&container).into_make_service_with_connect_info::<SocketAddr>();
    let listener = match tokio::net::TcpListener::bind(("0.0.0.0", config.server.port)).await {
        Ok(listener) => listener,
        Err(error) => {
            tracing::error!(port = config.server.port, "Can't listen: {error}");
            return ExitCode::FAILURE;
        }
    };
    let mut stopped_for_server = stopped.clone();
    let server = tokio::spawn(async move {
        axum::serve(listener, router)
            .with_graceful_shutdown(async move {
                while !*stopped_for_server.borrow_and_update() {
                    if stopped_for_server.changed().await.is_err() {
                        break;
                    }
                }
            })
            .await
    });
    let metrics_server = if config.metrics.port > 0 {
        let listener = match tokio::net::TcpListener::bind(("0.0.0.0", config.metrics.port)).await {
            Ok(listener) => listener,
            Err(error) => {
                tracing::error!(port = config.metrics.port, "Can't listen for metrics: {error}");
                return ExitCode::FAILURE;
            }
        };
        let router = routes::metrics_router(container.serve_metrics.clone());
        let mut stopped_for_metrics = stopped.clone();
        Some(tokio::spawn(async move {
            axum::serve(listener, router)
                .with_graceful_shutdown(async move {
                    while !*stopped_for_metrics.borrow_and_update() {
                        if stopped_for_metrics.changed().await.is_err() {
                            break;
                        }
                    }
                })
                .await
        }))
    } else {
        None
    };
    tracing::info!(port = config.server.port, metrics_port = config.metrics.port, version = env!("CARGO_PKG_VERSION"), "Sentinela listens");

    shutdown().await;
    let started = Instant::now();
    let _ = stop.send(true);
    let drain = tokio::time::timeout(STOP_BUDGET, async {
        let _ = server.await;
        if let Some(metrics_server) = metrics_server {
            let _ = metrics_server.await;
        }
    });
    // The open segments close and go up while the requests drain.
    let store_recordings = container.store_recordings.clone();
    let recordings = async move {
        let deadline = tokio::time::Instant::from_std(started + LAST_UPLOAD);
        if let Some(recorder) = recorder
            && tokio::time::timeout(CLOSE_SEGMENTS, recorder).await.is_err()
        {
            tracing::warn!("The recorder didn't close its segments within {} s", CLOSE_SEGMENTS.as_secs());
        }
        match tokio::time::timeout_at(deadline, store_recordings.run(Some(deadline))).await {
            Ok(Ok(stored)) => tracing::info!(uploaded = stored.uploaded, "Last upload done"),
            Ok(Err(error)) => tracing::error!("Can't upload the last segments: {error}"),
            Err(_) => tracing::warn!("The last upload ran out of time: the rest waits in the queue"),
        }
    };
    let (drained, ()) = tokio::join!(drain, recordings);
    if drained.is_err() {
        tracing::warn!("Requests still ran after {} s: stopping anyway", STOP_BUDGET.as_secs());
    }
    for task in tasks {
        task.abort();
    }
    if let Err(error) = container.stop_service.run().await {
        tracing::error!("Can't record the stop: {error}");
    }
    tracing::info!(took_ms = started.elapsed().as_millis() as u64, "Sentinela stopped");
    ExitCode::SUCCESS
}

/// Ctrl+C or SIGTERM, which `docker stop` sends.
async fn shutdown() {
    let ctrl_c = async { tokio::signal::ctrl_c().await.expect("Ctrl+C can be caught") };
    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).expect("SIGTERM can be caught").recv().await;
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
    tracing::info!("Sentinela stops");
}
