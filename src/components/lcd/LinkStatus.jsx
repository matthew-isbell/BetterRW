// The heatsink screen's connection: a short line under the preview's title, and, when BetterRW can't use the
// screen, an alert at the top of the page saying why.
import { Alert, Stack } from '@mui/material';
import { alpha } from '@mui/material/styles';
import { linkStatus } from '../../model/lcd.js';
import { colors } from '../../theme.js';
import { Dot, Muted } from '../common/ui.jsx';

const DOT = { warning: colors.warn, info: colors.muted };

export function LinkLine({ link }) {
  if (!link) return null;
  const status = linkStatus(link);
  const color = status.ok ? colors.ok : DOT[status.severity];
  return (
    <Stack direction="row" sx={{ alignItems: 'center', gap: 0.75 }}>
      <Dot color={color} size={7} sx={{ boxShadow: `0 0 0 3px ${alpha(color, 0.15)}` }} />
      <Muted>{status.short}</Muted>
    </Stack>
  );
}

export function LinkAlert({ link }) {
  if (!link) return null;
  const status = linkStatus(link);
  return status.ok ? null : <Alert severity={status.severity} variant="outlined">{status.message}</Alert>;
}
