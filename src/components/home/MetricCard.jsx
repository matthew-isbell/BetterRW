// One of Home's cards across the top: a reading, its partner reading, and its recent trend.
import { Box, Card, Chip, Stack, Typography } from '@mui/material';
import WarningAmberRounded from '@mui/icons-material/WarningAmberRounded';
import { summarize } from '../../utils/numbers.js';
import { Dot, Muted, tabular } from '../common/ui.jsx';
import TrendChart from '../common/TrendChart.jsx';

// "46°C" → ["46", "°C"], so the number can be big and the unit quiet.
const splitUnit = (s) => {
  const m = /^(-?[\d.,]+)\s*(.*)$/.exec(s);
  return m ? [m[1], m[2]] : [s, ''];
};

// The chart's name, with its average and peak (one line) or a key (several).
function ChartHeader({ chart }) {
  const single = chart.series.length === 1;
  const sum = single ? summarize(chart.series[0].values) : null;
  return (
    <Stack direction="row" sx={{ alignItems: 'baseline', gap: 1, mb: 0.75, minWidth: 0 }}>
      <Typography variant="caption" sx={{ color: 'text.primary', fontWeight: 600 }} noWrap>{chart.label}</Typography>
      <Stack direction="row" sx={{ ml: 'auto', gap: 1.25, flexShrink: 0 }}>
        {single ? (
          <Muted sx={tabular}>
            avg <Box component="span" sx={{ color: 'text.primary' }}>{chart.format(sum?.avg ?? null)}</Box>
            {'  ·  '}peak <Box component="span" sx={{ color: 'text.primary' }}>{chart.format(sum?.max ?? null)}</Box>
          </Muted>
        ) : chart.series.map((s) => (
          <Stack key={s.key} direction="row" sx={{ alignItems: 'center', gap: 0.5 }}>
            <Box sx={{ width: 10, height: 2, borderRadius: 1, bgcolor: s.color }} />
            <Muted>{s.label}</Muted>
          </Stack>
        ))}
      </Stack>
    </Stack>
  );
}

export default function MetricCard({ title, subtitle, color, value, caption, state, stats, chart, times, windowMs }) {
  const [n, unit] = splitUnit(value);
  return (
    <Card sx={{ pt: 2, px: 2, minWidth: 0, display: 'flex', flexDirection: 'column', overflow: 'hidden' }}>
      <Stack direction="row" sx={{ alignItems: 'center', gap: 1, mb: 1.75, minWidth: 0 }}>
        <Dot color={color} />
        <Typography variant="overline" sx={{ color: 'text.primary', lineHeight: 1 }}>{title}</Typography>
        <Muted noWrap sx={{ ml: 'auto', minWidth: 0 }} title={subtitle}>{subtitle}</Muted>
      </Stack>
      <Stack direction="row" sx={{ alignItems: 'flex-end', gap: 2 }}>
        <Box sx={{ minWidth: 0 }}>
          <Stack direction="row" sx={{ alignItems: 'baseline', gap: 0.5 }}>
            <Typography sx={{ fontSize: 38, fontWeight: 600, letterSpacing: '-0.03em', lineHeight: 1, ...tabular }}>{n}</Typography>
            {unit && <Typography sx={{ fontSize: 16, fontWeight: 500, color: 'text.secondary' }}>{unit}</Typography>}
            {state && (
              <Chip color={state.color} variant="outlined" icon={<WarningAmberRounded />} label={state.label}
                sx={{ ml: 1, alignSelf: 'center', height: 22 }} />
            )}
          </Stack>
          <Muted>{caption}</Muted>
        </Box>
        {stats.map((s) => (
          <Box key={s.label} sx={{ ml: 'auto', textAlign: 'right', minWidth: 0 }}>
            <Typography sx={{ fontSize: 22, fontWeight: 600, lineHeight: 1.1, ...tabular }} noWrap>{s.value}</Typography>
            <Muted noWrap component="div">{s.label}</Muted>
          </Box>
        ))}
      </Stack>
      <Box sx={{ mt: 'auto', pt: 2, pb: 1.5 }}>
        <ChartHeader chart={chart} />
        <TrendChart times={times} windowMs={windowMs} {...chart} />
      </Box>
    </Card>
  );
}
