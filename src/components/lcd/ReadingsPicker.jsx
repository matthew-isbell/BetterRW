// Picks up to MAX_READINGS readings, in the order they're ticked, for the line along the bottom of the Image and
// Clock screens. None leaves the line off.
import { Checkbox, ListItemText, MenuItem, Select } from '@mui/material';
import { METRICS } from '../../model/metrics.js';
import { MAX_READINGS } from '../../model/lcd.js';
import { colors } from '../../theme.js';

export default function ReadingsPicker({ value, onChange }) {
  return (
    <Select multiple displayEmpty value={value} onChange={(e) => onChange(e.target.value.slice(0, MAX_READINGS))}
      renderValue={(keys) => (keys.length ? keys.map((k) => METRICS[k].label).join(', ') : 'None')}
      inputProps={{ 'aria-label': 'Readings' }} sx={{ width: 1, maxWidth: 360, bgcolor: colors.surface }}>
      {Object.entries(METRICS).map(([k, m]) => {
        const on = value.includes(k);
        return (
          <MenuItem key={k} value={k} disabled={!on && value.length >= MAX_READINGS}>
            <Checkbox size="small" checked={on} sx={{ p: 0.5, mr: 1 }} />
            <ListItemText primary={m.label} />
          </MenuItem>
        );
      })}
    </Select>
  );
}
