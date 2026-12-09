// What Home's cards chart: each builder returns the props for TrendChart plus a label for the chart's header.
import { colors } from '../theme.js';
import { isNum, niceCeil } from '../utils/numbers.js';
import { temp, pct, rate } from '../utils/format.js';

// Every chart labels its bottom, middle and top.
const chart = ({ label, series, domain: [lo, hi], format, gutter = 36, threshold }) => ({
  label, series, domain: [lo, hi], ticks: [lo, (lo + hi) / 2, hi], format, gutter, threshold,
});

// A temperature, scaled to its readings (and the alert line) in steps of ten.
export function tempChart({ key, label, color, values, limit, units }) {
  const v = values.filter(isNum);
  const lo = v.length ? Math.max(0, Math.floor((Math.min(...v) - 5) / 10) * 10) : 20;
  const hi = v.length ? Math.ceil((Math.max(...v, limit) + 3) / 10) * 10 : 100;
  return chart({
    label: 'Temperature', series: [{ key, label, color, values }], domain: [lo, hi],
    format: (x) => temp(x, units), threshold: { value: limit, label: `Alert ${temp(limit, units)}` },
  });
}

export const pctChart = ({ title, key, label, color, values }) => chart({ label: title, series: [{ key, label, color, values }], domain: [0, 100], format: pct });

// Download and upload together, scaled to a round speed of at least 1 Mbps.
export function speedChart(down, up) {
  const hi = niceCeil(Math.max(1e6, ...[...down, ...up].filter(isNum).map((b) => b * 8))) / 8;
  return chart({
    label: 'Speed',
    series: [{ key: 'down', label: 'Download', color: colors.down, values: down }, { key: 'up', label: 'Upload', color: colors.up, values: up }],
    domain: [0, hi], format: rate, gutter: 58,
  });
}
