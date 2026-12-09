// AMD Ryzen (Zen 1 to 5, families 17h to 1Ah) through PawnIO's AMDFamily17 module, the way LibreHardwareMonitor's
// Amd17Cpu does it: the temperature from the SMN thermal register. Everything here is a read.
use std::sync::Arc;

use super::pawnio::{locked, Module, NamedLock, PawnIo, AMD_FAMILY_17, PCI_BUS};

const THM_CUR_TMP: u64 = 0x0005_9800;

pub struct Amd {
    m: Module,
    pci: Option<NamedLock>,
}

/// Whether this is a Ryzen this module knows how to read.
pub fn supported() -> bool {
    (0x17..=0x1A).contains(&super::cpuid::family())
}

impl Amd {
    pub fn open(io: &Arc<PawnIo>) -> Result<Amd, String> {
        Ok(Amd { m: io.module(AMD_FAMILY_17)?, pci: NamedLock::new(PCI_BUS) })
    }

    /// The CPU's temperature (Tctl), in °C. It reads 49 °C high when the range-select bits say so.
    pub fn temp(&self) -> Option<f64> {
        let raw = locked(&self.pci, 10, || self.m.call("ioctl_read_smn", &[THM_CUR_TMP])).flatten()? as u32;
        let offset = if raw & 0x8_0000 != 0 || raw & 0x3_0000 == 0x3_0000 { 49.0 } else { 0.0 };
        Some((raw >> 21) as f64 * 0.125 - offset).filter(|t| *t > 0.0 && *t < 125.0)
    }
}
