// Colour dots for the heatsink screen, ending in a custom colour that opens a colour wheel. With `allowAccent`,
// a first dot means "follow the screen's accent colour", and a grey joins the choices.
import { useState } from 'react';
import { ButtonBase, Popover, Stack, Tooltip } from '@mui/material';
import AddRounded from '@mui/icons-material/AddRounded';
import { colors } from '../../theme.js';
import ColorWheel, { HUES } from './ColorWheel.jsx';

const SWATCHES = ['#4dd0e1', '#81c784', '#ffb74d', '#ef5350', '#b39ddb', '#ffffff'];
const GREY = '#9aa0a6';
const RAINBOW = 'conic-gradient(#4dd0e1, #81c784, #ffb74d, #ef5350, #b39ddb, #4dd0e1)';

// A dot. `tip` shows its label on hover; plain colours don't need one.
function Swatch({ label, tip, background, selected, size, onClick, children }) {
  const dot = (
    <ButtonBase aria-label={label} aria-pressed={selected} onClick={onClick}
      sx={{ width: size, height: size, borderRadius: '50%', background, flexShrink: 0, outline: selected ? `2px solid ${colors.text}` : 'none', outlineOffset: 2 }}>
      {children}
    </ButtonBase>
  );
  return tip ? <Tooltip title={label}>{dot}</Tooltip> : dot;
}

export default function Swatches({ value, onChange, size = 20, allowAccent = false }) {
  const [anchor, setAnchor] = useState(null);
  const choices = allowAccent ? [...SWATCHES, GREY] : SWATCHES;
  const custom = value != null && !choices.includes(value.toLowerCase());

  return (
    <Stack direction="row" sx={{ gap: 0.75, alignItems: 'center', flexWrap: 'wrap' }}>
      {allowAccent && (
        <Swatch tip label="Use the accent colour" background={RAINBOW} selected={value == null} size={size} onClick={() => onChange(null)} />
      )}
      {choices.map((c) => <Swatch key={c} label={`Colour ${c}`} background={c} selected={value === c} size={size} onClick={() => onChange(c)} />)}

      {/* A custom colour shows itself, ringed by the wheel's colours; otherwise the dot is the wheel with a "+". */}
      <Swatch tip label={custom ? `Custom colour ${value}` : 'Pick any colour'} selected={custom} size={size}
        background={custom ? `radial-gradient(circle, ${value} 52%, transparent 54%), ${HUES}` : HUES}
        onClick={(e) => setAnchor(e.currentTarget)}>
        {!custom && <AddRounded sx={{ fontSize: size * 0.75, color: '#fff', filter: 'drop-shadow(0 0 2px rgba(0,0,0,0.8))' }} />}
      </Swatch>
      <Popover open={!!anchor} anchorEl={anchor} onClose={() => setAnchor(null)}
        anchorOrigin={{ vertical: 'bottom', horizontal: 'center' }} transformOrigin={{ vertical: 'top', horizontal: 'center' }}
        slotProps={{ paper: { sx: { p: 2, mt: 1, bgcolor: colors.raised } } }}>
        {/* Starts from the colour in use, so the wheel opens where the screen is now. */}
        <ColorWheel value={value ?? colors.accent} onChange={onChange} />
      </Popover>
    </Stack>
  );
}
