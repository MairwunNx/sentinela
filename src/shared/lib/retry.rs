//! When a task that keeps ending may start again: soon after the first end, then twice as long after each next one,
//! up to five minutes. A run of a minute or more counts as healthy and starts the count again.

const FIRST_MS: i64 = 5_000;
const LONGEST_MS: i64 = 300_000;
const HEALTHY_MS: i64 = 60_000;

#[derive(Debug, Clone, Default)]
pub struct Retry {
    /// Short runs in a row.
    pub failures: u32,
}

impl Retry {
    /// The run that started at `started` ended at `now`: when the next may start.
    pub fn next_start(&mut self, started: i64, now: i64) -> i64 {
        if now - started >= HEALTHY_MS {
            self.failures = 0;
        }
        let delay = (FIRST_MS << self.failures.min(6)).min(LONGEST_MS);
        self.failures = self.failures.saturating_add(1);
        now + delay
    }
}
