//! Counters for Prometheus, in its text format. Kept in memory: Prometheus handles a restart's reset.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::sync::Mutex;

/// The service's metrics. Labels are plain text, so this knows no domain term.
pub struct Metrics {
    modes: Vec<&'static str>,
    kinds: Vec<&'static str>,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    mode: String,
    transitions: BTreeMap<(String, String), u64>,
    events: BTreeMap<String, u64>,
    gauges: BTreeMap<&'static str, Gauge>,
}

/// A gauge any part of the service sets: its help line and a value for each set of labels.
struct Gauge {
    help: &'static str,
    series: BTreeMap<String, f64>,
}

impl Metrics {
    /// `modes` and `kinds` are every value their labels take, so each series exists from the start.
    pub fn new(modes: Vec<&'static str>, kinds: Vec<&'static str>) -> Self {
        Self { modes, kinds, state: Mutex::new(State::default()) }
    }

    pub fn set_mode(&self, mode: &str) {
        self.lock().mode = mode.to_owned();
    }

    pub fn add_transition(&self, from: &str, to: &str) {
        let mut state = self.lock();
        *state.transitions.entry((from.to_owned(), to.to_owned())).or_default() += 1;
        state.mode = to.to_owned();
    }

    pub fn add_event(&self, kind: &str) {
        *self.lock().events.entry(kind.to_owned()).or_default() += 1;
    }

    /// Sets one series of a gauge. `labels` are name and value pairs, such as `[("camera", "hallway")]`.
    pub fn set_gauge(&self, name: &'static str, help: &'static str, labels: &[(&str, &str)], value: f64) {
        let labels = labels.iter().map(|(label, value)| format!("{label}=\"{}\"", escape(value))).collect::<Vec<_>>().join(",");
        let mut state = self.lock();
        let gauge = state.gauges.entry(name).or_insert_with(|| Gauge { help, series: BTreeMap::new() });
        gauge.series.insert(labels, value);
    }

    pub fn render(&self) -> String {
        let state = self.lock();
        let mut out = String::new();
        out.push_str("# HELP sentinela_mode The guard's mode: 1 for the current one.\n# TYPE sentinela_mode gauge\n");
        for mode in &self.modes {
            let _ = writeln!(out, "sentinela_mode{{mode=\"{mode}\"}} {}", u8::from(state.mode == *mode));
        }
        out.push_str(
            "# HELP sentinela_mode_transitions_total Changes of the guard's mode.\n# TYPE sentinela_mode_transitions_total counter\n",
        );
        for ((from, to), count) in &state.transitions {
            let _ = writeln!(out, "sentinela_mode_transitions_total{{from=\"{from}\",to=\"{to}\"}} {count}");
        }
        out.push_str("# HELP sentinela_events_total Events from every source, by kind.\n# TYPE sentinela_events_total counter\n");
        for kind in &self.kinds {
            let _ = writeln!(out, "sentinela_events_total{{kind=\"{kind}\"}} {}", state.events.get(*kind).copied().unwrap_or(0));
        }
        for (name, gauge) in &state.gauges {
            let _ = writeln!(out, "# HELP {name} {}\n# TYPE {name} gauge", gauge.help);
            for (labels, value) in &gauge.series {
                let _ = if labels.is_empty() { writeln!(out, "{name} {value}") } else { writeln!(out, "{name}{{{labels}}} {value}") };
            }
        }
        out.push_str("# HELP sentinela_build_info The running version.\n# TYPE sentinela_build_info gauge\n");
        let _ = writeln!(out, "sentinela_build_info{{version=\"{}\"}} 1", env!("CARGO_PKG_VERSION"));
        out
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// A label's value in Prometheus' text format.
fn escape(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}
