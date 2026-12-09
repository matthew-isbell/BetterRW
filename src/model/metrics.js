// Making sense of the engine's stats snapshot: the readings, what needs a warning, and how BetterRW is doing.
// The engine uses the same reading keys (src-tauri/src/engine/lcd/metrics.rs).
import { isNum, level } from '../utils/numbers.js';
import { temp, pct, bytes } from '../utils/format.js';

export const METRICS = {
  cpuTemp: { label: 'CPU temperature', get: (s) => s?.cpu?.temp },
  cpuLoad: { label: 'CPU load', get: (s) => s?.cpu?.load },
  gpuTemp: { label: 'GPU temperature', get: (s) => s?.gpu?.temp },
  gpuLoad: { label: 'GPU load', get: (s) => s?.gpu?.load },
  down: { label: 'Download speed', get: (s) => s?.net?.down },
  up: { label: 'Upload speed', get: (s) => s?.net?.up },
};

const ADMIN_HINT = 'CPU temperature needs administrator rights, which BetterRW gets through the startup tasks its installer sets up. Reinstalling BetterRW restores them.';

// The chip in the top bar. `busy` while it's waiting for something.
export function sourceStatus(snap, offline) {
  const src = snap?.source;
  if (offline) return { label: 'Not running', color: 'error', tip: 'BetterRW\'s engine isn\'t answering. Restart it from the tray.' };
  if (src?.sensors === 'starting') return { label: 'Starting sensors', color: 'default', tip: 'The sensors take a moment to start.', busy: true };
  if (src?.sensors === 'error') return { label: 'Sensors offline', color: 'error', tip: src.error ?? 'The sensors could not be read.' };
  // A CPU BetterRW can't read the temperature of: everything else still works, and admin rights wouldn't help.
  if (src?.sensors === 'unsupported') return { label: 'Live', color: 'success', tip: `Reading the sensors once a second. ${src.error}` };
  if (src && !src.admin) return { label: 'Limited: not admin', color: 'warning', tip: ADMIN_HINT };
  if (src) return { label: 'Live', color: 'success', tip: 'Reading the sensors once a second.' };
  return { label: 'Connecting', color: 'default', tip: 'Waiting for the first reading.', busy: true };
}

// A temperature's state, as words: shown beside the reading, never as colour alone.
const HEAT = { hot: { label: 'Hot', color: 'error' }, warn: { label: 'Warm', color: 'warning' } };
export const heatState = (v, limit) => HEAT[level(v, limit)] ?? null;

// What needs attention now, as chips for Home. `page` is where a click goes, if anywhere.
export function warnings(snap, a, units) {
  const out = [];
  const hot = (key, name, v, limit) => isNum(v) && v >= limit && out.push({ key, level: 'error', chip: `${name} at ${temp(v, units)}` });
  hot('cpuHot', 'CPU', snap.cpu?.temp, a.cpuTemp);
  hot('gpuHot', 'GPU', snap.gpu?.temp, a.gpuTemp);
  for (const d of snap.disks ?? []) {
    if (d.use >= a.diskFull) out.push({ key: `disk${d.mount}`, level: 'warning', chip: `${d.mount} ${pct(d.use)} full`, tip: `${bytes(d.size - d.used)} free` });
  }
  if (snap.source?.sensors === 'error') out.push({ key: 'sensors', level: 'warning', chip: 'Sensors offline', tip: snap.source.error, page: 'settings' });
  if (snap.source?.sensors === 'ok' && !snap.source.admin && !snap.source.cpuTemp) out.push({ key: 'adminTemp', level: 'info', chip: 'CPU temp needs admin', tip: ADMIN_HINT, page: 'settings' });
  return out;
}
