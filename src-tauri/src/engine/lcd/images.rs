// The user's own picture for the Image screen. The page shrinks it to the screen's size and sends it as a JPEG
// data: URL in the settings; it's decoded once, when it changes, on the screen's own thread.
use tiny_skia::{IntSize, Pixmap};

/// The picture the settings name, decoded.
#[derive(Default)]
pub struct Picture {
    /// The data: URL it was decoded from.
    src: String,
    /// None if it couldn't be decoded.
    pixmap: Option<Pixmap>,
}

impl Picture {
    /// The picture at `src`, decoding it if it's a different one from last time. None if it isn't a picture.
    pub fn get(&mut self, src: &str) -> Option<&Pixmap> {
        if src != self.src {
            self.src = src.to_string();
            self.pixmap = data_url(src).and_then(|bytes| decode(&bytes));
        }
        self.pixmap.as_ref()
    }
}

/// Encoded bytes to a premultiplied pixmap.
fn decode(bytes: &[u8]) -> Option<Pixmap> {
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    let mut data = img.into_raw();
    for p in data.chunks_exact_mut(4) {
        let a = p[3] as u16;
        if a < 255 {
            for c in &mut p[..3] {
                *c = ((*c as u16 * a + 127) / 255) as u8;
            }
        }
    }
    Pixmap::from_vec(data, IntSize::from_wh(w, h)?)
}

/// The bytes in a data: URL (base64 or plain). Anything else isn't a picture the screen can show.
fn data_url(src: &str) -> Option<Vec<u8>> {
    let (meta, body) = src.strip_prefix("data:")?.split_once(',')?;
    if !meta.ends_with(";base64") {
        return Some(body.as_bytes().to_vec());
    }
    let mut out = Vec::with_capacity(body.len() / 4 * 3);
    let (mut acc, mut bits) = (0u32, 0);
    for c in body.bytes().filter(|c| !c.is_ascii_whitespace() && *c != b'=') {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => return None,
        };
        acc = (acc << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    Some(out)
}
