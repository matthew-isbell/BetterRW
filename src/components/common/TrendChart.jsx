import { useState } from 'react';
import { Box, Stack, Typography } from '@mui/material';
import { colors, hairline } from '../../theme.js';
import { isNum } from '../../utils/numbers.js';
import { Dot, Muted, tabular } from './ui.jsx';
import useWidth from '../../hooks/useWidth.js';

// A small labelled line chart: what the line is, how far back it goes, a scale on the left,
// "… ago / now" along the bottom, an optional alert line, and a readout under the pointer.
//
// series: [{ key, label, color, values: number[] }]  values line up with `times` (ms timestamps)
// domain: [lo, hi] in data units; ticks: values to label on the left; format: value → text

const PLOT_H = 96;
const AXIS_H = 18;
const TOP = 6;

function spanLabel(ms) {
  const s = Math.round(ms / 1000);
  if (s < 60) return `${s} s`;
  const m = Math.round(s / 60);
  return m < 90 ? `${m} min` : `${Math.round(m / 60)} h`;
}

const agoLabel = (ms) => (ms < 1500 ? 'now' : `${spanLabel(ms)} ago`);

export default function TrendChart({ times, series, windowMs, domain, ticks, format, threshold, gutter = 40 }) {
  const [ref, width] = useWidth();
  const [hover, setHover] = useState(null);
  const [lo, hi] = domain;
  const plotW = Math.max(0, width - gutter);
  const tEnd = times.length ? times[times.length - 1] : Date.now();
  const tStart = tEnd - windowMs;

  const x = (t) => gutter + ((t - tStart) / windowMs) * plotW;
  const y = (v) => TOP + PLOT_H - ((Math.min(hi, Math.max(lo, v)) - lo) / (hi - lo || 1)) * PLOT_H;

  // One path per series; a missing reading breaks the line rather than inventing a value.
  const pathFor = (values) => {
    let d = '';
    let pen = false;
    values.forEach((v, i) => {
      if (!isNum(v) || times[i] < tStart) { pen = false; return; }
      d += `${pen ? 'L' : 'M'}${x(times[i]).toFixed(1)},${y(v).toFixed(1)}`;
      pen = true;
    });
    return d;
  };

  const lastIndex = (values) => values.findLastIndex(isNum);

  const onMove = (e) => {
    if (!times.length) return;
    const rect = e.currentTarget.getBoundingClientRect();
    const px = e.clientX - rect.left;
    if (px < gutter) { setHover(null); return; }
    const t = tStart + ((px - gutter) / plotW) * windowMs;
    let best = 0;
    for (let i = 0; i < times.length; i++) if (Math.abs(times[i] - t) < Math.abs(times[best] - t)) best = i;
    setHover(best);
  };

  const single = series.length === 1;
  const hx = hover !== null && times[hover] !== undefined ? x(times[hover]) : null;
  const xTicks = [
    { t: tStart, label: `${spanLabel(windowMs)} ago`, anchor: 'start' },
    { t: tStart + windowMs / 2, label: `${spanLabel(windowMs / 2)} ago`, anchor: 'middle' },
    { t: tEnd, label: 'now', anchor: 'end' },
  ];

  return (
    <Box ref={ref} sx={{ position: 'relative', height: TOP + PLOT_H + AXIS_H, userSelect: 'none' }}>
      {width > 0 && (
        <svg width={width} height={TOP + PLOT_H + AXIS_H} onPointerMove={onMove} onPointerLeave={() => setHover(null)}
          style={{ display: 'block', overflow: 'visible', cursor: 'crosshair' }}>
          {single && (
            <defs>
              <linearGradient id={`fill-${series[0].key}`} x1="0" y1="0" x2="0" y2="1">
                <stop offset="0%" stopColor={series[0].color} stopOpacity="0.18" />
                <stop offset="100%" stopColor={series[0].color} stopOpacity="0" />
              </linearGradient>
            </defs>
          )}

          {/* Scale: quiet gridlines with their values on the left. */}
          {ticks.map((v) => (
            <g key={v}>
              <line x1={gutter} x2={width} y1={y(v)} y2={y(v)} stroke="rgba(255,255,255,0.06)" strokeWidth="1" />
              <text x={gutter - 6} y={y(v)} dy="0.32em" textAnchor="end" fontSize="10" fill={colors.muted} style={tabular}>
                {format(v)}
              </text>
            </g>
          ))}

          {/* The alert line, labelled so it reads without a legend. */}
          {threshold && threshold.value > lo && threshold.value < hi && (
            <g>
              <line x1={gutter} x2={width} y1={y(threshold.value)} y2={y(threshold.value)} stroke={colors.hot} strokeOpacity="0.7" strokeWidth="1" strokeDasharray="3 3" />
              <text x={width} y={y(threshold.value) - 4} textAnchor="end" fontSize="10" fill={colors.text} fillOpacity="0.8">
                {threshold.label}
              </text>
            </g>
          )}

          {single && (() => {
            const d = pathFor(series[0].values);
            const li = lastIndex(series[0].values);
            if (!d || li < 0) return null;
            const firstI = series[0].values.findIndex((v, i) => isNum(v) && times[i] >= tStart);
            return <path d={`${d}L${x(times[li]).toFixed(1)},${TOP + PLOT_H}L${x(times[firstI]).toFixed(1)},${TOP + PLOT_H}Z`} fill={`url(#fill-${series[0].key})`} />;
          })()}

          {series.map((s) => (
            <path key={s.key} d={pathFor(s.values)} fill="none" stroke={s.color} strokeWidth="1.75" strokeLinejoin="round" strokeLinecap="round" />
          ))}

          {/* The latest reading, marked at the right edge. */}
          {hover === null && series.map((s) => {
            const li = lastIndex(s.values);
            return li < 0 ? null : <circle key={s.key} cx={x(times[li])} cy={y(s.values[li])} r="3" fill={s.color} stroke={colors.surface} strokeWidth="1.5" />;
          })}

          {xTicks.map((tk) => (
            <text key={tk.label} x={tk.anchor === 'start' ? gutter : tk.anchor === 'end' ? width : x(tk.t)} y={TOP + PLOT_H + 13}
              textAnchor={tk.anchor} fontSize="10" fill={colors.muted}>
              {tk.label}
            </text>
          ))}

          {hx !== null && (
            <g pointerEvents="none">
              <line x1={hx} x2={hx} y1={TOP} y2={TOP + PLOT_H} stroke="rgba(255,255,255,0.25)" strokeWidth="1" />
              {series.map((s) => (isNum(s.values[hover])
                ? <circle key={s.key} cx={hx} cy={y(s.values[hover])} r="3.5" fill={s.color} stroke={colors.surface} strokeWidth="1.5" />
                : null))}
            </g>
          )}
        </svg>
      )}

      {hx !== null && (
        <Box sx={{
          position: 'absolute', top: -4, pointerEvents: 'none', zIndex: 2,
          left: Math.min(Math.max(hx, gutter + 60), width - 60), transform: 'translate(-50%, -100%)',
          bgcolor: colors.raised, border: hairline, borderRadius: 1, px: 1, py: 0.5,
          boxShadow: '0 4px 14px rgba(0,0,0,0.4)', whiteSpace: 'nowrap',
        }}>
          <Muted component="div" sx={{ lineHeight: 1.3 }}>
            {agoLabel(tEnd - times[hover])}
          </Muted>
          {series.map((s) => (
            <Stack key={s.key} direction="row" sx={{ alignItems: 'center', gap: 0.75 }}>
              <Dot color={s.color} size={7} />
              <Typography variant="caption" sx={{ fontWeight: 600, ...tabular, lineHeight: 1.4 }}>
                {format(s.values[hover])}
              </Typography>
              {!single && <Muted sx={{ lineHeight: 1.4 }}>{s.label}</Muted>}
            </Stack>
          ))}
        </Box>
      )}
    </Box>
  );
}
