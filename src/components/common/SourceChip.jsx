// The top bar's chip: whether BetterRW is reading its sensors, with why not in its tooltip.
import { Chip, CircularProgress, Tooltip } from '@mui/material';
import { useTelemetry } from '../../state/telemetry.jsx';
import { sourceStatus } from '../../model/metrics.js';

export default function SourceChip() {
  const { snap, offline } = useTelemetry();
  const status = sourceStatus(snap, offline);
  return (
    <Tooltip title={status.tip}>
      <Chip variant="outlined" color={status.color} label={status.label}
        icon={status.busy ? <CircularProgress size={12} sx={{ ml: '6px !important' }} /> : undefined} />
    </Tooltip>
  );
}
