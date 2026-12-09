// Every heatsink screen, drawn in a 320 x 240 design space (lcd/mod.rs scales it to the panel). The tile grid
// matches the page's editor (src/model/lcd.js: TEMPLATES and tileRects).
use std::f32::consts::PI;

use chrono::{DateTime, Local};
use serde_json::Value;
use tiny_skia::{LineCap, PathBuilder};

use tiny_skia::Pixmap;

use super::draw::{self, fit_size, measure, parse_color, Align, Baseline, Canvas, Rgba, TextStyle};
use super::metrics::{metric, metric_info, Point, HISTORY};
use super::View;
use crate::engine::util::{json_str as s, round};

pub const W: f32 = 320.0;
pub const H: f32 = 240.0;
const MUTED: Rgba = Rgba(0x9a, 0xa0, 0xa6, 1.0);
const PAD: f32 = 10.0;
const GAP: f32 = 8.0;
const BAR_H: f32 = 26.0;

/// What a screen is drawn from.
pub struct Scene<'a> {
    pub snap: &'a Value,
    pub history: &'a [Point],
    pub lcd: &'a Value,
    pub units: &'a str,
    /// The Image screen's picture: None with no picture chosen, Some(None) if it can't be shown.
    pub picture: Option<Option<&'a Pixmap>>,
    pub now: DateTime<Local>,
}

/* ---------- readings ---------- */

/// JavaScript's toFixed: rounds halves away from zero.
fn fixed(v: f64, digits: usize) -> String {
    format!("{:.*}", digits, round(v, digits as i32))
}

fn temp(v: Option<f64>, units: &str) -> String {
    match v {
        Some(v) => {
            let n = if units == "F" { v * 1.8 + 32.0 } else { v };
            format!("{}°{}", fixed(n, 0), if units == "F" { "F" } else { "C" })
        }
        None => "—".into(),
    }
}

fn rate(v: Option<f64>) -> String {
    let Some(b) = v else { return "—".into() };
    let mut v = b * 8.0;
    let units = ["bps", "Kbps", "Mbps", "Gbps"];
    let mut i = 0;
    while v >= 1000.0 && i < units.len() - 1 {
        v /= 1000.0;
        i += 1;
    }
    format!("{} {}", fixed(v, if v < 10.0 && i > 0 { 1 } else { 0 }), units[i])
}

fn fmt_metric(key: &str, v: Option<f64>, units: &str) -> String {
    let Some((_, m)) = metric_info(key) else { return "—".into() };
    match (m.unit, v) {
        ("temp", _) => temp(v, units),
        (_, None) => "—".into(),
        ("pct", Some(v)) => format!("{}%", fixed(v, 0)),
        _ => rate(v),
    }
}

/* ---------- small helpers ---------- */

