// The heatsink screen over its USB serial port directly, without Rosewill's LcdComm.dll.
//
// This sends exactly the byte sequences LcdComm.dll sends for the four things betterRW needs (find the panel,
// check it's still there, send a frame, set rotation and brightness). docs/lcd-protocol.md describes them and where
// each was found in the DLL. Every packet is built by one of the functions in `packet` below, and none of them can
// produce the firmware-update command (0x80) or the "save to the device" flag (byte 15 = 0x53).
//
// Everything blocks, so this is only used from the screen's own thread.
use std::ffi::CString;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use windows_sys::Win32::Devices::Communication::{
    ClearCommError, GetCommState, PurgeComm, SetCommState, SetCommTimeouts, SetupComm, COMMTIMEOUTS, DCB,
    NOPARITY, ONESTOPBIT, PURGE_RXABORT, PURGE_RXCLEAR, PURGE_TXABORT, PURGE_TXCLEAR,
};
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInfo, SetupDiGetClassDevsA, SetupDiGetDeviceInstanceIdA,
    SetupDiOpenDevRegKey, DICS_FLAG_GLOBAL, DIGCF_PRESENT, DIREG_DEV, GUID_DEVCLASS_PORTS, SP_DEVINFO_DATA,
};
use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ACCESS_DENIED, GENERIC_READ, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Storage::FileSystem::{CreateFileA, ReadFile, WriteFile, OPEN_EXISTING};
use windows_sys::Win32::System::Registry::{RegCloseKey, RegQueryValueExA, KEY_QUERY_VALUE, REG_SZ};

/// The panels' USB IDs (VID << 16 | PID), as LcdComm.dll registers them.
pub const USB_IDS: [u32; 3] = [0x1B80_B556, 0x1B80_B550, 0x1B80_B54E];

/// LcdComm.dll's timeouts, in ms.
const HANDSHAKE_MS: u32 = 100;
const COMMAND_MS: u32 = 2000;
const WINDOW_READ_MS: u32 = 200;
const CHUNK_MS: u32 = 5000;
/// How long a frame waits for the panel to have room before it's dropped.
const WINDOW_WAIT: Duration = Duration::from_secs(1);
/// Frames go out in multiples of this.
const BLOCK: usize = 512;

/// The 16-byte commands, exactly as LcdComm.dll builds them.
mod packet {
    pub type Packet = [u8; 16];

    const fn hello(op: u8, last: u8) -> Packet {
        let mut p = *b" HWCX-TECH-VRFY0";
        p[0] = op;
        p[15] = last;
        p
    }

