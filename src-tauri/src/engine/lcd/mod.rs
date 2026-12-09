// The heatsink screen, run entirely by the engine: it draws the screen chosen in the settings, fades between
// screens, and sends frames to the panel. No window needs to be open. The page watches the same frames as a
// live preview (/api/lcd/stream).
mod dll;
mod draw;
mod images;
mod link;
mod metrics;
mod screens;
mod serial;

use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use axum::body::Bytes;
use serde::Serialize;
use serde_json::Value;
use tiny_skia::{Pixmap, PixmapPaint, Transform};
use tokio::sync::watch;

use super::util::{now_ms, spawn};
use super::Engine;
use draw::Canvas;
use images::Picture;

const FADE: Duration = Duration::from_millis(350);

/// What the screen shows right now: the settings' screen.
#[derive(Clone, Serialize)]
pub struct View {
    pub mode: String,
    pub accent: String,
    pub brightness: f64,
    #[serde(skip)]
    pub image: Option<String>,
}

impl View {
    fn from_settings(lcd: &Value) -> View {
        let str_or = |v: &Value, or: &str| v.as_str().unwrap_or(or).to_string();
        View {
            mode: str_or(&lcd["mode"], "tiles"),
            accent: str_or(&lcd["accent"], "#4dd0e1"),
            brightness: lcd["brightness"].as_f64().unwrap_or(80.0),
            image: lcd["image"].as_str().map(str::to_string),
        }
    }
}

#[derive(Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct LinkState {
    connected: bool,
    width: u32,
    height: u32,
    rosewill_running: bool,
    error: Option<String>,
    frames: u64,
}

pub struct Lcd {
    /// The last minute of readings, for the graph tiles.
    history: metrics::History,
    link: Mutex<LinkState>,
    view: Mutex<Option<View>>,
    woken: Mutex<bool>,
    bell: Condvar,
    preview: watch::Sender<Bytes>,
}

impl Lcd {
    pub fn new() -> Self {
        Lcd {
            history: metrics::History::default(),
            link: Mutex::new(LinkState { width: screens::W as u32, height: screens::H as u32, ..Default::default() }),
            view: Mutex::new(None),
            woken: Mutex::new(false),
            bell: Condvar::new(),
            preview: watch::channel(Bytes::new()).0,
        }
    }

    /// This second's readings: kept for the graph tiles, and drawn straight away.
    pub fn record(&self, snap: &Value) {
        self.history.record(snap);
        self.wake();
    }

    /// Draw again now (new readings, a settings change, a window starting to watch).
    pub fn wake(&self) {
        *self.woken.lock().unwrap() = true;
        self.bell.notify_one();
    }

    fn sleep(&self, d: Duration) {
        let g = self.woken.lock().unwrap();
        let (mut g, _) = self.bell.wait_timeout_while(g, d, |w| !*w).unwrap();
        *g = false;
    }

    pub fn link_json(&self) -> Value {
        serde_json::to_value(&*self.link.lock().unwrap()).unwrap_or(Value::Null)
    }

    /// The view for /api/stats: what's showing.
    pub fn view_json(&self) -> Value {
        serde_json::to_value(&*self.view.lock().unwrap()).unwrap_or(Value::Null)
    }

    pub fn subscribe(&self) -> watch::Receiver<Bytes> {
        let mut rx = self.preview.subscribe();
        rx.mark_changed(); // send the latest frame straight away
        self.wake();
        rx
    }
}

/// The panel's format: RGB565, high byte first, rows top to bottom.
fn to_rgb565(px: &Pixmap) -> Vec<u8> {
    let mut out = Vec::with_capacity(px.data().len() / 2);
    for p in px.data().chunks_exact(4) {
        let v = ((p[0] as u16 >> 3) << 11) | ((p[1] as u16 >> 2) << 5) | (p[2] as u16 >> 3);
        out.extend_from_slice(&v.to_be_bytes());
    }
    out
}

fn to_jpeg(px: &Pixmap) -> Option<Bytes> {
    let rgb: Vec<u8> = px.data().chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 88)
        .encode(&rgb, px.width(), px.height(), image::ExtendedColorType::Rgb8)
        .ok()?;
    Some(Bytes::from(out))
}

/// The frame at the panel's own resolution (everything is drawn at 320 x 240).
fn at_size(px: &Pixmap, w: u32, h: u32) -> Option<Pixmap> {
    if px.width() == w && px.height() == h {
        return Some(px.clone());
    }
    let mut out = Pixmap::new(w, h)?;
    let (sx, sy) = (w as f32 / px.width() as f32, h as f32 / px.height() as f32);
    let paint = PixmapPaint { quality: tiny_skia::FilterQuality::Bicubic, ..PixmapPaint::default() };
    out.draw_pixmap(0, 0, px.as_ref(), &paint, Transform::from_scale(sx, sy), None);
    Some(out)
}