#[derive(Clone, Copy)]
struct R {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

fn align_x(r: R, align: Align, pad: f32) -> f32 {
    match align {
        Align::Center => r.x + r.w / 2.0,
        Align::Right => r.x + r.w - pad,
        Align::Left => r.x + pad,
    }
}

/// The time, en-US style: 12-hour ("03:07 PM") or, with `clock24` in the settings, 24-hour ("15:07").
/// `seconds` adds them.
fn time_of(sc: &Scene, seconds: bool) -> String {
    let format = match (sc.lcd["clock24"].as_bool() == Some(true), seconds) {
        (true, false) => "%H:%M",
        (true, true) => "%H:%M:%S",
        (false, false) => "%I:%M %p",
        (false, true) => "%I:%M:%S %p",
    };
    sc.now.format(format).to_string()
}
/// The date, as "Sat, Dec 5".
fn date_short(now: &DateTime<Local>) -> String {
    now.format("%a, %b %-d").to_string()
}

/// The readings the Image or Clock screen lists along its bottom, as "CPU 45°C": the settings' `imageReadings` or
/// `clockReadings`, up to three reading keys (settings.rs fills in CPU and GPU temperatures if they're missing).
fn readings(sc: &Scene, key: &str) -> Vec<String> {
    let keys = sc.lcd[key].as_array().map_or(&[][..], Vec::as_slice);
    keys.iter()
        .filter_map(Value::as_str)
        .take(3)
        .filter_map(|k| metric_info(k).map(|(_, m)| format!("{} {}", m.short, fmt_metric(k, metric(sc.snap, k), sc.units))))
        .collect()
}

/* ---------- tiles ---------- */

fn tile_rects(layout: &Value) -> Vec<R> {
    let third = 1.0 / 3.0;
    let cells = match s(&layout["template"]) {
        "one" => vec![[0.0, 0.0, 1.0, 1.0]],
        "two" => vec![[0.0, 0.0, 0.5, 1.0], [0.5, 0.0, 0.5, 1.0]],
        "stack" => vec![[0.0, 0.0, 1.0, 0.5], [0.0, 0.5, 1.0, 0.5]],
        "hero" => vec![[0.0, 0.0, 1.0, 0.55], [0.0, 0.55, 0.5, 0.45], [0.5, 0.55, 0.5, 0.45]],
        "side" => vec![[0.0, 0.0, 0.55, 1.0], [0.55, 0.0, 0.45, 0.5], [0.55, 0.5, 0.45, 0.5]],
        "six" => (0..2).flat_map(|r| (0..3).map(move |c| [c as f32 * third, r as f32 * 0.5, third, 0.5])).collect(),
        _ => vec![[0.0, 0.0, 0.5, 0.5], [0.5, 0.0, 0.5, 0.5], [0.0, 0.5, 0.5, 0.5], [0.5, 0.5, 0.5, 0.5]],
    };
    let top = if layout["header"].as_bool().unwrap_or(false) { BAR_H } else { PAD };
    let (ax, aw, ah) = (PAD, W - PAD * 2.0, H - top - PAD);
    cells
        .into_iter()
        .map(|[cx, cy, cw, ch]| {
            let l = if cx > 0.0 { GAP / 2.0 } else { 0.0 };
            let r = if cx + cw < 0.999 { GAP / 2.0 } else { 0.0 };
            let t = if cy > 0.0 { GAP / 2.0 } else { 0.0 };
            let b = if cy + ch < 0.999 { GAP / 2.0 } else { 0.0 };
            R { x: ax + cx * aw + l, y: top + cy * ah + t, w: cw * aw - l - r, h: ch * ah - t - b }
        })
        .collect()
}

fn draw_widget(cv: &mut Canvas, sc: &Scene, tile: &Value, r: R, accent: Rgba) {
    let color = tile["color"].as_str().and_then(parse_color).unwrap_or(accent);
    let kind = s(&tile["type"]);
    let align = if kind == "tile" || kind == "graph" { Align::Left } else { Align::Center };
    let saved = cv.save();
    cv.clip_rect(r.x, r.y, r.w, r.h);

    match kind {
        "clock" => {
            let time = time_of(sc, tile["seconds"].as_bool() == Some(true));
            let date = date_short(&sc.now);
            let pad = (r.w * 0.06).clamp(6.0, 12.0);
            if tile["date"].as_bool() == Some(true) {
                let size = fit_size(&time, r.w - pad * 2.0, 64f32.min(r.h * 0.5), 500);
                let date_size = (size * 0.36).min(r.h * 0.2).max(7.0);
                let top = r.y + (r.h - size - date_size * 1.4) / 2.0;
                cv.text(&time, align_x(r, align, pad), top + size / 2.0, TextStyle::new(size, 500, color).middle(align));
                let ds = fit_size(&date, r.w - pad * 2.0, date_size, 500);
                cv.text(&date, align_x(r, align, pad), top + size + date_size * 0.9, TextStyle::new(ds, 500, MUTED).middle(align));
            } else {
                let size = fit_size(&time, r.w - pad * 2.0, 72f32.min(r.h * 0.6), 500);
                cv.text(&time, align_x(r, align, pad), r.y + r.h / 2.0, TextStyle::new(size, 500, color).middle(align));
            }
        }
        "text" => {
            let text = s(&tile["text"]);
            let size = fit_size(text, r.w - 16.0, 40f32.min(r.h * 0.5), 600);
            cv.text(text, align_x(r, align, 8.0), r.y + r.h / 2.0, TextStyle::new(size, 600, color).middle(align));
        }
        _ => {
            let key = s(&tile["metric"]);
            let info = metric_info(key);
            let v = metric(sc.snap, key);
            let value = fmt_metric(key, v, sc.units);
            let frac = match (v, info) {
                (Some(v), Some((_, m))) => (v / m.max).clamp(0.0, 1.0) as f32,
                _ => 0.0,
            };
            let label = info.map_or("", |(_, m)| m.short);
            match kind {
                "tile" => {
                    let pad = 10f32.min(r.w * 0.07);
                    let show_bar = r.h >= 44.0;
                    let label_size = (r.h * 0.14).clamp(7.0, 11.0);
                    cv.text(label, align_x(r, align, pad), r.y + pad * 0.8, TextStyle::new(label_size, 600, MUTED).align(align).baseline(Baseline::Top));
                    let top = r.y + pad * 0.8 + label_size + 2.0;
                    let bottom = r.y + r.h - if show_bar { pad + 8.0 } else { pad * 0.6 };
                    let size = fit_size(&value, r.w - pad * 2.0, ((bottom - top) * 0.72).max(8.0), 600);
                    cv.text(&value, align_x(r, align, pad), (top + bottom) / 2.0, TextStyle::new(size, 600, Rgba::WHITE).middle(align));
                    if show_bar {
                        let by = r.y + r.h - pad - 4.0;
                        cv.fill_round_rect(r.x + pad, by, r.w - pad * 2.0, 4.0, 2.0, Rgba::WHITE.alpha(0.08));
                        if frac > 0.0 {
                            cv.fill_round_rect(r.x + pad, by, (r.w - pad * 2.0) * frac, 4.0, 2.0, color);
                        }
                    }
                }
                "number" => {
                    let label_h = (r.h * 0.2).clamp(7.0, 12.0);
                    cv.text(label, align_x(r, align, 4.0), r.y + 2.0, TextStyle::new(label_h, 600, MUTED).align(align).baseline(Baseline::Top));
                    let size = fit_size(&value, r.w - 8.0, (r.h - label_h - 6.0) * 0.95, 600);
                    cv.text(&value, align_x(r, align, 4.0), r.y + label_h + 4.0 + (r.h - label_h - 4.0) / 2.0, TextStyle::new(size, 600, color).middle(align));
                }
                "gauge" => {
                    let cx = r.x + r.w / 2.0;
                    let cy = r.y + r.h / 2.0 + r.w.min(r.h) * 0.04;
                    let rad = r.w.min(r.h) / 2.0 - 3.0;
                    let stroke = (rad * 0.15).max(3.0);
                    let (a0, span) = (PI * 0.75, PI * 1.5);
                    cv.stroke_path(draw::arc(cx, cy, rad - stroke / 2.0, a0, a0 + span), Rgba::WHITE.alpha(0.1), stroke, LineCap::Round);
                    if frac > 0.0 {
                        cv.stroke_path(draw::arc(cx, cy, rad - stroke / 2.0, a0, a0 + span * frac), color, stroke, LineCap::Round);
                    }
                    let size = fit_size(&value, (rad - stroke) * 1.6, rad * 0.5, 600);
                    cv.text(&value, cx, cy - rad * 0.04, TextStyle::new(size, 600, Rgba::WHITE).middle(Align::Center));
                    let ls = fit_size(label, rad * 1.1, (rad * 0.2).max(7.0), 600);
                    cv.text(label, cx, cy + rad * 0.62, TextStyle::new(ls, 600, MUTED).middle(Align::Center));
                }
                "graph" => {
                    let pad = 6.0;
                    let head = (r.h * 0.28).clamp(10.0, 22.0);
                    cv.text(label, r.x + pad + 2.0, r.y + pad + head / 2.0, TextStyle::new((head * 0.5).max(7.0), 600, MUTED).baseline(Baseline::Middle));
                    let size = fit_size(&value, r.w * 0.55, head, 600);
                    cv.text(&value, r.x + r.w - pad - 2.0, r.y + pad + head / 2.0, TextStyle::new(size, 600, Rgba::WHITE).middle(Align::Right));

                    let pts: Vec<f32> = info.map_or(vec![], |(i, _)| sc.history.iter().filter_map(|p| p[i]).map(|v| v as f32).collect());
                    let (gx, gy) = (r.x + pad, r.y + pad + head + 4.0);
                    let gw = r.w - pad * 2.0;
                    let gh = r.y + r.h - pad - gy;
                    if pts.len() > 1 && gh > 4.0 {
                        let max = pts.iter().cloned().fold(f32::MIN, f32::max);
                        let min = pts.iter().cloned().fold(f32::MAX, f32::min);
                        let unit = info.map_or("", |(_, m)| m.unit);
                        let (mut lo, mut hi) = (0.0, if unit == "pct" { 100.0 } else if max * 1.15 != 0.0 { max * 1.15 } else { 1.0 });
                        if unit == "temp" {
                            lo = (min - 5.0).max(0.0);
                            hi = max + 5.0;
                        }
                        let n = pts.len();
                        let px = |i: usize| gx + gw - (n - 1 - i) as f32 * (gw / (HISTORY - 1) as f32); // newest point on the right edge
                        let range = if hi - lo != 0.0 { hi - lo } else { 1.0 };
                        let py = |v: f32| gy + gh - (v - lo) / range * gh;
                        let mut line = PathBuilder::new();
                        for (i, v) in pts.iter().enumerate() {
                            if i == 0 { line.move_to(px(i), py(*v)) } else { line.line_to(px(i), py(*v)) }
                        }
                        let mut area = line.clone();
                        cv.stroke_path(line.finish(), color, 1.5, LineCap::Butt);
                        area.line_to(px(n - 1), gy + gh);
                        area.line_to(px(0), gy + gh);
                        area.close();
                        cv.fill_path(area.finish(), color.alpha(0.18));
                    }
                }
                _ => {}
            }
        }
    }
    cv.restore(saved);
}

/* ---------- the whole screen ---------- */

fn placeholder(cv: &mut Canvas, text: &str) {
    cv.text(text, W / 2.0, H / 2.0, TextStyle::new(14.0, 600, Rgba(0x66, 0x66, 0x66, 1.0)).middle(Align::Center));
}

/// The Image screen's readings, on a dark strip along the bottom so they read over any picture.
fn readings_strip(cv: &mut Canvas, items: &[String]) {
    let label = items.join("  ·  ");
    let size = fit_size(&label, W - 40.0, 16.0, 600);
    let tw = measure(&label, size, 600);
    cv.fill_rect((W - tw) / 2.0 - 10.0, H - 34.0, tw + 20.0, 24.0, Rgba(0, 0, 0, 0.55));
    cv.text(&label, W / 2.0, H - 22.0, TextStyle::new(size, 600, Rgba::WHITE).middle(Align::Center));
}

/// Whether the screen shows the user's picture: the Image screen, or the tiles with it behind them (`tilesImage`).
pub fn shows_picture(mode: &str, lcd: &Value) -> bool {
    mode == "image" || (mode == "tiles" && lcd["tilesImage"].as_bool() == Some(true))
}

/// Draws one frame.
pub fn draw(cv: &mut Canvas, view: &View, sc: &Scene) {
    cv.clear();
    if view.mode == "off" {
        return;
    }
    let accent = parse_color(&view.accent).unwrap_or(Rgba(0x4d, 0xd0, 0xe1, 1.0));
    match view.mode.as_str() {
        "image" => {
            match sc.picture {
                Some(Some(p)) => cv.draw_cover(p, 0.0, 0.0, W, H),
                Some(None) => placeholder(cv, "Can't show this image"),
                None => placeholder(cv, "No image chosen"),
            }
            let items = readings(sc, "imageReadings");
            if !items.is_empty() {
                readings_strip(cv, &items);
            }
        }
        "clock" => {
            cv.text(&time_of(sc, false), W / 2.0, H * 0.42, TextStyle::new(56.0, 300, Rgba::WHITE).middle(Align::Center));
            cv.text(&sc.now.format("%A, %b %-d").to_string(), W / 2.0, H * 0.42 + 40.0, TextStyle::new(13.0, 500, MUTED).middle(Align::Center));
            let line = readings(sc, "clockReadings").join("   ");
            let size = fit_size(&line, W - 32.0, 15.0, 600);
            cv.text(&line, W / 2.0, H - 26.0, TextStyle::new(size, 600, accent).middle(Align::Center));
        }
        _ => {
            // tiles: the user's grid, on the picture with `tilesImage` (darkened under the tiles and time bar so
            // they read over it)
            let layout = &sc.lcd["layout"];
            let backdrop = match sc.picture {
                Some(Some(p)) if shows_picture(&view.mode, sc.lcd) => Some(p),
                _ => None,
            };
            if let Some(p) = backdrop {
                cv.draw_cover(p, 0.0, 0.0, W, H);
            }
            if layout["header"].as_bool() == Some(true) {
                // The time bar across the top.
                if backdrop.is_some() {
                    cv.fill_rect(0.0, 0.0, W, BAR_H, Rgba(0, 0, 0, 0.5));
                }
                let y = BAR_H / 2.0 + 1.0;
                cv.text(&time_of(sc, false), PAD + 2.0, y, TextStyle::new(11.0, 600, MUTED).baseline(Baseline::Middle));
                cv.text(&date_short(&sc.now), W - PAD - 16.0, y, TextStyle::new(11.0, 600, MUTED).middle(Align::Right));
                cv.fill_path(PathBuilder::from_circle(W - PAD - 4.0, y, 3.5), accent);
            }
            let tiles = layout["tiles"].as_array().map_or(&[][..], Vec::as_slice);
            for (r, tile) in tile_rects(layout).into_iter().zip(tiles) {
                if !tile.is_object() {
                    continue;
                }
                let fill = if backdrop.is_some() { Rgba(0, 0, 0, 0.55) } else { Rgba::WHITE.alpha(0.05) };
                cv.fill_round_rect(r.x, r.y, r.w, r.h, 7.0, fill);
                draw_widget(cv, sc, tile, r, accent);
            }
        }
    }
}
