// The heatsink screen's connection, at the top of the LCD page: connected (with a switch to stop sending),
// or why not.
import { Alert, Box, Chip, Stack } from '@mui/material';
import { useSettings } from '../../state/settings.jsx';
import { linkStatus } from '../../model/lcd.js';
import { LabeledSwitch, Muted } from '../common/ui.jsx';

export default function LinkStatus({ link }) {
  const { settings, updateLcd } = useSettings();
  if (!link) return null;
  const status = linkStatus(link);
  if (!status.ok) return <Alert severity={status.severity} variant="outlined">{status.message}</Alert>;
  return (
    <Stack direction="row" sx={{ alignItems: 'center', gap: 1.5, flexWrap: 'wrap' }}>
      <Chip color="success" variant="outlined" label={`Heatsink connected · ${link.width} × ${link.height}`} />
      <Muted>{link.frames} frames sent</Muted>
      <Box sx={{ flex: 1 }} />
      <LabeledSwitch body2 label="Show on heatsink" checked={settings.lcd.drive} onChange={(drive) => updateLcd({ drive })} />
    </Stack>
  );
}