/// The connection to the panel: direct over its COM port, or through Rosewill's DLL (see link::Link).
struct Panel {
    link: Option<link::Link>,
    /// For opening the link again after letting go of the panel.
    dll_path: std::path::PathBuf,
    /// The panel's size, while it's connected.
    size: Option<(u32, u32)>,
    next_poll: Instant,
    failures: u32,
    last_param: Option<(u8, u8)>,
    last_bytes: Vec<u8>,
    procs: Option<sysinfo::System>,
}

impl Panel {
    fn open(lcd: &Lcd, dll_path: &std::path::Path) -> Panel {
        // BETTERRW_NO_PANEL: draw for the preview only, leaving the panel to another program (for testing).
        let link = match link::Link::open(dll_path) {
            _ if std::env::var_os("BETTERRW_NO_PANEL").is_some() => None,
            Ok(d) => Some(d),
            Err(e) => {
                lcd.link.lock().unwrap().error = Some(e);
                None
            }
        };
        Panel {
            link,
            dll_path: dll_path.to_path_buf(),
            size: None,
            next_poll: Instant::now(),
            failures: 0,
            last_param: None,
            last_bytes: Vec::new(),
            procs: sysinfo::System::new().ok(),
        }
    }

    /// Every 5 s: lets go of the panel while Rosewill's app (RW.exe) runs, since it wants it, and otherwise looks
    /// for it until it answers. Only looks at Rosewill's app, never closes it.
    fn poll(&mut self, lcd: &Lcd) {
        if self.link.is_none() || Instant::now() < self.next_poll {
            return;
        }
        self.next_poll = Instant::now() + Duration::from_secs(5);
        let rosewill = self.procs.as_mut().is_some_and(link::rosewill_running);
        lcd.link.lock().unwrap().rosewill_running = rosewill;
        if rosewill {
            if self.size.is_some() {
                self.release(lcd);
            }
            return;
        }
        let Some(link) = &mut self.link else { return };
        if self.size.is_some() {
            return;
        }
        let found = link.connect();
        let mut l = lcd.link.lock().unwrap();
        l.error = link.last_error();
        if let Some((w, h)) = found {
            self.size = Some((w, h));
            self.failures = 0;
            self.last_param = None;
            self.last_bytes.clear();
            (l.connected, l.width, l.height, l.error) = (true, w, h, None);
        }
    }

    /// Lets go of the panel for another program. Dropping the link closes the port (or, through the DLL, unloads
    /// it, which closes its ports); neither sends the panel anything. A fresh link is ready for when it's free again.
    fn release(&mut self, lcd: &Lcd) {
        self.link = None;
        let reopened = link::Link::open(&self.dll_path);
        let mut l = lcd.link.lock().unwrap();
        (l.connected, l.error) = (false, reopened.as_ref().err().cloned());
        self.link = reopened.ok();
        self.size = None;
        self.last_param = None;
        self.last_bytes.clear();
    }

    /// Sends a frame (and the flip and backlight, which are device settings, not pixels) if it changed.
    /// Returns whether a frame went out.
    fn send(&mut self, lcd: &Lcd, frame: &Pixmap, flip: bool, brightness: u8) -> bool {
        let (Some(link), Some((w, h))) = (&mut self.link, self.size) else { return false };
        let degree = if flip { 0 } else { 2 };
        if self.last_param != Some((degree, brightness)) {
            link.param(degree, brightness);
            self.last_param = Some((degree, brightness));
        }
        let Some(frame) = at_size(frame, w, h) else { return false };
        let bytes = to_rgb565(&frame);
        if bytes == self.last_bytes {
            return false;
        }
        if link.frame(&bytes) {
            self.failures = 0;
            self.last_bytes = bytes;
            lcd.link.lock().unwrap().frames += 1;
        } else {
            self.failures += 1;
            if self.failures >= 3 {
                self.size = None;
                self.last_bytes.clear();
                lcd.link.lock().unwrap().connected = false;
                self.next_poll = Instant::now() + Duration::from_secs(2);
            }
        }
        true
    }
}

/// Cross-fades from the last frame of one screen to the next.
#[derive(Default)]
struct Fader {
    /// Which screen is showing (mode, picture, colour).
    scene: String,
    /// The frame faded from, and when the fade started (on its first frame).
    from: Option<(Pixmap, Option<Instant>)>,
}

impl Fader {
    /// Starts a fade from `shown` when the screen changes.
    fn scene(&mut self, key: String, shown: Option<&Pixmap>) {
        if key != self.scene {
            if let (false, Some(s)) = (self.scene.is_empty(), shown) {
                self.from = Some((s.clone(), None));
            }
            self.scene = key;
        }
    }

