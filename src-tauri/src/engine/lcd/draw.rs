// A small 2D canvas for the heatsink screens, on tiny-skia, shaped like the browser canvas the screens were
// first written for: fill and stroke shapes, draw pictures cropped to a box, and Segoe UI text with the same
// weights, baselines and kerning.
use std::sync::OnceLock;

use ab_glyph::{Font, FontVec, Glyph, GlyphId, PxScale};
use tiny_skia::{Color, FillRule, FilterQuality, LineCap, LineJoin, Mask, Paint, Path, PathBuilder, Pixmap, PixmapPaint, Rect, Stroke, Transform};

/* ---------- colours ---------- */

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba(pub u8, pub u8, pub u8, pub f32);

impl Rgba {
    pub const WHITE: Rgba = Rgba(255, 255, 255, 1.0);
    pub fn alpha(self, a: f32) -> Rgba {
        Rgba(self.0, self.1, self.2, self.3 * a)
    }
    fn skia(self) -> Color {
        Color::from_rgba8(self.0, self.1, self.2, (self.3.clamp(0.0, 1.0) * 255.0).round() as u8)
    }
}

/// "#4dd0e1", "#fff", "rgb(1,2,3)" or "rgba(1,2,3,0.5)".
pub fn parse_color(s: &str) -> Option<Rgba> {
    let s = s.trim();
    if let Some(hex) = s.strip_prefix('#') {
        let v = |i: usize, n: usize| u8::from_str_radix(&hex[i..i + n], 16).ok();
        return match hex.len() {
            3 => Some(Rgba(v(0, 1)? * 17, v(1, 1)? * 17, v(2, 1)? * 17, 1.0)),
            6 => Some(Rgba(v(0, 2)?, v(2, 2)?, v(4, 2)?, 1.0)),
            8 => Some(Rgba(v(0, 2)?, v(2, 2)?, v(4, 2)?, v(6, 2)? as f32 / 255.0)),
            _ => None,
        };
    }
    let inner = s.strip_prefix("rgba(").or_else(|| s.strip_prefix("rgb("))?.strip_suffix(')')?;
    let parts: Vec<f32> = inner.split(',').filter_map(|p| p.trim().parse().ok()).collect();
    match parts.as_slice() {
        [r, g, b] => Some(Rgba(*r as u8, *g as u8, *b as u8, 1.0)),
        [r, g, b, a] => Some(Rgba(*r as u8, *g as u8, *b as u8, *a)),
        _ => None,
    }
}

/* ---------- fonts ---------- */

pub struct Fonts {
    light: FontVec,
    regular: FontVec,
    semibold: FontVec,
    bold: FontVec,
}

fn load_font(names: &[&str]) -> Option<FontVec> {
    let dir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
    names.iter().find_map(|n| std::fs::read(format!(r"{dir}\Fonts\{n}")).ok().and_then(|b| FontVec::try_from_vec(b).ok()))
}

pub fn fonts() -> &'static Fonts {
    static FONTS: OnceLock<Fonts> = OnceLock::new();
    FONTS.get_or_init(|| {
        const REGULAR: [&str; 2] = ["segoeui.ttf", "arial.ttf"];
        let pick = |names: &[&str]| load_font(names).or_else(|| load_font(&REGULAR)).expect("Segoe UI or Arial");
        Fonts {
            light: pick(&["segoeuil.ttf", "segoeuisl.ttf"]),
            regular: pick(&REGULAR),
            semibold: pick(&["seguisb.ttf", "segoeuib.ttf"]),
            bold: pick(&["segoeuib.ttf", "seguisb.ttf"]),
        }
    })
}

