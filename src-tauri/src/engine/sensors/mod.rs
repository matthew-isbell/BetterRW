// The CPU's temperature, read by the engine once a second on its own thread: an AMD Ryzen (amd.rs) or an Intel
// Core (intel.rs), through the PawnIO driver (pawnio.rs). The GPU's readings come from gpu/. All of it is read-only.
mod amd;
mod cpuid;
mod intel;
mod pawnio;

use std::sync::Arc;
use std::time::Duration;

use super::util::{every, is_admin, spawn};
use super::Engine;
use cpuid::Vendor;

#[derive(Default)]
pub struct SensorState {
    /// "starting", "ok", "error" (it could have been read but wasn't), or "unsupported" (betterRW can't read
    /// this CPU's temperature at all).
    pub status: &'static str,
    pub admin: bool,
    /// What couldn't be read, if anything.
    pub error: Option<String>,
    pub cpu_name: String,
    pub cpu_temp: Option<f64>,
}

impl SensorState {
    pub fn new() -> Self {
        SensorState { status: "starting", admin: is_admin(), cpu_name: cpuid::name(), ..Default::default() }
    }
}

/// The CPU's temperature sensor.
enum Cpu {
    Amd(amd::Amd),
    Intel(intel::Intel),
}

impl Cpu {
    fn temp(&self) -> Option<f64> {
        match self {
            Cpu::Amd(c) => c.temp(),
            Cpu::Intel(c) => c.temp(),
        }
    }
}

/// The CPU's sensor, or why there isn't one: ("unsupported", why) or ("error", why).
fn open() -> Result<Cpu, (&'static str, String)> {
    let vendor = cpuid::vendor();
    let supported = match vendor {
        Vendor::Amd => amd::supported(),
        Vendor::Intel => intel::supported(),
        Vendor::Other => false,
    };
    if !supported {
        return Err(("unsupported", "betterRW can read the temperature of AMD Ryzen and Intel Core (2nd generation or newer) CPUs, but not this one.".into()));
    }
    let error = |e| ("error", e);
    let io = pawnio::PawnIo::new().map(Arc::new).map_err(error)?;
    match vendor {
        Vendor::Amd => amd::Amd::open(&io).map(Cpu::Amd),
        _ => intel::Intel::open(&io).map(Cpu::Intel),
    }
    .map_err(error)
}

pub fn start(engine: Arc<Engine>) {
    spawn("sensors", move || run(engine));
}

fn run(engine: Arc<Engine>) {
    let cpu = open();
    {
        // Whether the CPU answered doesn't change after this.
        let mut st = engine.sensors.lock().unwrap();
        (st.status, st.error) = match &cpu {
            Ok(_) => ("ok", None),
            Err((status, why)) => (*status, Some(why.clone())),
        };
    }
    let Ok(cpu) = cpu else { return };

    every(Duration::from_secs(1), || {
        let temp = cpu.temp();
        engine.sensors.lock().unwrap().cpu_temp = temp;
    })
}
