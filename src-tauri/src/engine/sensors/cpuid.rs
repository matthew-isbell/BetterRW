// What the CPU says about itself through CPUID: who made it, its family, its name, and its thermal features.
// CPUID is an ordinary instruction; nothing here needs a driver or administrator rights.
use std::arch::x86_64::__cpuid;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Vendor {
    Amd,
    Intel,
    Other,
}

pub fn vendor() -> Vendor {
    let v = __cpuid(0);
    match (v.ebx, v.edx, v.ecx) {
        (0x6874_7541, 0x6974_6E65, 0x444D_4163) => Vendor::Amd,   // "AuthenticAMD"
        (0x756E_6547, 0x4965_6E69, 0x6C65_746E) => Vendor::Intel, // "GenuineIntel"
        _ => Vendor::Other,
    }
}

/// The CPU's family, with the extended family added in where CPUID says to.
pub fn family() -> u32 {
    let f = __cpuid(1).eax;
    let base = (f >> 8) & 0xF;
    if base == 0xF { base + ((f >> 20) & 0xFF) } else { base }
}

/// Intel's digital thermal sensor reports the whole package's temperature (CPUID 6, EAX bit 6). Intel CPUs
/// have had it since 2011 (2nd-generation Core).
pub fn has_package_sensor() -> bool {
    __cpuid(0).eax >= 6 && __cpuid(6).eax & (1 << 6) != 0
}

/// The CPU's name, shortened: "AMD Ryzen 7 5800X3D 8-Core Processor" becomes "AMD Ryzen 7 5800X3D", and
/// "12th Gen Intel(R) Core(TM) i7-12700K" becomes "Intel Core i7-12700K".
pub fn name() -> String {
    let mut bytes = Vec::new();
    for leaf in 0x8000_0002u32..=0x8000_0004 {
        let r = __cpuid(leaf);
        for reg in [r.eax, r.ebx, r.ecx, r.edx] {
            bytes.extend_from_slice(&reg.to_le_bytes());
        }
    }
    short_name(String::from_utf8_lossy(&bytes).trim_matches(char::from(0)))
}

pub fn short_name(full: &str) -> String {
    let mut s = full.replace("(R)", "").replace("(TM)", "").replace("(tm)", "");
    // Intel: "... @ 3.50GHz", "12th Gen ...", and the word "CPU" (dropped below)
    if let Some(p) = s.find(" @ ") {
        s.truncate(p);
    }
    if let Some(p) = s.find(" Gen Intel") {
        s.replace_range(..p + " Gen ".len(), "");
    }
    // AMD: "... 8-Core Processor"
    if let Some(p) = s.rfind(" Processor") {
        s.truncate(p);
        if let Some(q) = s.rfind(' ').filter(|q| s[q + 1..].ends_with("-Core")) {
            s.truncate(q);
        }
    }
    s.split_whitespace().filter(|w| *w != "CPU").collect::<Vec<_>>().join(" ")
}

// Unit tests live in local-tests/ (not in git), compiled only when that folder exists.
#[cfg(all(test, local_tests))]
#[path = "../../../local-tests/cpuid.rs"]
mod tests;
