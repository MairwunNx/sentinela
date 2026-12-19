use std::sync::Mutex;

use super::model::{CameraLink, LinkState, RouterLink};

/// The link's state in memory, shared by the check that writes it and whoever reads it.
pub struct LinkBoard {
    state: Mutex<LinkState>,
}

impl LinkBoard {
    /// A board for these cameras, with the router when it is checked.
    pub fn new(cameras: Vec<String>, router: bool) -> Self {
        let cameras = cameras.into_iter().map(|name| CameraLink { name, ..CameraLink::default() }).collect();
        Self { state: Mutex::new(LinkState { cameras, router: router.then(RouterLink::default), ..LinkState::default() }) }
    }

    pub fn read(&self) -> LinkState {
        self.lock().clone()
    }

    pub fn write(&self, state: LinkState) {
        *self.lock() = state;
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, LinkState> {
        self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
