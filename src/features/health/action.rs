/// Tells whether the service runs and which version it is.
pub struct CheckHealth {
    version: &'static str,
}

/// What the service reports about itself.
pub struct Health {
    pub status: &'static str,
    pub version: &'static str,
}

impl CheckHealth {
    pub fn new(version: &'static str) -> Self {
        Self { version }
    }

    pub fn run(&self) -> Health {
        Health { status: "ok", version: self.version }
    }
}
