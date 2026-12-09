// Small helpers the engine's parts share: time, files, threads and Windows.
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Rounds to `places` decimal places.
pub fn round(v: f64, places: i32) -> f64 {
    let p = 10f64.powi(places);
    (v * p).round() / p
}

/// A JSON string, or "" for anything else.
pub fn json_str(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}

/// C:\Program Files (or wherever Windows has it).
pub fn program_files() -> PathBuf {
    PathBuf::from(std::env::var_os("ProgramFiles").unwrap_or_else(|| r"C:\Program Files".into()))
}

/// Reads a JSON file, or None if it's missing or unreadable.
pub fn load_json<T: DeserializeOwned>(path: &Path) -> Option<T> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

/// Writes a JSON file next to the old one and swaps it in, so a crash mid-write can't leave half a file.
pub fn save_json<T: Serialize>(path: &Path, v: &T) -> std::io::Result<()> {
    let text = serde_json::to_vec_pretty(v).map_err(std::io::Error::other)?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, path)
}

/// Starts a named background thread.
pub fn spawn(name: &str, f: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new().name(name.into()).spawn(f).unwrap_or_else(|e| panic!("{name} thread: {e}"));
}

/// Runs `f` once per `period`, forever, on the calling thread.
pub fn every(period: Duration, mut f: impl FnMut()) -> ! {
    loop {
        let started = Instant::now();
        f();
        std::thread::sleep(period.saturating_sub(started.elapsed()));
    }
}

/// Whether BetterRW is running with administrator rights.
pub fn is_admin() -> bool {
    unsafe { windows_sys::Win32::UI::Shell::IsUserAnAdmin() != 0 }
}

/// A string as Windows wants it: UTF-16, ending in a zero.
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
