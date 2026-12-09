// Readings as text. Anything missing shows as a dash.
import { isNum } from './numbers.js';

const NONE = '—';

export function temp(v, units = 'C') {
  if (!isNum(v)) return NONE;
  return `${(units === 'F' ? v * 1.8 + 32 : v).toFixed(0)}°${units}`;
}

export const pct = (v) => (isNum(v) ? `${v.toFixed(0)}%` : NONE);

// Divides by `step` until the number fits the unit, e.g. 2048 B → [2, 1] (the 2nd unit).
function scale(v, step, count) {
  let i = 0;
  while (Math.abs(v) >= step && i < count - 1) { v /= step; i++; }
  return [v, i];
}

const BYTE_UNITS = ['B', 'KB', 'MB', 'GB', 'TB'];
export function bytes(v, digits = 1) {
  if (!isNum(v)) return NONE;
  const [n, i] = scale(v, 1024, BYTE_UNITS.length);
  return `${n.toFixed(i === 0 ? 0 : digits)} ${BYTE_UNITS[i]}`;
}

// Network speed in bits per second, the way ISPs quote it.
const RATE_UNITS = ['bps', 'Kbps', 'Mbps', 'Gbps'];
export function rate(bytesPerSec) {
  if (!isNum(bytesPerSec)) return NONE;
  const [n, i] = scale(bytesPerSec * 8, 1000, RATE_UNITS.length);
  return `${n.toFixed(n < 10 && i > 0 ? 1 : 0)} ${RATE_UNITS[i]}`;
}
