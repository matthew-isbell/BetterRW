// Intel Core (2nd generation and newer) through PawnIO's IntelMSR module, the way LibreHardwareMonitor's IntelCpu
// does it: the package temperature is TjMax (the throttle point, MSR_TEMPERATURE_TARGET) minus how far below it
// the package is (IA32_PACKAGE_THERM_STATUS). The module only offers MSR reads, from an allow-list.
use std::sync::Arc;

use super::pawnio::{Module, PawnIo, INTEL_MSR};

const MSR_TEMPERATURE_TARGET: u64 = 0x1A2;
const IA32_PACKAGE_THERM_STATUS: u64 = 0x1B1;

pub struct Intel {
    m: Module,
    /// The temperature the package throttles at, in °C.
    tj_max: f64,
}

/// Whether this is an Intel CPU with a package temperature sensor.
pub fn supported() -> bool {
    super::cpuid::family() == 6 && super::cpuid::has_package_sensor()
}

/// TjMax from MSR_TEMPERATURE_TARGET (bits 23:16), or 100 °C, Intel's usual value, if the CPU leaves it blank.
pub fn tj_max(target: Option<u64>) -> f64 {
    match target.map(|t| (t >> 16) & 0xFF) {
        Some(t) if t > 0 => t as f64,
        _ => 100.0,
    }
}

/// The package temperature from IA32_PACKAGE_THERM_STATUS: bits 22:16 are how many °C below TjMax it is.
pub fn package_temp(status: u64, tj_max: f64) -> Option<f64> {
    Some(tj_max - ((status >> 16) & 0x7F) as f64).filter(|t| *t > 0.0 && *t < 125.0)
}

impl Intel {
    pub fn open(io: &Arc<PawnIo>) -> Result<Intel, String> {
        let m = io.module(INTEL_MSR)?;
        let tj_max = tj_max(m.call("ioctl_read_msr", &[MSR_TEMPERATURE_TARGET]));
        Ok(Intel { m, tj_max })
    }

    pub fn temp(&self) -> Option<f64> {
        package_temp(self.m.call("ioctl_read_msr", &[IA32_PACKAGE_THERM_STATUS])?, self.tj_max)
    }
}

// Unit tests live in local-tests/ (not in git), compiled only when that folder exists.
#[cfg(all(test, local_tests))]
#[path = "../../../local-tests/intel.rs"]
mod tests;
