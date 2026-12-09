// Live PC stats: CPU load, network and drives (sysinfo), and the graphics card (gpu/), read once a second on
// their own thread. The CPU's temperature comes from sensors/; snapshot() and
// snapshot_full() put it all together. Each second's readings go to the heatsink screen (its graph history, and a redraw).
use std::ffi::OsStr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use sysinfo::{Disks, Networks};

use super::gpu::Gpu;
use super::util::{every, now_ms, round, spawn};
use super::Engine;

#[derive(Default)]
pub struct SysState {
    pub load: Option<f64>,
    pub net: Option<Value>,
    pub disks: Vec<Value>,
    pub gpu: Option<Value>,
}

/* ---------- drives ---------- */

/// Each lettered drive's space, A: to Z:.
fn read_disks(disks: &mut Disks) -> Vec<Value> {
    disks.refresh(true);
    let mut list = Vec::new();
    for disk in disks.iter() {
        let mount = disk.mount_point().to_string_lossy().trim_end_matches('\\').to_string();
        let size = disk.total_space();
        if size == 0 || mount.len() != 2 || !mount.ends_with(':') {
            continue;
        }
        let used = size - disk.available_space();
        list.push(json!({ "mount": mount, "size": size, "used": used, "use": round(used as f64 / size as f64 * 100.0, 2) }));
    }
    list.sort_by(|a, b| a["mount"].as_str().cmp(&b["mount"].as_str()));
    list
}

/* ---------- the polling thread ---------- */

pub fn start(engine: Arc<Engine>) {
    spawn("system", move || {
        let mut gpu = Gpu::open();

        let Ok(mut sys) = sysinfo::System::new() else { return };
        let mut networks = Networks::new_with_refreshed_list().ok();
        let mut disks = Disks::new_with_refreshed_list().ok();
        let mut iface: Option<String> = None;
        let mut last_net = Instant::now();
        let mut first_load = true;
        let mut tick: u64 = 0;

        every(Duration::from_secs(1), || {
            // Every second: load, network, GPU.
            sys.refresh_cpu_usage();
            // The first reading has no baseline to compare against, so it's garbage. Skip it.
            let load = (!first_load).then(|| sys.global_cpu_usage() as f64);
            first_load = false;

            let mut net = None;
            if let Some(n) = networks.as_mut() {
                n.refresh(true);
                let elapsed = last_net.elapsed().as_secs_f64().max(0.001);
                last_net = Instant::now();
                // The main connection: the one that has moved the most data.
                if iface.as_ref().is_none_or(|i| !n.contains_key(OsStr::new(i))) {
                    iface = n.iter()
                        .filter(|(name, _)| !name.to_string_lossy().to_lowercase().contains("loopback"))
                        .max_by_key(|(_, d)| d.total_received() + d.total_transmitted())
                        .map(|(name, _)| name.to_string_lossy().to_string());
                }
                net = iface.as_ref().and_then(|name| {
                    let d = n.get(OsStr::new(name))?;
                    Some(json!({ "iface": name, "down": d.received() as f64 / elapsed, "up": d.transmitted() as f64 / elapsed }))
                });
            }
            let gpu = gpu.read();

            // Every 30 seconds: drives.
            let drive_list = tick.is_multiple_of(30).then(|| disks.as_mut().map(read_disks).unwrap_or_default());

            let mut st = engine.system.lock().unwrap();
            if load.is_some() {
                st.load = load;
            }
            st.net = net;
            st.gpu = gpu;
            if let Some(d) = drive_list {
                st.disks = d;
            }
            drop(st);
            tick += 1;

            engine.lcd.record(&snapshot(&engine));
        })
    });
}

/* ---------- snapshots ---------- */

/// What the heatsink screen draws from: the headline readings.
pub fn snapshot(engine: &Engine) -> Value {
    let st = engine.system.lock().unwrap();
    let sn = engine.sensors.lock().unwrap();
    json!({
        "ts": now_ms(),
        "cpu": { "name": sn.cpu_name, "load": st.load, "temp": sn.cpu_temp },
        "gpu": st.gpu,
        "net": st.net,
    })
}

/// /api/stats: everything betterRW reads, in the shape the page expects.
pub fn snapshot_full(engine: &Engine) -> Value {
    let mut snap = snapshot(engine);
    let st = engine.system.lock().unwrap();
    let sn = engine.sensors.lock().unwrap();
    snap["disks"] = json!(st.disks);
    snap["source"] = json!({ "sensors": sn.status, "admin": sn.admin, "error": sn.error, "cpuTemp": sn.cpu_temp.is_some() });
    drop((st, sn));
    snap["lcd"] = engine.lcd.link_json();
    snap["lcdView"] = engine.lcd.view_json();
    snap
}
