// The readings a heatsink tile can show, and the last minute of them for its graph tiles. system.rs records a
// point each second (through Lcd::record), whether or not a window is open.
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use serde_json::Value;

/// A reading a tile can show: where it sits in a snapshot, its label on the screen, its kind of unit, and
/// the value that fills its bar.
pub struct Metric {
    pub key: &'static str,
    pub path: [&'static str; 2],
    pub short: &'static str,
    pub unit: &'static str,
    pub max: f64,
}

/// The page uses the same keys (src/model/metrics.js).
pub const METRICS: [Metric; 6] = [
    Metric { key: "cpuTemp", path: ["cpu", "temp"], short: "CPU", unit: "temp", max: 95.0 },
    Metric { key: "gpuTemp", path: ["gpu", "temp"], short: "GPU", unit: "temp", max: 90.0 },
    Metric { key: "cpuLoad", path: ["cpu", "load"], short: "CPU LOAD", unit: "pct", max: 100.0 },
    Metric { key: "gpuLoad", path: ["gpu", "load"], short: "GPU LOAD", unit: "pct", max: 100.0 },
    Metric { key: "down", path: ["net", "down"], short: "DOWN", unit: "rate", max: 12.5e6 },
    Metric { key: "up", path: ["net", "up"], short: "UP", unit: "rate", max: 2.5e6 },
];

/// One second of readings, in the order of `METRICS`.
pub type Point = [Option<f64>; METRICS.len()];
/// How many seconds of readings the history keeps.
pub const HISTORY: usize = 60;

/// A metric and its place in `METRICS` (and so in a `Point`).
pub fn metric_info(key: &str) -> Option<(usize, &'static Metric)> {
    METRICS.iter().enumerate().find(|(_, m)| m.key == key)
}

fn read(snap: &Value, m: &Metric) -> Option<f64> {
    snap[m.path[0]][m.path[1]].as_f64().filter(|x| x.is_finite())
}

/// A reading from a snapshot, by its key.
pub fn metric(snap: &Value, key: &str) -> Option<f64> {
    metric_info(key).and_then(|(_, m)| read(snap, m))
}

#[derive(Default)]
pub struct History {
    history: Mutex<VecDeque<Point>>,
    seq: AtomicU64,
}

impl History {
    /// Keeps this second's readings, dropping any older than a minute.
    pub fn record(&self, snap: &Value) {
        let mut h = self.history.lock().unwrap();
        h.push_back(METRICS.each_ref().map(|m| read(snap, m)));
        while h.len() > HISTORY {
            h.pop_front();
        }
        self.seq.fetch_add(1, Ordering::Relaxed);
    }

    /// Goes up by one with each new set of readings.
    pub fn seq(&self) -> u64 {
        self.seq.load(Ordering::Relaxed)
    }

    /// The last minute of readings, oldest first.
    pub fn history(&self) -> Vec<Point> {
        self.history.lock().unwrap().iter().copied().collect()
    }
}