    /// The first two handshake packets.
    pub const VRFY0: Packet = hello(0x01, b'0');
    pub const VRFY1: Packet = hello(0x01, b'1');
    /// "Still there?" for a port that's already open. No reply.
    pub const VRFY3: Packet = hello(0x00, b'3');
    /// Asks for the 32-byte device info.
    pub const INFO: Packet = [0x10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

    /// The handshake's challenge, from 15 random bytes.
    pub fn challenge(r: [u8; 15]) -> Packet {
        let mut p = [0u8; 16];
        p[0] = 0x01;
        p[1..].copy_from_slice(&r);
        p[4] = p[2].wrapping_add(p[3]) ^ p[1];
        p[8] = p[5].wrapping_add(p[6]) ^ p[7];
        p[9] = !p[10];
        p[11] = p[1..=10].iter().fold(0u8, |a, b| a.wrapping_add(*b)).wrapping_neg();
        p
    }

    /// "How much room do you have?" before each chunk of a frame; `first` on the requests before its first chunk.
    pub fn window(first: bool) -> Packet {
        let mut p = [0u8; 16];
        p[0] = 0x05;
        p[1] = first as u8;
        p
    }

    /// Rotation (0..3) and brightness (0..100). Byte 15 stays 0: 0x53 there would save to the device.
    pub fn param(degree: u8, brightness: u8) -> Packet {
        let mut p = [0u8; 16];
        p[0] = 0x08;
        p[1] = degree & 3;
        p[2] = brightness.min(100);
        p
    }
}

/// Reads the panel's size from its 17-byte handshake reply, as LcdComm.dll does: "HWCXTECH-", then
/// `<width>x<height>`, ended by a space, the end of the reply, or an `n` in the field's eighth place.
fn parse_size(reply: &[u8; 17]) -> Option<(u32, u32)> {
    if &reply[..9] != b"HWCXTECH-" {
        return None;
    }
    let mut field = [b' '; 9];
    field[..8].copy_from_slice(&reply[9..]);
    let mut nums = [0u16; 2];
    let mut pos = 0;
    for (n, out) in nums.iter_mut().enumerate() {
        let mut v = 0u16;
        while pos <= 8 {
            let c = field[pos];
            if c == b'x' || c == b' ' {
                *out = v;
                pos += 1;
                break;
            }
            v = v.wrapping_mul(10);
            if c.is_ascii_digit() {
                v = v.wrapping_add((c - b'0') as u16);
                pos += 1;
            } else if n == 1 && pos == 7 && c == b'n' {
                *out = v / 10;
                break;
            } else {
                return None; // "unknown device"
            }
        }
    }
    Some((nums[0] as u32, nums[1] as u32))
}

/// MSVC's rand(), seeded from the clock like LcdComm.dll's srand(time(NULL)). Only the challenge uses it.
struct Rand(u32);

impl Rand {
    fn new() -> Rand {
        let t = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        Rand(t.as_secs() as u32 ^ t.subsec_nanos())
    }
    /// rand() & 0xFF.
    fn byte(&mut self) -> u8 {
        self.0 = self.0.wrapping_mul(0x343FD).wrapping_add(0x269EC3);
        (self.0 >> 16) as u8
    }
}

/// The COM ports of every connected panel (USB 1B80:B556, B550, B54E), from Windows' "Ports" device class.
fn panel_ports() -> Vec<String> {
    let mut ports = Vec::new();
    unsafe {
        let set = SetupDiGetClassDevsA(&GUID_DEVCLASS_PORTS, std::ptr::null(), std::ptr::null_mut(), DIGCF_PRESENT);
        if set == INVALID_HANDLE_VALUE as isize {
            return ports;
        }
        for i in 0..100 {
            let mut dev: SP_DEVINFO_DATA = std::mem::zeroed();
            dev.cbSize = std::mem::size_of::<SP_DEVINFO_DATA>() as u32;
            if SetupDiEnumDeviceInfo(set, i, &mut dev) == 0 {
                break;
            }
            let mut id = [0u8; 256];
            if SetupDiGetDeviceInstanceIdA(set, &dev, id.as_mut_ptr(), id.len() as u32, std::ptr::null_mut()) == 0 {
                continue;
            }
            let id = std::ffi::CStr::from_bytes_until_nul(&id).map(|c| c.to_bytes()).unwrap_or_default();
            if !usb_id(id).is_some_and(|u| USB_IDS.contains(&u)) {
                continue;
            }
            let key = SetupDiOpenDevRegKey(set, &dev, DICS_FLAG_GLOBAL, 0, DIREG_DEV, KEY_QUERY_VALUE);
            if std::ptr::eq(key, INVALID_HANDLE_VALUE) {
                continue;
            }
            let mut name = [0u8; 100];
            let (mut kind, mut len) = (0u32, name.len() as u32);
            let ok = RegQueryValueExA(key, c"PortName".as_ptr().cast(), std::ptr::null(), &mut kind, name.as_mut_ptr(), &mut len) == 0;
            RegCloseKey(key);
            let name = std::ffi::CStr::from_bytes_until_nul(&name).map(|c| c.to_bytes()).unwrap_or_default();
            if ok && kind == REG_SZ && (4..=6).contains(&name.len()) && name.starts_with(b"COM") {
                ports.push(String::from_utf8_lossy(name).into_owned());
            }
        }
        SetupDiDestroyDeviceInfoList(set);
    }
    ports
}

/// `VID << 16 | PID` from a device instance ID such as `USB\VID_1B80&PID_B556\...`.
fn usb_id(id: &[u8]) -> Option<u32> {
    let hex4 = |tag: &[u8]| -> Option<u32> {
        let at = id.windows(4).position(|w| w == tag)? + 4;
        let s = std::str::from_utf8(id.get(at..at + 4)?).ok()?;
        u32::from_str_radix(s, 16).ok().filter(|v| *v < 0xFFFF)
    };
    Some(hex4(b"VID_")? << 16 | hex4(b"PID_")?)
}

/// How a frame went.
enum Sent {
    Ok,
    /// The panel never had room within a second: the frame is dropped but the port stays open.
    Dropped,
    /// A write or read failed: the DLL closes the port and runs the handshake again.
    Broken,
}

/// One open COM port, set up as LcdComm.dll sets it up.
struct Port {
    name: String,
    h: HANDLE,
    /// The panel's size from the handshake.
    size: (u32, u32),
    timeouts: Option<(u32, u32)>,
}

impl Port {
    fn open(name: &str) -> Result<Port, String> {
        let path = CString::new(format!("\\\\.\\{name}")).map_err(|_| "bad port name".to_string())?;
        let h = unsafe {
            // Share mode 0: nobody else can have the port while we do, and we can't take it from anyone.
            CreateFileA(path.as_ptr().cast(), GENERIC_READ | GENERIC_WRITE, 0, std::ptr::null(), OPEN_EXISTING, 0, std::ptr::null_mut())
        };
        if h == INVALID_HANDLE_VALUE {
            return Err(match unsafe { GetLastError() } {
                ERROR_ACCESS_DENIED => format!("{name} is in use by another program."),
                e => format!("couldn't open {name} (Windows error {e})."),
            });
        }
        let port = Port { name: name.to_string(), h, size: (0, 0), timeouts: None };
        unsafe {
            let mut dcb: DCB = std::mem::zeroed();
            dcb.DCBlength = std::mem::size_of::<DCB>() as u32;
            if GetCommState(h, &mut dcb) == 0 {
                return Err(format!("couldn't read {name}'s settings."));
            }
            dcb.BaudRate = 1_000_000;
            dcb.ByteSize = 8;
            dcb.Parity = NOPARITY;
            dcb.StopBits = ONESTOPBIT;
            // fBinary on; parity check, CTS/DSR flow, DTR, DSR sensitivity, XON/XOFF, error and null
            // characters, RTS and abort-on-error all off. fTXContinueOnXoff and the rest stay as they were.
            dcb._bitfield = ((dcb._bitfield & !2) | 1) & 0xFFFF_8083;
            if SetCommState(h, &dcb) == 0 {
                return Err(format!("couldn't set up {name}."));
            }
            let mut errors = 0;
            ClearCommError(h, &mut errors, std::ptr::null_mut());
            SetupComm(h, 1024, 1024);
            PurgeComm(h, PURGE_TXABORT | PURGE_RXABORT | PURGE_TXCLEAR | PURGE_RXCLEAR);
            ClearCommError(h, &mut errors, std::ptr::null_mut());
        }
        Ok(port)
    }

