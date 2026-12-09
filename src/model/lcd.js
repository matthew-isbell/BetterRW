// The heatsink screen's vocabulary, shared by the pages that set it up: screens and tile layouts.
// The engine (src-tauri/src/engine/lcd) does the drawing and sending; it uses the same names and sizes.
import { METRICS } from './metrics.js';

export const SCREEN_MODES = [
  { id: 'tiles', label: 'Tiles' }, { id: 'image', label: 'Image' }, { id: 'clock', label: 'Clock' }, { id: 'off', label: 'Off' },
];

// What the screen shows now, as the engine reports it. Before the first reading it's the saved screen.
export const lcdView = (snap, lcd) => snap?.lcdView ?? { mode: lcd.mode, accent: lcd.accent, brightness: lcd.brightness };

// The heatsink screen's connection: a few words for Settings' status list, a sentence for the LCD page.
export function linkStatus(link) {
  if (link?.connected) return { ok: true, short: `Connected · ${link.width}×${link.height}` };
  if (link?.rosewillRunning) {
    return { short: 'Rosewill app has it', severity: 'warning', message: 'The Rosewill app is using the heatsink screen. Close it, including its icon in the system tray, and BetterRW takes over within a few seconds.' };
  }
  if (link?.error) return { short: 'Not found', severity: 'info', message: `BetterRW can't use the heatsink screen: ${link.error}` };
  return { short: 'Not found', severity: 'info', message: 'Looking for the heatsink screen… If this doesn\'t change, check the heatsink\'s USB cable to the motherboard.' };
}

/* ---------- layouts ---------- */

// The engine draws every screen at 320x240 and scales it to whatever the panel reports. Layouts, the preview and
// the Image screen's picture all use that size.
export const BASE_W = 320;
export const BASE_H = 240;

// What a tile can hold. The first four show a reading; `metric` says which.
export const WIDGETS = {
  tile: { label: 'Tile', hint: 'Name, value and a bar' },
  number: { label: 'Number', hint: 'Just the value, large' },
  gauge: { label: 'Gauge', hint: 'Ring that fills up' },
  graph: { label: 'Graph', hint: 'Last minute as a line' },
  clock: { label: 'Clock', hint: 'Time, optionally the date' },
  text: { label: 'Text', hint: 'Your own words' },
};
export const isReading = (type) => type === 'tile' || type === 'number' || type === 'gauge' || type === 'graph';

// Whether the screen shows the time anywhere (the Clock screen, the tiles' time bar, or a clock tile in the layout),
// so the 12/24-hour choice only appears where it does something.
export function showsTime(lcd) {
  if (lcd.mode === 'clock') return true;
  if (lcd.mode !== 'tiles') return false;
  const { layout } = lcd;
  return layout.header || layout.tiles.slice(0, tileCount(layout)).some((t) => t?.type === 'clock');
}

// What a tile holds (`name`) and how it shows it (`kind`, if there's more than one way).
export function tileLabel(t) {
  if (!t) return { name: 'Empty' };
  if (isReading(t.type)) return { name: METRICS[t.metric]?.label ?? t.metric, kind: WIDGETS[t.type].label };
  if (t.type === 'text') return { name: t.text || 'Empty text', kind: 'Text' };
  return { name: WIDGETS[t.type]?.label ?? t.type };
}

export const tileName = (t) => {
  const { name, kind } = tileLabel(t);
  return kind ? `${name} · ${kind}` : name;
};

export function makeTile(type, from = null) {
  const t = { type, color: null };
  if (isReading(type)) t.metric = from && isReading(from.type) ? from.metric : 'cpuTemp';
  if (type === 'clock') Object.assign(t, { date: true, seconds: false, color: '#ffffff' });
  if (type === 'text') Object.assign(t, { text: 'BetterRW', color: '#ffffff' });
  return t;
}

// Grid shapes, as fractions of the area under the optional time bar.
export const TEMPLATES = {
  one: { label: 'One big tile', cells: [[0, 0, 1, 1]] },
  two: { label: 'Two side by side', cells: [[0, 0, 0.5, 1], [0.5, 0, 0.5, 1]] },
  stack: { label: 'Two stacked', cells: [[0, 0, 1, 0.5], [0, 0.5, 1, 0.5]] },
  hero: { label: 'One wide, two below', cells: [[0, 0, 1, 0.55], [0, 0.55, 0.5, 0.45], [0.5, 0.55, 0.5, 0.45]] },
  side: { label: 'One tall, two beside', cells: [[0, 0, 0.55, 1], [0.55, 0, 0.45, 0.5], [0.55, 0.5, 0.45, 0.5]] },
  quad: { label: 'Four', cells: [[0, 0, 0.5, 0.5], [0.5, 0, 0.5, 0.5], [0, 0.5, 0.5, 0.5], [0.5, 0.5, 0.5, 0.5]] },
  six: { label: 'Six', cells: [0, 1, 2].flatMap((c) => [[c / 3, 0, 1 / 3, 0.5]]).concat([0, 1, 2].map((c) => [c / 3, 0.5, 1 / 3, 0.5])) },
};
const MAX_TILES = 6;
const PAD = 10;
const GAP = 8;
const BAR_H = 26;

