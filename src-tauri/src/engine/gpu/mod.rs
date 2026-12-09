// The graphics card's name, temperature and load, read once a second by system.rs. BetterRW watches one card:
// the one with the most video memory of its own (a discrete card over an integrated GPU). An NVIDIA card is read
// through NVIDIA's own library (nvidia.rs); any other card, AMD and Intel included, through Windows (wddm.rs).
// If the card stops answering (a driver update restarts it) or none was found, it's looked for again, the way the
// heatsink screen's link reconnects.
mod nvidia;
mod wddm;

use serde_json::{json, Value};

pub struct Reading {
    pub name: Option<String>,
    pub temp: Option<f64>,
    pub load: Option<f64>,
}

/// How long the card can go without a reading before it's looked for again, in seconds (reads are once a second).
const RETRY_AFTER: u32 = 30;

/// The card BetterRW watches.
pub struct Gpu {
    source: Option<Source>,
    /// Seconds in a row with no reading.
    misses: u32,
}

impl Gpu {
    pub fn open() -> Gpu {
        Gpu { source: Source::open(), misses: 0 }
    }

    /// This second's readings, in the shape the page and the heatsink screen use, or None with no card.
    pub fn read(&mut self) -> Option<Value> {
        let r = self.source.as_ref().and_then(Source::read).filter(|r| r.temp.is_some() || r.load.is_some());
        self.misses = if r.is_some() { 0 } else { self.misses + 1 };
        if self.misses >= RETRY_AFTER {
            self.source = None; // closes the old handles first
            *self = Gpu::open();
        }
        let r = r?;
        Some(json!({ "name": r.name, "temp": r.temp, "load": r.load }))
    }
}

enum Source {
    Nvidia(Box<nvidia::Nvidia>),
    Wddm(wddm::Wddm),
}

impl Source {
    /// The card to watch, or None if Windows reports no graphics card BetterRW can read.
    /// BETTERRW_GPU=windows reads an NVIDIA card through Windows too (for testing that path).
    fn open() -> Option<Source> {
        let card = wddm::adapters().into_iter().max_by_key(|a| a.vram);
        let windows_only = std::env::var_os("BETTERRW_GPU").is_some_and(|v| v == "windows");
        if card.as_ref().is_none_or(|c| c.vendor == wddm::NVIDIA) && !windows_only {
            if let Some(n) = nvidia::Nvidia::open() {
                return Some(Source::Nvidia(Box::new(n)));
            }
        }
        card.map(|c| Source::Wddm(wddm::Wddm::new(c)))
    }

    fn read(&self) -> Option<Reading> {
        match self {
            Source::Nvidia(n) => n.read(),
            Source::Wddm(w) => Some(w.read()),
        }
    }
}
