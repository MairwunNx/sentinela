//! A limit on how often one key, such as an address, may do something: a fixed window per key, and one window for
//! all keys together, so a spread of addresses can't do much more than one.

use std::collections::HashMap;
use std::sync::Mutex;

pub struct RateLimit {
    per_key: u32,
    total: u32,
    window_ms: i64,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    window_start: i64,
    total: u32,
    keys: HashMap<String, u32>,
}

impl RateLimit {
    pub fn new(per_key: u32, total: u32, window_ms: i64) -> Self {
        Self { per_key, total, window_ms, state: Mutex::new(State::default()) }
    }

    /// Counts one try at `now`. `Err` holds the milliseconds until the window ends.
    pub fn hit(&self, key: &str, now: i64) -> Result<(), i64> {
        let mut state = self.state.lock().expect("the limit's lock holds");
        if now - state.window_start >= self.window_ms {
            *state = State { window_start: now, ..State::default() };
        }
        let wait = state.window_start + self.window_ms - now;
        if state.total >= self.total {
            return Err(wait);
        }
        let count = state.keys.entry(key.to_owned()).or_default();
        if *count >= self.per_key {
            return Err(wait);
        }
        *count += 1;
        state.total += 1;
        Ok(())
    }
}