// Pixel boxes (in 320x240 design space) for each tile of a layout.
// How many tiles the layout's shape has room for (the saved list keeps spares for bigger shapes).
export const tileCount = (layout) => TEMPLATES[layout.template].cells.length;

export function tileRects(layout) {
  const top = layout.header ? BAR_H : PAD;
  const ax = PAD;
  const aw = BASE_W - PAD * 2;
  const ah = BASE_H - top - PAD;
  const cells = (TEMPLATES[layout.template] ?? TEMPLATES.quad).cells;
  return cells.map(([cx, cy, cw, ch]) => {
    const l = cx > 0 ? GAP / 2 : 0;
    const r = cx + cw < 0.999 ? GAP / 2 : 0;
    const t = cy > 0 ? GAP / 2 : 0;
    const b = cy + ch < 0.999 ? GAP / 2 : 0;
    return { x: ax + cx * aw + l, y: top + cy * ah + t, w: cw * aw - l - r, h: ch * ah - t - b };
  });
}

const padTiles = (tiles) => [...tiles, ...Array(MAX_TILES).fill(null)].slice(0, MAX_TILES);

// The standard screen: time bar on top, four tiles.
export function defaultLayout() {
  const tiles = ['cpuTemp', 'gpuTemp', 'cpuLoad', 'gpuLoad'].map((metric) => ({ type: 'tile', metric, color: null }));
  return { template: 'quad', header: true, tiles: padTiles(tiles) };
}

// A saved layout, checked: an unknown shape falls back to the standard screen, and a tile BetterRW can't show is emptied.
export function validLayout(saved) {
  if (!saved || !TEMPLATES[saved.template] || !Array.isArray(saved.tiles)) return defaultLayout();
  const ok = (t) => t && WIDGETS[t.type] && (!isReading(t.type) || METRICS[t.metric]);
  return { ...saved, tiles: padTiles(saved.tiles.map((t) => (ok(t) ? t : null))) };
}

// The readings along the bottom of the Image and Clock screens: how many there can be (the engine's screens.rs
// takes as many), what they start as, and a saved list kept to known keys.
export const MAX_READINGS = 3;
export const DEFAULT_READINGS = ['cpuTemp', 'gpuTemp'];
export const validReadings = (list) => (Array.isArray(list) ? list.filter((k) => METRICS[k]).slice(0, MAX_READINGS) : DEFAULT_READINGS);

// The biggest GIF the screen takes. It's kept whole (so it plays) in the settings, which every change resends.
const MAX_GIF_MB = 8;

// A picked file as the picture for the settings: a GIF as it is, so it plays; anything else shrunk to the screen's
// size as a JPEG, cropped to fill, so the saved settings stay small.
export function fileToLcdImage(file, w = BASE_W, h = BASE_H) {
  if (file.type === 'image/gif') {
    if (file.size > MAX_GIF_MB * 1024 * 1024) return Promise.reject(new Error(`That GIF is over ${MAX_GIF_MB} MB. Pick a smaller one.`));
    return new Promise((resolve, reject) => {
      const r = new FileReader();
      r.onload = () => resolve(r.result);
      r.onerror = () => reject(new Error('That GIF could not be read.'));
      r.readAsDataURL(file);
    });
  }
  return new Promise((resolve, reject) => {
    const img = new Image();
    const url = URL.createObjectURL(file);
    img.onerror = () => { URL.revokeObjectURL(url); reject(new Error("That file isn't a picture BetterRW can show.")); };
    img.onload = () => {
      URL.revokeObjectURL(url);
      const c = document.createElement('canvas');
      c.width = w;
      c.height = h;
      const s = Math.max(w / img.naturalWidth, h / img.naturalHeight);
      c.getContext('2d').drawImage(img, (w - img.naturalWidth * s) / 2, (h - img.naturalHeight * s) / 2, img.naturalWidth * s, img.naturalHeight * s);
      resolve(c.toDataURL('image/jpeg', 0.85));
    };
    img.src = url;
  });
}
