// Any graphics card, AMD and Intel included, through Windows itself, the way Task Manager's Performance tab reads
// them: the card's name and temperature from the display driver (D3DKMTQueryAdapterInfo, Windows 10 1803 and
// newer), and how busy it is from the "GPU Engine" performance counters. All of it only reads.
//
// The temperature is whatever the driver reports: most discrete cards do, many integrated GPUs report none.
use std::collections::HashMap;

use windows_sys::Wdk::Graphics::Direct3D::{
    D3DKMTCloseAdapter, D3DKMTEnumAdapters2, D3DKMTQueryAdapterInfo, D3DKMT_ADAPTERINFO, D3DKMT_ADAPTERREGISTRYINFO,
    D3DKMT_ADAPTERTYPE, D3DKMT_ADAPTER_PERFDATA, D3DKMT_CLOSEADAPTER, D3DKMT_ENUMADAPTERS2, D3DKMT_QUERYADAPTERINFO,
    D3DKMT_QUERY_DEVICE_IDS, D3DKMT_SEGMENTSIZEINFO, KMTQAITYPE_ADAPTERPERFDATA, KMTQAITYPE_ADAPTERREGISTRYINFO,
    KMTQAITYPE_ADAPTERTYPE, KMTQAITYPE_GETSEGMENTSIZE, KMTQAITYPE_PHYSICALADAPTERDEVICEIDS, KMTQUERYADAPTERINFOTYPE,
};
use windows_sys::Win32::Foundation::LUID;
use windows_sys::Win32::System::Performance::{
    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW, PdhOpenQueryW,
    PDH_CSTATUS_NEW_DATA, PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PDH_MORE_DATA,
};

use super::Reading;
use crate::engine::util::{round, wide};

pub const NVIDIA: u32 = 0x10DE;

/// D3DKMT_ADAPTERTYPE's flags: a real GPU can render, and isn't Microsoft's software renderer or an indirect
/// display (a remote desktop or virtual screen adapter, which has no GPU of its own).
const RENDER_SUPPORTED: u32 = 1 << 0;
const SOFTWARE_DEVICE: u32 = 1 << 2;
const INDIRECT_DISPLAY: u32 = 1 << 6;

/// One graphics adapter Windows knows about.
pub struct Adapter {
    handle: u32,
    luid: LUID,
    pub name: String,
    pub vendor: u32,
    /// Its own video memory, in bytes: 0 or little for an integrated GPU.
    pub vram: u64,
}

impl Drop for Adapter {
    fn drop(&mut self) {
        unsafe { D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER { hAdapter: self.handle }) };
    }
}

/// Asks the display driver about an adapter. False if it couldn't say.
fn query<T>(handle: u32, kind: KMTQUERYADAPTERINFOTYPE, out: &mut T) -> bool {
    let mut q = D3DKMT_QUERYADAPTERINFO {
        hAdapter: handle,
        Type: kind,
        pPrivateDriverData: (out as *mut T).cast(),
        PrivateDriverDataSize: std::mem::size_of::<T>() as u32,
    };
    unsafe { D3DKMTQueryAdapterInfo(&mut q) >= 0 }
}

/// Every graphics card Windows has a driver for (not software renderers or virtual screens).
pub fn adapters() -> Vec<Adapter> {
    let mut list = D3DKMT_ENUMADAPTERS2 { NumAdapters: 0, pAdapters: std::ptr::null_mut() };
    if unsafe { D3DKMTEnumAdapters2(&mut list) } < 0 || list.NumAdapters == 0 {
        return Vec::new();
    }
    let mut infos: Vec<D3DKMT_ADAPTERINFO> = vec![unsafe { std::mem::zeroed() }; list.NumAdapters as usize];
    list.pAdapters = infos.as_mut_ptr();
    if unsafe { D3DKMTEnumAdapters2(&mut list) } < 0 {
        return Vec::new();
    }
    infos.truncate(list.NumAdapters as usize);

    let mut out = Vec::new();
    for info in infos {
        let mut a = Adapter { handle: info.hAdapter, luid: info.AdapterLuid, name: String::new(), vendor: 0, vram: 0 };
        let mut kind: D3DKMT_ADAPTERTYPE = unsafe { std::mem::zeroed() };
        let flags = if query(a.handle, KMTQAITYPE_ADAPTERTYPE, &mut kind) { unsafe { kind.Anonymous.Value } } else { 0 };
        if flags & RENDER_SUPPORTED == 0 || flags & (SOFTWARE_DEVICE | INDIRECT_DISPLAY) != 0 {
            continue; // dropping `a` closes its handle
        }
        let mut reg: D3DKMT_ADAPTERREGISTRYINFO = unsafe { std::mem::zeroed() };
        if query(a.handle, KMTQAITYPE_ADAPTERREGISTRYINFO, &mut reg) {
            let len = reg.AdapterString.iter().position(|c| *c == 0).unwrap_or(reg.AdapterString.len());
            a.name = String::from_utf16_lossy(&reg.AdapterString[..len]).trim().to_string();
        }
        let mut ids: D3DKMT_QUERY_DEVICE_IDS = unsafe { std::mem::zeroed() };
        if query(a.handle, KMTQAITYPE_PHYSICALADAPTERDEVICEIDS, &mut ids) {
            a.vendor = ids.DeviceIds.VendorID;
        }
        let mut seg: D3DKMT_SEGMENTSIZEINFO = unsafe { std::mem::zeroed() };
        if query(a.handle, KMTQAITYPE_GETSEGMENTSIZE, &mut seg) {
            a.vram = seg.DedicatedVideoMemorySize;
        }
        out.push(a);
    }
    out
}

