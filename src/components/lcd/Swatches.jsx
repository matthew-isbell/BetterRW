// Colour dots for the heatsink screen. With `allowAccent`, a first dot means "follow the screen's accent colour",
// and a grey joins the choices.
import { Box, Stack, Tooltip } from '@mui/material';
import { colors } from '../../theme.js';

const SWATCHES = ['#4dd0e1', '#81c784', '#ffb74d', '#ef5350', '#b39ddb', '#ffffff'];
const GREY = '#9aa0a6';
const ACCENT_DOT = 'conic-gradient(#4dd0e1, #81c784, #ffb74d, #ef5350, #b39ddb, #4dd0e1)';

function Swatch({ label, background, selected, size, onClick }) {
  return (
    <Box role="button" aria-label={label} onClick={onClick}
      sx={{ width: size, height: size, borderRadius: '50%', cursor: 'pointer', background,
        outline: selected ? `2px solid ${colors.text}` : 'none', outlineOffset: 2 }} />
  );
}

export default function Swatches({ value, onChange, size = 20, allowAccent = false }) {
  const choices = allowAccent ? [...SWATCHES, GREY] : SWATCHES;
  return (
    <Stack direction="row" sx={{ gap: 0.75, alignItems: 'center', flexWrap: 'wrap' }}>
      {allowAccent && (
        <Tooltip title="Follows the accent colour set below">
          {/* The tooltip needs an element to hold on to. */}
          <Box sx={{ display: 'flex' }}>
            <Swatch label="Use accent colour" background={ACCENT_DOT} selected={value == null} size={size} onClick={() => onChange(null)} />
          </Box>
        </Tooltip>
      )}
      {choices.map((c) => <Swatch key={c} label={`Colour ${c}`} background={c} selected={value === c} size={size} onClick={() => onChange(c)} />)}
    </Stack>
  );
}
