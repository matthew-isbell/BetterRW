// Chips for whatever needs attention now; the ones Settings can help with open it.
import { Chip, Stack, Tooltip } from '@mui/material';
import CheckCircleOutline from '@mui/icons-material/CheckCircleOutlineRounded';
import WarningAmberRounded from '@mui/icons-material/WarningAmberRounded';
import InfoOutlined from '@mui/icons-material/InfoOutlined';
import { warnings } from '../../model/metrics.js';

export default function HealthChips({ snap, settings, go }) {
  const issues = warnings(snap, settings.alerts, settings.units);
  return (
    <Stack direction="row" sx={{ gap: 1, flexWrap: 'wrap', justifyContent: { md: 'flex-end' } }}>
      {issues.length === 0 ? (
        <Chip icon={<CheckCircleOutline />} color="success" variant="outlined" label="Everything looks normal" />
      ) : (
        issues.map((i) => (
          <Tooltip key={i.key} title={i.tip ?? ''}>
            <Chip icon={i.level === 'info' ? <InfoOutlined /> : <WarningAmberRounded />} color={i.level === 'info' ? 'default' : i.level}
              variant="outlined" label={i.chip} onClick={i.page ? () => go(i.page) : undefined} />
          </Tooltip>
        ))
      )}
    </Stack>
  );
}