/// The card's temperature and load, for one adapter.
pub struct Wddm {
    adapter: Adapter,
    load: Option<Load>,
}

impl Wddm {
    pub fn new(adapter: Adapter) -> Wddm {
        Wddm { adapter, load: Load::new() }
    }

    pub fn read(&self) -> Reading {
        let mut perf: D3DKMT_ADAPTER_PERFDATA = unsafe { std::mem::zeroed() };
        // In tenths of a degree; 0 when the driver doesn't report it.
        let temp = (query(self.adapter.handle, KMTQAITYPE_ADAPTERPERFDATA, &mut perf) && perf.Temperature > 0)
            .then(|| perf.Temperature as f64 / 10.0)
            .filter(|t| *t < 150.0);
        let load = self.load.as_ref().and_then(|l| l.read(self.adapter.luid));
        Reading { name: Some(self.adapter.name.clone()).filter(|n| !n.is_empty()), temp, load }
    }
}

/// How busy each GPU is, from the "GPU Engine" counters Task Manager uses: each counter is one process's use of
/// one engine (3D, copy, video...). An engine's use is the sum over processes, and the GPU's is its busiest engine.
struct Load {
    query: isize,
    counter: isize,
}

impl Load {
    fn new() -> Option<Load> {
        let (mut query, mut counter) = (0isize, 0isize);
        unsafe {
            if PdhOpenQueryW(std::ptr::null(), 0, &mut query) != 0 {
                return None;
            }
            let path = wide(r"\GPU Engine(*)\Utilization Percentage");
            if PdhAddEnglishCounterW(query, path.as_ptr(), 0, &mut counter) != 0 {
                PdhCloseQuery(query);
                return None;
            }
            PdhCollectQueryData(query); // utilization compares two samples: this is the first
        }
        Some(Load { query, counter })
    }

    /// The adapter's load, in percent, since the last call.
    fn read(&self, luid: LUID) -> Option<f64> {
        let tag = format!("luid_0x{:08x}_0x{:08x}_", luid.HighPart as u32, luid.LowPart);
        let mut engines: HashMap<String, f64> = HashMap::new();
        unsafe {
            if PdhCollectQueryData(self.query) != 0 {
                return None;
            }
            let (mut size, mut count) = (0u32, 0u32);
            if PdhGetFormattedCounterArrayW(self.counter, PDH_FMT_DOUBLE, &mut size, &mut count, std::ptr::null_mut()) != PDH_MORE_DATA {
                return None;
            }
            // The items, then the instance names they point to, in one buffer.
            let mut buf = vec![0u64; (size as usize).div_ceil(8)];
            let items = buf.as_mut_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>();
            if PdhGetFormattedCounterArrayW(self.counter, PDH_FMT_DOUBLE, &mut size, &mut count, items) != 0 {
                return None;
            }
            for item in std::slice::from_raw_parts(items, count as usize) {
                if item.FmtValue.CStatus > PDH_CSTATUS_NEW_DATA || item.szName.is_null() {
                    continue;
                }
                let len = (0..).take_while(|&i| *item.szName.add(i) != 0).count();
                let name = String::from_utf16_lossy(std::slice::from_raw_parts(item.szName, len));
                if let Some(engine) = engine_of(&name, &tag) {
                    *engines.entry(engine.to_string()).or_default() += item.FmtValue.Anonymous.doubleValue;
                }
            }
        }
        Some(round(engines.into_values().fold(0.0, f64::max).clamp(0.0, 100.0), 1))
    }
}

/// The engine part ("phys_0_eng_0_engtype_3D") of an instance name such as
/// "pid_1234_luid_0x00000000_0x0000D1B5_phys_0_eng_0_engtype_3D", if it belongs to the adapter `tag` (in lower
/// case) names.
pub fn engine_of<'a>(instance: &'a str, tag: &str) -> Option<&'a str> {
    let at = instance.to_ascii_lowercase().find(tag)?;
    Some(&instance[at + tag.len()..])
}

impl Drop for Load {
    fn drop(&mut self) {
        unsafe { PdhCloseQuery(self.query) };
    }
}

// Unit tests live in local-tests/ (not in git), compiled only when that folder exists.
#[cfg(all(test, local_tests))]
#[path = "../../../local-tests/wddm.rs"]
mod tests;
