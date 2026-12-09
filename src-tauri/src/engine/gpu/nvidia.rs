// NVIDIA cards through NVML, the monitoring library that ships with NVIDIA's driver. Only reads.
use nvml_wrapper::enum_wrappers::device::TemperatureSensor;
use nvml_wrapper::Nvml;

use super::Reading;
use crate::engine::util::program_files;

pub struct Nvidia(Nvml);

impl Nvidia {
    pub fn open() -> Option<Nvidia> {
        // Older drivers keep NVML in NVSMI instead of System32.
        let nvml = Nvml::init().ok().or_else(|| {
            let alt = program_files().join(r"NVIDIA Corporation\NVSMI\nvml.dll");
            Nvml::builder().lib_path(alt.as_os_str()).init().ok()
        })?;
        nvml.device_by_index(0).ok()?;
        Some(Nvidia(nvml))
    }

    pub fn read(&self) -> Option<Reading> {
        let d = self.0.device_by_index(0).ok()?;
        Some(Reading {
            name: d.name().ok(),
            temp: d.temperature(TemperatureSensor::Gpu).ok().map(f64::from),
            load: d.utilization_rates().ok().map(|u| u.gpu as f64),
        })
    }
}
