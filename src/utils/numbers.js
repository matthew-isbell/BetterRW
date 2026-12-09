// Number helpers shared by the formatters and the charts.

export const isNum = (v) => typeof v === 'number' && Number.isFinite(v);

// Lowest, highest and average of the numbers in a list, or null if there are none.
export function summarize(values) {
  const v = values.filter(isNum);
  if (!v.length) return null;
  return { min: Math.min(...v), max: Math.max(...v), avg: v.reduce((a, b) => a + b, 0) / v.length };
}

// 'hot' at or over the limit, 'warn' within `margin` of it, otherwise null.
export function level(v, limit, margin = 12) {
  if (!isNum(v)) return null;
  if (v >= limit) return 'hot';
  if (v >= limit - margin) return 'warn';
  return null;
}

// Round up to 1, 2, 2.5 or 5 × a power of ten.
export function niceCeil(v) {
  if (!(v > 0)) return 1;
  const step = 10 ** Math.floor(Math.log10(v));
  for (const m of [1, 2, 2.5, 5, 10]) if (m * step >= v) return m * step;
  return 10 * step;
}
