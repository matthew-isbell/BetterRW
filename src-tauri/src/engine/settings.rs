// BetterRW's settings, kept by the engine in settings.json in the data folder, so the heatsink screen follows
// them with no window open. The page reads them at start, sends every change back, and keeps a copy in its own
// storage.
//
// The page owns the shape of the settings (src/state/settings.jsx); the engine reads what it needs (units and the
// heatsink screen) and fills in the defaults below for anything missing.
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use serde_json::{json, Value};

pub struct Settings {
    file: PathBuf,
    value: Mutex<Option<Value>>,
    rev: AtomicU64,
}

/// The defaults for what the engine reads, the same as DEFAULT_SETTINGS in src/state/settings.jsx.
fn defaults() -> Value {
    json!({
        "units": "C",
        "lcd": {
            "drive": true, "rotation": 0, "brightness": 80, "mode": "tiles", "accent": "#4dd0e1",
            "layout": {
                "template": "quad", "header": true,
                "tiles": [
                    { "type": "tile", "metric": "cpuTemp", "color": null },
                    { "type": "tile", "metric": "gpuTemp", "color": null },
                    { "type": "tile", "metric": "cpuLoad", "color": null },
                    { "type": "tile", "metric": "gpuLoad", "color": null },
                    null, null
                ]
            },
            "clock24": false, "image": null, "tilesImage": false,
            "imageReadings": ["cpuTemp", "gpuTemp"], "clockReadings": ["cpuTemp", "gpuTemp"]
        }
    })
}

/// Fills in whatever `v` lacks from `d`, one level of objects at a time.
fn with_defaults(mut v: Value, d: &Value) -> Value {
    if let (Some(obj), Some(def)) = (v.as_object_mut(), d.as_object()) {
        for (k, dv) in def {
            match obj.get_mut(k) {
                None => {
                    obj.insert(k.clone(), dv.clone());
                }
                Some(cur) if cur.is_object() && dv.is_object() => {
                    *cur = with_defaults(cur.take(), dv);
                }
                _ => {}
            }
        }
    }
    v
}

impl Settings {
    pub fn new(file: PathBuf) -> Self {
        let value = super::util::load_json::<Value>(&file).filter(Value::is_object);
        Settings { file, value: Mutex::new(value), rev: AtomicU64::new(1) }
    }

    /// What the page saved, or None before it has saved anything (it then sends what it had in its own storage).
    pub fn saved(&self) -> Option<Value> {
        self.value.lock().unwrap().clone()
    }

    pub fn rev(&self) -> u64 {
        self.rev.load(Ordering::Relaxed)
    }

    /// The settings with defaults filled in.
    pub fn current(&self) -> Value {
        with_defaults(self.saved().unwrap_or_else(|| json!({})), &defaults())
    }

    pub fn replace(&self, v: Value) -> std::io::Result<()> {
        let saved = super::util::save_json(&self.file, &v);
        *self.value.lock().unwrap() = Some(v);
        self.rev.fetch_add(1, Ordering::Relaxed);
        saved
    }
}