    /// Sets the read and write timeouts, if they changed. The DLL uses overlapped I/O and waits on an event for
    /// the same times; plain COMMTIMEOUTS give the same result.
    fn timeouts(&mut self, read_ms: u32, write_ms: u32) -> bool {
        if self.timeouts == Some((read_ms, write_ms)) {
            return true;
        }
        let t = COMMTIMEOUTS {
            ReadIntervalTimeout: 0,
            ReadTotalTimeoutMultiplier: 0,
            ReadTotalTimeoutConstant: read_ms,
            WriteTotalTimeoutMultiplier: 0,
            WriteTotalTimeoutConstant: write_ms,
        };
        let ok = unsafe { SetCommTimeouts(self.h, &t) } != 0;
        self.timeouts = ok.then_some((read_ms, write_ms));
        ok
    }

    /// Writes all of `buf` within `timeout_ms`.
    fn write(&mut self, buf: &[u8], timeout_ms: u32) -> bool {
        let read_ms = self.timeouts.map_or(HANDSHAKE_MS, |t| t.0);
        if !self.timeouts(read_ms, timeout_ms) {
            return false;
        }
        let mut done = 0u32;
        unsafe {
            let mut errors = 0;
            if ClearCommError(self.h, &mut errors, std::ptr::null_mut()) == 0 {
                return false;
            }
            let ok = WriteFile(self.h, buf.as_ptr(), buf.len() as u32, &mut done, std::ptr::null_mut()) != 0;
            if ok && done as usize == buf.len() {
                return true;
            }
            // Drop whatever didn't go out rather than let half a chunk follow later.
            PurgeComm(self.h, PURGE_TXABORT | PURGE_TXCLEAR);
        }
        false
    }

    /// Reads up to `buf.len()` bytes, waiting at most `timeout_ms` (+10, as the DLL does). Returns how many came.
    fn read(&mut self, buf: &mut [u8], timeout_ms: u32) -> Option<usize> {
        let write_ms = self.timeouts.map_or(COMMAND_MS, |t| t.1);
        if !self.timeouts(timeout_ms + 10, write_ms) {
            return None;
        }
        let mut got = 0u32;
        unsafe {
            let mut errors = 0;
            if ClearCommError(self.h, &mut errors, std::ptr::null_mut()) == 0 {
                return None;
            }
            if ReadFile(self.h, buf.as_mut_ptr(), buf.len() as u32, &mut got, std::ptr::null_mut()) == 0 {
                PurgeComm(self.h, PURGE_RXABORT);
                return None;
            }
        }
        (got > 0).then_some(got as usize)
    }

