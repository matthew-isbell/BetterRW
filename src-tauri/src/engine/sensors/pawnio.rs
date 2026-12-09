// PawnIO: the signed driver LibreHardwareMonitor uses to reach the CPU's sensors now that Windows blocks
// WinRing0. Its user-mode library (installed with the driver) opens the driver, loads a small signed module into
// it, and runs that module's functions. betterRW carries the two modules it needs (taken from
// LibreHardwareMonitor 0.9.6): AMDFamily17 for a Ryzen's temperature, and IntelMSR for an Intel Core's.
//
// Each module only allows what it was written for: SMN and an allow-list of MSRs on the CPU. betterRW only
// reads through them.
use std::ffi::CString;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::sync::Arc;

use libloading::Library;
use windows_sys::Win32::Foundation::{HANDLE, WAIT_ABANDONED, WAIT_OBJECT_0};
use windows_sys::Win32::System::Threading::{CreateMutexW, ReleaseMutex, WaitForSingleObject};

pub const AMD_FAMILY_17: &[u8] = include_bytes!("../../../pawnio/AMDFamily17.bin");
pub const INTEL_MSR: &[u8] = include_bytes!("../../../pawnio/IntelMSR.bin");

type Open = unsafe extern "system" fn(*mut HANDLE) -> i32;
type Load = unsafe extern "system" fn(HANDLE, *const u8, usize) -> i32;
type Execute = unsafe extern "system" fn(HANDLE, *const i8, *const u64, usize, *mut u64, usize, *mut usize) -> i32;
type Close = unsafe extern "system" fn(HANDLE) -> i32;

unsafe impl Send for PawnIo {}
unsafe impl Sync for PawnIo {}
unsafe impl Send for Module {}

pub struct PawnIo {
    _lib: Library,
    open: Open,
    load: Load,
    execute: Execute,
    close: Close,
}

/// A module loaded into the driver. Each has its own handle.
pub struct Module {
    io: Arc<PawnIo>,
    handle: HANDLE,
}

impl PawnIo {
    pub fn new() -> Result<PawnIo, String> {
        let path = crate::engine::util::program_files().join("PawnIO").join("PawnIOLib.dll");
        unsafe {
            let lib = Library::new(&path).map_err(|_| "The PawnIO driver isn't installed (it comes with LibreHardwareMonitor or from pawnio.eu).".to_string())?;
            let open: Open = *lib.get::<Open>(b"pawnio_open").map_err(|e| e.to_string())?;
            let load: Load = *lib.get::<Load>(b"pawnio_load").map_err(|e| e.to_string())?;
            let execute: Execute = *lib.get::<Execute>(b"pawnio_execute").map_err(|e| e.to_string())?;
            let close: Close = *lib.get::<Close>(b"pawnio_close").map_err(|e| e.to_string())?;
            Ok(PawnIo { _lib: lib, open, load, execute, close })
        }
    }

    pub fn module(self: &Arc<Self>, blob: &[u8]) -> Result<Module, String> {
        let mut handle: HANDLE = std::ptr::null_mut();
        let hr = unsafe { (self.open)(&mut handle) };
        if hr < 0 {
            return Err(format!("Couldn't open the PawnIO driver (0x{hr:08X}). betterRW needs administrator rights for it."));
        }
        let m = Module { io: self.clone(), handle };
        let hr = unsafe { (self.load)(handle, blob.as_ptr(), blob.len()) };
        if hr < 0 {
            return Err(format!("The PawnIO driver refused a module (0x{hr:08X})."));
        }
        Ok(m)
    }
}

impl Module {
    /// Runs one of the module's functions and returns its single result, or None if it failed.
    pub fn call(&self, name: &str, input: &[u64]) -> Option<u64> {
        let name = CString::new(name).expect("function name");
        let (mut out, mut got) = (0u64, 0usize);
        let hr = unsafe { (self.io.execute)(self.handle, name.as_ptr(), input.as_ptr(), input.len(), &mut out, 1, &mut got) };
        (hr >= 0 && got >= 1).then_some(out)
    }
}

impl Drop for Module {
    fn drop(&mut self) {
        unsafe { (self.io.close)(self.handle) };
    }
}

/// The system-wide locks hardware tools share, so two of them never talk to the same chip at once
/// (LibreHardwareMonitor, HWiNFO, Rosewill's app and others use the same names).
pub struct NamedLock(OwnedHandle);

pub const PCI_BUS: &str = "Global\\Access_PCI";

impl NamedLock {
    pub fn new(name: &str) -> Option<NamedLock> {
        let h = unsafe { CreateMutexW(std::ptr::null(), 0, crate::engine::util::wide(name).as_ptr()) };
        (!h.is_null()).then(|| NamedLock(unsafe { OwnedHandle::from_raw_handle(h) }))
    }

    /// Runs `f` while holding the lock, or returns None if another tool held it for longer than `ms`.
    pub fn with<T>(&self, ms: u32, f: impl FnOnce() -> T) -> Option<T> {
        let h = self.0.as_raw_handle();
        let r = unsafe { WaitForSingleObject(h, ms) };
        if r != WAIT_OBJECT_0 && r != WAIT_ABANDONED {
            return None;
        }
        let out = f();
        unsafe { ReleaseMutex(h) };
        Some(out)
    }
}

/// Runs `f` under `lock` if there is one (it couldn't be created otherwise), or None if another tool held it.
pub fn locked<T>(lock: &Option<NamedLock>, ms: u32, f: impl FnOnce() -> T) -> Option<T> {
    match lock {
        Some(l) => l.with(ms, f),
        None => Some(f()),
    }
}
