// Rosewill's LcdComm.dll, the fallback link (BETTERRW_LCD_DLL=1). Only for panels the direct link
// (serial.rs) doesn't work with.
//
// What we learned from RW.exe and LcdComm.dll (all stdcall):
//   SetUsbID(uint[] {VID<<16|PID}, n)       register which device to look for
//   UsbDeviceEvent()                        scan COM ports, open the device, do the HWCX-TECH handshake
//   GetDevices(byte[128])                   16 slots x 8 bytes: width BE16, height BE16, uuid[4]
//   PlayOneRGBFrame(index, byte[], size)    one full frame, RGB565, high byte first, rows top to bottom
//   SetDeviceParam(index, degree, brightness, save)   degree is 0..3
//
// A full frame takes about 40 ms to reach the panel. There is no partial update. Every call blocks, so the
// link is only used from the screen's own thread.
use std::ffi::c_void;
use std::path::Path;

use libloading::os::windows::{Library, LOAD_WITH_ALTERED_SEARCH_PATH};

use super::serial::USB_IDS;

type SetUsbId = unsafe extern "system" fn(*const u32, u32);
type UsbDeviceEvent = unsafe extern "system" fn();
type GetDevices = unsafe extern "system" fn(*mut u8);
type PlayOneRgbFrame = unsafe extern "system" fn(u8, *const u8, u32) -> u8;
type SetDeviceParam = unsafe extern "system" fn(u8, u8, u8, u8) -> u8;

pub struct Dll {
    _lib: Library,
    usb_event: UsbDeviceEvent,
    get_devices: GetDevices,
    play: PlayOneRgbFrame,
    param: SetDeviceParam,
}

impl Dll {
    pub fn load(path: &Path) -> Result<Dll, String> {
        if !path.exists() {
            return Err("BETTERRW_LCD_DLL=1 is set, but Rosewill's LcdComm.dll isn't installed. Install Rosewill's \
                 heatsink software, or remove BETTERRW_LCD_DLL to use betterRW's own connection."
                .into());
        }
        unsafe {
            // Altered search path: anything the DLL needs is looked for next to it.
            let lib = Library::load_with_flags(path, LOAD_WITH_ALTERED_SEARCH_PATH).map_err(|e| format!("Couldn't load {}: {e}", path.display()))?;
            let sym = |name: &[u8]| -> Result<*mut c_void, String> {
                lib.get::<unsafe extern "system" fn()>(name)
                    .map(|s| *s as *mut c_void)
                    .map_err(|e| format!("LcdComm.dll has no {}: {e}", String::from_utf8_lossy(name)))
            };
            let set_ids = std::mem::transmute::<*mut c_void, SetUsbId>(sym(b"SetUsbID")?);
            let dll = Dll {
                usb_event: std::mem::transmute::<*mut c_void, UsbDeviceEvent>(sym(b"UsbDeviceEvent")?),
                get_devices: std::mem::transmute::<*mut c_void, GetDevices>(sym(b"GetDevices")?),
                play: std::mem::transmute::<*mut c_void, PlayOneRgbFrame>(sym(b"PlayOneRGBFrame")?),
                param: std::mem::transmute::<*mut c_void, SetDeviceParam>(sym(b"SetDeviceParam")?),
                _lib: lib,
            };
            set_ids(USB_IDS.as_ptr(), USB_IDS.len() as u32);
            Ok(dll)
        }
    }

    /// Looks for the panel. Returns its size, or None if it isn't there (or another program has it).
    pub fn connect(&self) -> Option<(u32, u32)> {
        let mut buf = [0u8; 128];
        unsafe {
            (self.usb_event)();
            (self.get_devices)(buf.as_mut_ptr());
        }
        let w = u16::from_be_bytes([buf[0], buf[1]]) as u32;
        let h = u16::from_be_bytes([buf[2], buf[3]]) as u32;
        (w > 0 && h > 0).then_some((w, h))
    }

    pub fn frame(&self, rgb565: &[u8]) -> bool {
        unsafe { (self.play)(0, rgb565.as_ptr(), rgb565.len() as u32) != 0 }
    }

    pub fn param(&self, degree: u8, brightness: u8) {
        unsafe { (self.param)(0, degree & 3, brightness.min(100), 0) };
    }
}
