// The heatsink screen (USB serial device 1B80:B556): `Link` picks the direct serial link (serial.rs) or, as a
// fallback, Rosewill's own LcdComm.dll (dll.rs).
use std::path::Path;

use super::dll::Dll;
use super::serial::Direct;

/// How betterRW reaches the panel: straight over its COM port (the default), or through Rosewill's
/// LcdComm.dll when BETTERRW_LCD_DLL=1 is set (the fallback, in case the direct link misbehaves on some panel).
pub enum Link {
    Direct(Direct),
    Dll(Dll),
}

impl Link {
    pub fn open(dll_path: &Path) -> Result<Link, String> {
        if std::env::var_os("BETTERRW_LCD_DLL").is_some_and(|v| v == "1") {
            Dll::load(dll_path).map(Link::Dll)
        } else {
            Ok(Link::Direct(Default::default()))
        }
    }

    pub fn connect(&mut self) -> Option<(u32, u32)> {
        match self {
            Link::Direct(d) => d.connect(),
            Link::Dll(d) => d.connect(),
        }
    }

    /// Why the last connect found nothing, if the link knows.
    pub fn last_error(&self) -> Option<String> {
        match self {
            Link::Direct(d) => d.last_error.clone(),
            Link::Dll(_) => None,
        }
    }

    pub fn frame(&mut self, rgb565: &[u8]) -> bool {
        match self {
            Link::Direct(d) => d.frame(rgb565),
            Link::Dll(d) => d.frame(rgb565),
        }
    }

    pub fn param(&mut self, degree: u8, brightness: u8) {
        match self {
            Link::Direct(d) => d.param(degree, brightness),
            Link::Dll(d) => d.param(degree, brightness),
        }
    }
}

/// Whether Rosewill's own app (RW.exe) and the full RigView (rigview.exe) are running: either holds the screen
/// while it runs. Only looked at: betterRW never closes either.
pub fn others_running(sys: &mut sysinfo::System) -> (bool, bool) {
    sys.refresh_processes_specifics(sysinfo::ProcessesToUpdate::All, true, sysinfo::ProcessRefreshKind::nothing());
    let running = |name: &str| sys.processes().values().any(|p| p.name().eq_ignore_ascii_case(name));
    (running("RW.exe"), running("rigview.exe"))
}