impl Fonts {
    /// CSS weights to Segoe UI's files: 500 has no file of its own, so like the browser it uses Regular.
    fn by_weight(&self, weight: u16) -> &FontVec {
        match weight {
            0..=349 => &self.light,
            350..=550 => &self.regular,
            551..=650 => &self.semibold,
            _ => &self.bold,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Baseline {
    Top,
    Middle,
    Alphabetic,
}

#[derive(Clone, Copy)]
pub struct TextStyle {
    pub size: f32,
    pub weight: u16,
    pub color: Rgba,
    pub align: Align,
    pub baseline: Baseline,
}

impl TextStyle {
    pub fn new(size: f32, weight: u16, color: Rgba) -> Self {
        TextStyle { size, weight, color, align: Align::Left, baseline: Baseline::Alphabetic }
    }
    pub fn align(mut self, a: Align) -> Self {
        self.align = a;
        self
    }
    pub fn baseline(mut self, b: Baseline) -> Self {
        self.baseline = b;
        self
    }
    /// Placed by `a` across, centred on y.
    pub fn middle(self, a: Align) -> Self {
        self.align(a).baseline(Baseline::Middle)
    }
}

/// Each glyph with its pen position, starting at `origin` (advances and kerning), and where the pen ends.
fn layout(f: &FontVec, text: &str, size: f32, origin: f32) -> (Vec<(GlyphId, f32)>, f32) {
    let glyphs: Vec<GlyphId> = text.chars().map(|c| f.glyph_id(c)).collect();
    let em = size / f.units_per_em().unwrap_or(2048.0);
    let mut pen = origin;
    let mut out = Vec::with_capacity(glyphs.len());
    for (i, &id) in glyphs.iter().enumerate() {
        out.push((id, pen));
        pen += f.h_advance_unscaled(id) * em;
        if let Some(&next) = glyphs.get(i + 1) {
            pen += f.kern_unscaled(id, next) * em;
        }
    }
    (out, pen)
}

/// Width of `text` in pixels at this size and weight.
pub fn measure(text: &str, size: f32, weight: u16) -> f32 {
    layout(fonts().by_weight(weight), text, size, 0.0).1
}

/// Largest size (up to max_h) at which `text` fits in max_w, like the screens' fitText.
pub fn fit_size(text: &str, max_w: f32, max_h: f32, weight: u16) -> f32 {
    let w = measure(text, max_h, weight);
    if w > max_w { (max_h * max_w / w).max(6.0) } else { max_h }
}

/* ---------- the canvas ---------- */

/// A canvas's clip, from `save`, to put back with `restore`.
pub type Clip = (Option<(f32, f32, f32, f32)>, Option<Mask>);

pub struct Canvas {
    pub px: Pixmap,
    /// Clips text, shapes and pictures to a rectangle (the tile being drawn).
    clip_rect: Option<(f32, f32, f32, f32)>,
    /// Clips shapes and pictures to the same rectangle.
    mask: Option<Mask>,
}

pub fn rounded_rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    if r <= 0.01 {
        return Some(PathBuilder::from_rect(Rect::from_xywh(x, y, w, h)?));
    }
    let k = 0.552_284_8 * r; // circle as four cubic curves
    let mut p = PathBuilder::new();
    p.move_to(x + r, y);
    p.line_to(x + w - r, y);
    p.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    p.line_to(x + w, y + h - r);
    p.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    p.line_to(x + r, y + h);
    p.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    p.line_to(x, y + r);
    p.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    p.close();
    p.finish()
}

/// An arc from angle a0 to a1 (radians, clockwise from 3 o'clock, as on a canvas).
pub fn arc(cx: f32, cy: f32, r: f32, a0: f32, a1: f32) -> Option<Path> {
    let mut p = PathBuilder::new();
    let steps = ((a1 - a0).abs() / (std::f32::consts::FRAC_PI_2)).ceil().max(1.0) as usize;
    let step = (a1 - a0) / steps as f32;
    p.move_to(cx + r * a0.cos(), cy + r * a0.sin());
    for i in 0..steps {
        let s = a0 + step * i as f32;
        let e = s + step;
        let k = 4.0 / 3.0 * (step / 4.0).tan();
        let (c1x, c1y) = (cx + r * (s.cos() - k * s.sin()), cy + r * (s.sin() + k * s.cos()));
        let (c2x, c2y) = (cx + r * (e.cos() + k * e.sin()), cy + r * (e.sin() - k * e.cos()));
        p.cubic_to(c1x, c1y, c2x, c2y, cx + r * e.cos(), cy + r * e.sin());
    }
    p.finish()
}

fn paint(color: Rgba) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(color.skia());
    p.anti_alias = true;
    p
}

impl Canvas {
    pub fn new(w: u32, h: u32) -> Self {
        let mut c = Canvas { px: Pixmap::new(w, h).expect("canvas size"), clip_rect: None, mask: None };
        c.clear();
        c
    }

    pub fn clear(&mut self) {
        self.px.fill(Color::BLACK);
        self.clip_rect = None;
        self.mask = None;
    }

    /// Limits drawing to a rectangle (and, for shapes and pictures, a mask) until `restore`.
    pub fn clip_rect(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.clip_rect = Some((x, y, x + w, y + h));
        self.mask = Rect::from_xywh(x, y, w, h).map(PathBuilder::from_rect).and_then(|p| self.mask_for(&p));
    }

    /// The clip as it is now, to put back with `restore` (canvas save/restore).
    pub fn save(&self) -> Clip {
        (self.clip_rect, self.mask.clone())
    }

    pub fn restore(&mut self, saved: Clip) {
        (self.clip_rect, self.mask) = saved;
    }

    fn mask_for(&self, path: &Path) -> Option<Mask> {
        let mut m = Mask::new(self.px.width(), self.px.height())?;
        m.fill_path(path, FillRule::Winding, true, Transform::identity());
        Some(m)
    }