    /// The HWCX-TECH handshake, then the device-info read. Sets `size`.
    fn handshake(&mut self) -> Result<(), String> {
        let name = self.name.clone();
        let fail = |step: &str| Err(format!("it {step} on {name}."));
        if !self.write(&packet::VRFY0, HANDSHAKE_MS) || !self.write(&packet::VRFY1, HANDSHAKE_MS) {
            return fail("didn't take the handshake");
        }
        let mut rand = Rand::new();
        let challenge = packet::challenge(std::array::from_fn(|_| rand.byte()));
        if !self.write(&challenge, HANDSHAKE_MS) {
            return fail("didn't take the handshake");
        }
        let mut reply = [0u8; 17];
        if self.read(&mut reply, HANDSHAKE_MS) != Some(17) {
            return fail("didn't answer the handshake");
        }
        let Some(size) = parse_size(&reply) else {
            return fail(&format!("gave an unexpected answer ({:02X?})", reply));
        };
        if !self.write(&packet::INFO, HANDSHAKE_MS) {
            return fail("didn't take the device-info request");
        }
        let mut info = [0u8; 32];
        if self.read(&mut info, HANDSHAKE_MS).is_none() {
            return fail("didn't send its device info");
        }
        self.size = size;
        Ok(())
    }

    /// One frame, in chunks the panel has room for.
    fn frame(&mut self, data: &[u8]) -> Sent {
        let mut offset = 0;
        let mut first = true;
        while offset < data.len() {
            let start = Instant::now();
            let room = loop {
                if !self.write(&packet::window(first), COMMAND_MS) {
                    return Sent::Broken;
                }
                let mut r = [0u8; 2];
                match self.read(&mut r, WINDOW_READ_MS) {
                    None => return Sent::Broken,
                    Some(2) if u16::from_le_bytes(r) as usize >= BLOCK => break u16::from_le_bytes(r) as usize,
                    _ if start.elapsed() > WINDOW_WAIT => return Sent::Dropped,
                    _ => {}
                }
            };
            let chunk = (room / BLOCK * BLOCK).min(data.len() - offset);
            if !self.write(&data[offset..offset + chunk], CHUNK_MS) {
                return Sent::Broken;
            }
            offset += chunk;
            first = false;
        }
        Sent::Ok
    }
}

impl Drop for Port {
    fn drop(&mut self) {
        // Closing sends nothing to the panel.
        unsafe { CloseHandle(self.h) };
    }
}

/// The direct link: at most one panel, like betterRW's use of the DLL's slot 0.
#[derive(Default)]
pub struct Direct {
    port: Option<Port>,
    /// Why the last connect found nothing, for the page.
    pub last_error: Option<String>,
}

impl Direct {
    /// Looks for the panel. Returns its size, or None if it isn't there (or another program has it).
    pub fn connect(&mut self) -> Option<(u32, u32)> {
        let ports = panel_ports();
        // A port that stopped answering and has had its one retry, as the DLL gives it.
        let mut retried = None;
        if let Some(p) = &mut self.port {
            // Already open: the DLL sends VRFY3, and if that fails, closes the port and redoes the handshake on it.
            if !p.write(&packet::VRFY3, HANDSHAKE_MS) {
                let name = p.name.clone();
                self.port = None;
                self.last_error = None;
                if ports.contains(&name) {
                    self.open(&name);
                }
                retried = Some(name);
            }
        } else {
            self.last_error = None; // stays None with no port at all: the page then says to check the USB cable
        }
        if self.port.is_none() {
            for name in ports.iter().filter(|n| retried.as_ref() != Some(*n)) {
                if self.open(name) {
                    break;
                }
            }
        }
        let (w, h) = self.port.as_ref()?.size;
        (w > 0 && h > 0).then_some((w, h))
    }

    fn open(&mut self, name: &str) -> bool {
        match Port::open(name).and_then(|mut p| p.handshake().map(|_| p)) {
            Ok(p) => {
                self.port = Some(p);
                self.last_error = None;
                true
            }
            Err(e) => {
                self.last_error = Some(e);
                false
            }
        }
    }

    /// After a failed write or read the DLL closes the port and runs the handshake again on it.
    fn reset(&mut self) {
        if let Some(p) = self.port.take() {
            let name = p.name.clone();
            drop(p);
            self.open(&name);
        }
    }

    pub fn frame(&mut self, rgb565: &[u8]) -> bool {
        if rgb565.is_empty() || !rgb565.len().is_multiple_of(BLOCK) {
            return false; // the DLL refuses these too, before sending anything
        }
        let Some(p) = &mut self.port else { return false };
        match p.frame(rgb565) {
            Sent::Ok => true,
            Sent::Dropped => false,
            Sent::Broken => {
                self.reset();
                false
            }
        }
    }

    pub fn param(&mut self, degree: u8, brightness: u8) {
        let Some(p) = &mut self.port else { return };
        if !p.write(&packet::param(degree, brightness), COMMAND_MS) {
            self.reset();
        }
    }
}

// Unit tests live in local-tests/ (not in git), compiled only when that folder exists.
#[cfg(all(test, local_tests))]
#[path = "../../../local-tests/serial.rs"]
mod tests;
