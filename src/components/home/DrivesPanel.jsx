// Home's list of drives: free space, how full, and a bar that turns amber then red as it fills.
import { Box, Stack, Typography } from '@mui/material';
import WarningAmberRounded from '@mui/icons-material/WarningAmberRounded';
import { colors, hairline } from '../../theme.js';
import { bytes, pct } from '../../utils/format.js';
import { Panel, Bar, tabular } from '../common/ui.jsx';

// Red once it's past the warning, amber from 75% full.
const barColor = (use, limit) => (use >= limit ? colors.hot : use >= 75 ? colors.warn : colors.accent);

export default function DrivesPanel({ disks, limit }) {
  return (
    <Panel title="Drives">
      <Stack sx={{ gap: 1.75 }}>
        {disks.map((d) => {
          const full = d.use >= limit;
          return (
            <Stack key={d.mount} direction="row" sx={{ gap: 1.5, alignItems: 'center' }}>
              <Box sx={{ width: 34, height: 34, borderRadius: 1.5, bgcolor: colors.raised, border: hairline, display: 'grid', placeItems: 'center', flexShrink: 0 }}>
                <Typography variant="caption" sx={{ fontWeight: 700 }}>{d.mount.replace(':', '')}</Typography>
              </Box>
              <Box sx={{ flex: 1, minWidth: 0 }}>
                <Stack direction="row" sx={{ justifyContent: 'space-between', gap: 1, mb: 0.6 }}>
                  <Typography variant="body2" noWrap sx={tabular}>
                    <b>{bytes(d.size - d.used, 0)}</b> <Box component="span" sx={{ color: 'text.secondary' }}>free of {bytes(d.size, 0)}</Box>
                  </Typography>
                  <Stack direction="row" sx={{ alignItems: 'center', gap: 0.5, flexShrink: 0, color: full ? 'error.main' : 'text.secondary' }}>
                    {full && <WarningAmberRounded sx={{ fontSize: 14 }} />}
                    <Typography variant="caption" sx={{ ...tabular, fontWeight: full ? 600 : 400 }}>{pct(d.use)} used</Typography>
                  </Stack>
                </Stack>
                <Bar value={d.use} color={barColor(d.use, limit)} />
              </Box>
            </Stack>
          );
        })}
      </Stack>
    </Panel>
  );
}
