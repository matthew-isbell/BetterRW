import {
  Box, Card, FormControlLabel, IconButton, InputAdornment, Stack, Switch, TextField, ToggleButton, ToggleButtonGroup, Tooltip, Typography,
} from '@mui/material';
import { colors, hairline } from '../../theme.js';

export const tabular = { fontVariantNumeric: 'tabular-nums' };

// Secondary text. The colour goes through sx: Typography's `color` prop doesn't take palette paths in MUI 9.
export function Muted({ variant = 'caption', sx, ...props }) {
  return <Typography variant={variant} {...props} sx={{ color: 'text.secondary', ...sx }} />;
}

function SectionLabel({ sx, ...props }) {
  return <Typography variant="overline" {...props} sx={{ color: 'text.secondary', ...sx }} />;
}

// A card: its title (and `subtitle` under it) in a header with a line under it, `action` at the header's right,
// and the content below. The content is a container named "panel", so what's in it can fit itself to the card's
// width rather than the window's.
export function Panel({ title, subtitle, action, children, sx }) {
  return (
    <Card sx={{ minWidth: 0, display: 'flex', flexDirection: 'column', ...sx }}>
      <Stack direction="row" sx={{ alignItems: 'center', justifyContent: 'space-between', flexWrap: 'wrap', gap: 1.5, px: 2.25, py: 1.25, minHeight: 60, borderBottom: hairline }}>
        <Box sx={{ flex: '1 1 auto', minWidth: 0 }}>
          <Typography variant="subtitle2" component="div" sx={{ fontWeight: 600 }}>{title}</Typography>
          {subtitle}
        </Box>
        {action}
      </Stack>
      <Box sx={{ px: 2.25, py: 2, flex: 1, display: 'flex', flexDirection: 'column', container: 'panel / inline-size' }}>{children}</Box>
    </Card>
  );
}
export function PageGrid({ cols = 'repeat(auto-fit, minmax(260px, 1fr))', children, sx }) {
  return <Box sx={{ display: 'grid', gridTemplateColumns: cols, gap: 2, ...sx }}>{children}</Box>;
}

// A setting: its name and hint on the left, the control on the right (stacked on narrow screens).
export function SettingRow({ label, hint, children }) {
  return (
    <Stack direction={{ xs: 'column', sm: 'row' }} sx={{ gap: { xs: 1, sm: 3 }, alignItems: { sm: 'center' }, py: 1.5 }}>
      <Box sx={{ flex: 1 }}>
        <Typography variant="body2" sx={{ fontWeight: 600 }}>{label}</Typography>
        {hint && <Muted>{hint}</Muted>}
      </Box>
      <Box sx={{ flexShrink: 0 }}>{children}</Box>
    </Stack>
  );
}

// How narrow a panel's content gets before LabelRow puts names above their controls.
const STACK_BELOW = 460;

// A name on the left and something beside it: a control at `width`, or pushed to the far right without one.
// With `width`, in a narrow panel the name moves above the control instead of squeezing it.
export function LabelRow({ label, width, children }) {
  if (width) {
    return (
      <Box sx={{
        display: 'grid', gridTemplateColumns: `${width}px minmax(0, 1fr)`, alignItems: 'center', columnGap: 2, minHeight: 40,
        [`@container panel (max-width: ${STACK_BELOW}px)`]: { gridTemplateColumns: 'minmax(0, 1fr)', rowGap: 0.75, py: 0.75 },
      }}>
        <Typography variant="body2">{label}</Typography>
        <Stack direction="row" sx={{ alignItems: 'center', gap: 1.5, minWidth: 0, flexWrap: 'wrap' }}>{children}</Stack>
      </Box>
    );
  }
  return (
    <Stack direction="row" sx={{ alignItems: 'center', gap: 2, minHeight: 40 }}>
      <Typography variant="body2" sx={{ flex: 1 }}>{label}</Typography>
      {children}
    </Stack>
  );
}

// A small label above a row of controls.
export function Field({ label, children }) {
  return (
    <Box sx={{ mb: 1.5 }}>
      <Muted sx={{ display: 'block', mb: 0.5 }}>{label}</Muted>
      <Stack direction="row" sx={{ alignItems: 'center', gap: 1, flexWrap: 'wrap' }}>{children}</Stack>
    </Box>
  );
}

// A thin bar filled to `value` percent.
export function Bar({ value, color }) {
  return (
    <Box sx={{ height: 4, borderRadius: 2, bgcolor: colors.track, overflow: 'hidden' }}>
      <Box sx={{ height: 1, width: `${Math.max(0, Math.min(100, value))}%`, bgcolor: color, borderRadius: 2 }} />
    </Box>
  );
}

export function Dot({ color, size = 8, sx, ...props }) {
  return <Box {...props} sx={{ width: size, height: size, borderRadius: '50%', bgcolor: color, flexShrink: 0, ...sx }} />;
}

// A part of a panel, with a line between it and the one before. `label` and `action` head it.
export function Section({ label, action, children }) {
  return (
    <Box sx={{ py: 1.75, borderTop: hairline, '&:first-of-type': { borderTop: 'none', pt: 0 }, '&:last-of-type': { pb: 0 } }}>
      {(label || action) && (
        <Stack direction="row" sx={{ alignItems: 'center', justifyContent: 'space-between', mb: 1, minHeight: 28 }}>
          <SectionLabel>{label}</SectionLabel>
          {action}
        </Stack>
      )}
      {children}
    </Box>
  );
}

// A segmented control (styled in the theme) for picking one of `options` ({ value, label, tip?, aria? }).
// `fullWidth` gives every option the same width.
export function Choice({ value, onChange, options, fullWidth, sx }) {
  return (
    <ToggleButtonGroup value={value} onChange={(_, v) => v != null && onChange(v)} fullWidth={fullWidth} sx={sx}>
      {options.map((o) => {
        const button = <ToggleButton key={o.value} value={o.value} aria-label={o.aria}>{o.label}</ToggleButton>;
        return o.tip ? <Tooltip key={o.value} title={o.tip}>{button}</Tooltip> : button;
      })}
    </ToggleButtonGroup>
  );
}

// A switch with its label: after it, or before it with `labelPlacement="start"`. `body2` makes the label smaller,
// `muted` greys it.
export function LabeledSwitch({ label, checked, onChange, size, body2, muted, labelPlacement, sx }) {
  return (
    <FormControlLabel sx={sx} label={label} labelPlacement={labelPlacement}
      slotProps={{ typography: { variant: body2 ? 'body2' : 'body1', sx: muted ? { color: 'text.secondary' } : undefined } }}
      control={<Switch size={size} checked={!!checked} onChange={(e) => onChange(e.target.checked)} />} />
  );
}

// A number box with its unit inside. onChange gets a number kept within min/max.
export function NumberField({ value, onChange, unit, width, min = -Infinity, max = Infinity, ...props }) {
  return (
    <TextField
      type="number" value={value} onChange={(e) => onChange(Math.min(max, Math.max(min, Number(e.target.value))))} sx={{ width }}
      slotProps={{ input: unit ? { endAdornment: <InputAdornment position="end">{unit}</InputAdornment> } : undefined }}
      {...props}
    />
  );
}

// An icon button with a tooltip, labelled by it for screen readers.
export function TipButton({ title, children, ...props }) {
  const button = <IconButton aria-label={title} {...props}>{children}</IconButton>;
  // A disabled button gets no pointer events, so its tooltip needs a wrapper to listen on.
  return <Tooltip title={title}>{'disabled' in props ? <span>{button}</span> : button}</Tooltip>;
}