    /// The frame to show, and whether a fade is still going.
    fn mix(&mut self, px: &Pixmap) -> (Pixmap, bool) {
        if let Some((from, start)) = &mut self.from {
            let t = start.get_or_insert_with(Instant::now).elapsed().as_secs_f32() / FADE.as_secs_f32();
            if t < 1.0 {
                let mut mix = from.clone();
                let t = t.max(0.15); // ease-out from 15%, as the page's sender did
                let paint = PixmapPaint { opacity: t * (2.0 - t), ..PixmapPaint::default() };
                mix.draw_pixmap(0, 0, px.as_ref(), &paint, Transform::identity(), None);
                return (mix, true);
            }
            self.from = None;
        }
        (px.clone(), false)
    }
}

pub fn start(engine: Arc<Engine>, dll: PathBuf) {
    spawn("lcd", move || run(engine, dll));
}

fn run(engine: Arc<Engine>, dll: PathBuf) {
    let lcd = &engine.lcd;
    let mut panel = Panel::open(lcd, &dll);
    let mut fader = Fader::default();
    let mut picture = Picture::default();
    let mut last_preview: Vec<u8> = Vec::new();
    let mut shown: Option<Pixmap> = None;
    let mut canvas = Canvas::new(screens::W as u32, screens::H as u32);
    let black = Pixmap::new(screens::W as u32, screens::H as u32).expect("screen size");
    let mut settings = Value::Null;
    let mut settings_rev = 0;
    let mut snap = Value::Null;
    let mut snap_at = Instant::now() - Duration::from_secs(10);
    let mut snap_seq = 0u64;

    loop {
        panel.poll(lcd);

        if engine.settings.rev() != settings_rev {
            settings_rev = engine.settings.rev();
            settings = engine.settings.current();
        }
        let cfg = &settings["lcd"];
        let units = settings["units"].as_str().unwrap_or("C").to_string();
        let flip = cfg["rotation"].as_f64() == Some(180.0);
        let on_heatsink = cfg["drive"].as_bool() != Some(false);
        let sending = panel.size.is_some() && on_heatsink;
        let watching = lcd.preview.receiver_count() > 0;

        // "Show on heatsink" off: the screen goes black with its backlight off (sent once; repeats are skipped)
        // while the preview carries on, and the chosen screen comes back when it's turned on.
        if !on_heatsink && panel.size.is_some() {
            panel.send(lcd, &black, flip, 0);
        }

        // Fresh readings at most every 250 ms (the screen can redraw 20 times a second while it fades).
        let seq = lcd.history.seq();
        if snap_at.elapsed() > Duration::from_millis(250) || seq != snap_seq {
            snap = super::system::snapshot(&engine);
            snap_at = Instant::now();
            snap_seq = seq;
        }
        let view = View::from_settings(cfg);
        *lcd.view.lock().unwrap() = Some(view.clone());

        if !sending && !watching {
            fader.from = None;
            lcd.sleep(Duration::from_millis(1000));
            continue;
        }

        let now_ms = now_ms();
        let history = lcd.history.history();
        let image = view.image.as_deref().filter(|i| !i.is_empty());
        let scene_now = screens::Scene {
            snap: &snap,
            history: &history,
            lcd: cfg,
            units: &units,
            picture: image.map(|src| picture.get(src)),
            now: chrono::Local::now(),
        };
        screens::draw(&mut canvas, &view, &scene_now);

        // A different screen (mode, picture, colour) fades in rather than tearing across.
        let key = format!("{}|{}|{}", view.mode, view.accent, image.map_or(0, str::len));
        fader.scene(key, shown.as_ref());

        let (out, fading) = fader.mix(&canvas.px);
        let mut sent = false;
        if sending {
            // "Off" turns the backlight off.
            let brightness = if view.mode == "off" { 0 } else { view.brightness.clamp(0.0, 100.0).round() as u8 };
            sent = panel.send(lcd, &out, flip, brightness);
        }
        // The preview: the same picture, as JPEG, while a window is watching and it changed.
        let px = if watching { out.data().to_vec() } else { Vec::new() };
        if watching && px != last_preview {
            if let Some(jpg) = to_jpeg(&out) {
                lcd.preview.send_replace(jpg);
            }
        }
        last_preview = px;
        shown = Some(out);

        // Pace: as fast as the panel takes frames while fading; otherwise on the next second (for the clock), a
        // playing GIF's next frame while it's on screen, or when something changes.
        if fading {
            if !sent {
                lcd.sleep(Duration::from_millis(30));
            }
        } else {
            let on_screen = screens::shows_picture(&view.mode, cfg);
            let next_second = Duration::from_millis(1000 - now_ms % 1000 + 5);
            let next_frame = picture.next_frame_in().filter(|_| on_screen && image.is_some());
            lcd.sleep(next_frame.map_or(next_second, |d| d.min(next_second)));
        }
    }
}