    pub fn fill_rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: Rgba) {
        if let Some(r) = Rect::from_xywh(x, y, w, h) {
            self.px.fill_rect(r, &paint(color), Transform::identity(), self.mask.as_ref());
        }
    }

    pub fn fill_path(&mut self, path: Option<Path>, color: Rgba) {
        if let Some(p) = path {
            self.px.fill_path(&p, &paint(color), FillRule::Winding, Transform::identity(), self.mask.as_ref());
        }
    }

    pub fn fill_round_rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, color: Rgba) {
        self.fill_path(rounded_rect(x, y, w, h, r), color);
    }

    pub fn stroke_path(&mut self, path: Option<Path>, color: Rgba, width: f32, cap: LineCap) {
        if let Some(p) = path {
            let stroke = Stroke { width, line_cap: cap, line_join: LineJoin::Round, ..Stroke::default() };
            self.px.stroke_path(&p, &paint(color), &stroke, Transform::identity(), self.mask.as_ref());
        }
    }

    /// Draws a picture centred in the box, filling it and cropped to fit (CSS object-fit: cover).
    pub fn draw_cover(&mut self, img: &Pixmap, x: f32, y: f32, w: f32, h: f32) {
        let (iw, ih) = (img.width() as f32, img.height() as f32);
        let s = (w / iw).max(h / ih);
        let quality = if (s - 1.0).abs() < 0.001 { FilterQuality::Nearest } else { FilterQuality::Bicubic };
        let paint = PixmapPaint { quality, ..PixmapPaint::default() };
        let t = Transform::from_row(s, 0.0, 0.0, s, x + (w - iw * s) / 2.0, y + (h - ih * s) / 2.0);
        self.px.draw_pixmap(0, 0, img.as_ref(), &paint, t, self.mask.as_ref());
    }

    /// Text at (x, y), placed like canvas fillText with the style's alignment and baseline. Returns its width.
    pub fn text(&mut self, text: &str, x: f32, y: f32, st: TextStyle) -> f32 {
        if text.is_empty() || st.size <= 0.0 {
            return 0.0;
        }
        let f = fonts().by_weight(st.weight);
        let width = measure(text, st.size, st.weight);
        let x0 = match st.align {
            Align::Left => x,
            Align::Center => x - width / 2.0,
            Align::Right => x - width,
        };
        // The em box, split in the font's ascent : descent proportion, as browsers do for these baselines.
        let (asc, desc) = (f.ascent_unscaled(), -f.descent_unscaled());
        let em_asc = st.size * asc / (asc + desc);
        let em_desc = st.size * desc / (asc + desc);
        let base = match st.baseline {
            Baseline::Alphabetic => y,
            Baseline::Top => y + em_asc,
            Baseline::Middle => y + (em_asc - em_desc) / 2.0,
        };

        let (glyphs, _) = layout(f, text, st.size, x0);
        let (w, h) = (self.px.width() as i32, self.px.height() as i32);
        let clip = self.clip_rect.unwrap_or((0.0, 0.0, w as f32, h as f32));
        let (cr, cg, cb, ca) = (st.color.0 as f32, st.color.1 as f32, st.color.2 as f32, st.color.3.clamp(0.0, 1.0));
        let pixels = self.px.pixels_mut();
        let scale = PxScale::from(st.size * f.height_unscaled() / f.units_per_em().unwrap_or(2048.0));
        for (id, pen) in glyphs {
            let glyph = Glyph { id, scale, position: ab_glyph::point(pen, base) };
            if let Some(outline) = f.outline_glyph(glyph) {
                let b = outline.px_bounds();
                outline.draw(|gx, gy, cov| {
                    let px = b.min.x as i32 + gx as i32;
                    let py = b.min.y as i32 + gy as i32;
                    if px < 0 || py < 0 || px >= w || py >= h {
                        return;
                    }
                    let (fx, fy) = (px as f32 + 0.5, py as f32 + 0.5);
                    if fx < clip.0 || fy < clip.1 || fx > clip.2 || fy > clip.3 {
                        return;
                    }
                    let a = (cov * ca).clamp(0.0, 1.0);
                    if a <= 0.0 {
                        return;
                    }
                    let d = &mut pixels[(py * w + px) as usize];
                    let inv = 1.0 - a;
                    let blend = |s: f32, dst: u8| (s * a + dst as f32 * inv).round().clamp(0.0, 255.0) as u8;
                    let na = (a * 255.0 + d.alpha() as f32 * inv).round().clamp(0.0, 255.0) as u8;
                    let (r, g, bl) = (blend(cr, d.red()), blend(cg, d.green()), blend(cb, d.blue()));
                    if let Some(c) = tiny_skia::PremultipliedColorU8::from_rgba(r.min(na), g.min(na), bl.min(na), na) {
                        *d = c;
                    }
                });
            }
        }
        width
    }
}
