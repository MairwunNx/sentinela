use std::sync::Arc;

use tokio::sync::watch;
use tokio::task::JoinSet;

use super::action::{RecordVideo, Target};

/// Records every stream while the home is guarded, and stops with the guard or the service. On the stop each
/// stream closes the segment it holds before this returns.
pub async fn run(
    record_video: Arc<RecordVideo>,
    targets: Vec<Target>,
    mut guarded: watch::Receiver<bool>,
    mut stop: watch::Receiver<bool>,
) {
    loop {
        while !*guarded.borrow_and_update() {
            tokio::select! {
                changed = guarded.changed() => if changed.is_err() { return },
                _ = stop.changed() => return,
            }
        }
        let (halt, halted) = watch::channel(false);
        let mut streams = JoinSet::new();
        for target in &targets {
            let (record_video, target, halted) = (record_video.clone(), target.clone(), halted.clone());
            streams.spawn(async move {
                let recorded = record_video.run(&target, halted).await;
                (target, recorded)
            });
        }
        tracing::info!(streams = targets.len(), "Recording starts");
        let stopping = loop {
            tokio::select! {
                changed = guarded.changed() => if changed.is_err() || !*guarded.borrow() { break false },
                _ = stop.changed() => break true,
            }
        };
        let _ = halt.send(true);
        while let Some(done) = streams.join_next().await {
            if let Ok((target, recorded)) = done {
                tracing::info!(
                    camera = target.camera,
                    stream = target.stream.as_str(),
                    segments = recorded.segments,
                    bytes = recorded.bytes,
                    "Recording stopped"
                );
            }
        }
        if stopping {
            return;
        }
    }
}
