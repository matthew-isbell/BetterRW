// The user's own picture, for the Image screen and behind the tiles. The page sends it in the settings as a data:
// URL: a still picture shrunk to the screen's size as a JPEG, or a GIF as it is, which plays. It's decoded on the
// screen's own thread when it changes; a GIF one frame at a time as each comes due, so a long one costs no more
// memory than a short one.
use std::io::Cursor;
use std::sync::Arc;
use std::time::{Duration, Instant};

use image::codecs::gif::GifDecoder;
use image::{AnimationDecoder, Frames, RgbaImage};
use tiny_skia::{IntSize, Pixmap};

/// The picture the settings name, decoded.
#[derive(Default)]
pub struct Picture {
    /// The data: URL it was decoded from.
    src: String,
    /// What shows now (a GIF's current frame). None if it couldn't be decoded.
    shown: Option<Pixmap>,
    /// A GIF with more than one frame, playing.
    gif: Option<Gif>,
}

impl Picture {
    /// The picture at `src` as it shows now, decoding it if it's a different one from last time, and moving a GIF
    /// on to its next frame when that's due. None if it isn't a picture.
    pub fn get(&mut self, src: &str) -> Option<&Pixmap> {
        if src != self.src {
            self.src = src.to_string();
            self.gif = None;
            self.shown = None;
            match data_url(src) {
                Some(bytes) if bytes.starts_with(b"GIF8") => self.gif = Gif::open(bytes.into()),
                Some(bytes) => self.shown = decode(&bytes),
                None => {}
            }
        }
        let now = Instant::now();
        if let Some(gif) = self.gif.as_mut().filter(|g| now >= g.due) {
            match gif.next() {
                Some((frame, delay)) => {
                    self.shown = Some(frame);
                    gif.due = now + delay;
                }
                None => self.gif = None, // one frame, or a broken one: it stays as it is
            }
        }
        self.shown.as_ref()
    }

    /// How long until a playing GIF's next frame is due. None for a still picture.
    pub fn next_frame_in(&self) -> Option<Duration> {
        self.gif.as_ref().map(|g| g.due.saturating_duration_since(Instant::now()))
    }
}

struct Gif {
    bytes: Arc<[u8]>,
    frames: Frames<'static>,
    /// Frames shown since it last started from the beginning.
    played: usize,
    due: Instant,
}

impl Gif {
    fn open(bytes: Arc<[u8]>) -> Option<Gif> {
        Some(Gif { frames: frames_of(&bytes)?, bytes, played: 0, due: Instant::now() })
    }

    /// The next frame and how long it shows, going back to the first after the last. None when there's no next
    /// frame to show (only one, or the GIF breaks off before its second).
    fn next(&mut self) -> Option<(Pixmap, Duration)> {
        let frame = match self.frames.next() {
            Some(Ok(f)) => f,
            _ if self.played > 1 => {
                self.frames = frames_of(&self.bytes)?;
                self.played = 0;
                self.frames.next()?.ok()?
            }
            _ => return None,
        };
        self.played += 1;
        let (n, d) = frame.delay().numer_denom_ms();
        let ms = if d == 0 { 0 } else { n / d };
        // Like browsers, which GIFs are made for: a frame asking for under 20 ms shows for 100.
        let delay = Duration::from_millis(if ms < 20 { 100 } else { ms.into() });
        Some((to_pixmap(frame.into_buffer())?, delay))
    }
}

fn frames_of(bytes: &Arc<[u8]>) -> Option<Frames<'static>> {
    Some(GifDecoder::new(Cursor::new(bytes.clone())).ok()?.into_frames())
}

/// Encoded bytes to a premultiplied pixmap.
fn decode(bytes: &[u8]) -> Option<Pixmap> {
    to_pixmap(image::load_from_memory(bytes).ok()?.to_rgba8())
}

fn to_pixmap(img: RgbaImage) -> Option<Pixmap> {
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
