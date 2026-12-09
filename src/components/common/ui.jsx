import {
  Box, Card, FormControlLabel, IconButton, InputAdornment, Stack, Switch, TextField, ToggleButton, ToggleButtonGroup, Tooltip, Typography,
} from '@mui/material';
import { colors } from '../../theme.js';

export const tabular = { fontVariantNumeric: 'tabular-nums' };

export function Muted({ variant = 'caption', ...props }) {
  return <Typography variant={variant} color="text.secondary" {...props} />;
}

export function SectionLabel(props) {
  return <Typography variant="overline" color="text.secondary" {...props} />;
}

export function Panel({ title, action, children, sx }) {
  return (
    <Card sx={{ p: 2, minWidth: 0, display: 'flex', flexDirection: 'column', ...sx }}>
      {(title || action) && (
        <Stack direction="row" sx={{ alignItems: 'center', justifyContent: 'space-between', mb: 1.5, minHeight: 28 }}>
          <SectionLabel>{title}</SectionLabel>
          {action}
        </Stack>
      )}
      {children}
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

// A name on the left and something beside it: a control at `width`, or pushed to the far right without one.
export function LabelRow({ label, width, children }) {
  return (
    <Stack direction="row" sx={{ alignItems: 'center', gap: 2, minHeight: 40 }}>
      <Typography variant="body2" sx={width ? { width, flexShrink: 0 } : { flex: 1 }}>{label}</Typography>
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

// A row of toggle buttons for picking one of `options` ({ value, label, tip?, aria? }).
export function Choice({ value, onChange, options, itemSx, sx }) {
  return (
    <ToggleButtonGroup value={value} onChange={(_, v) => v != null && onChange(v)} sx={sx}>
      {options.map((o) => {
        const button = <ToggleButton key={o.value} value={o.value} aria-label={o.aria} sx={itemSx}>{o.label}</ToggleButton>;
        return o.tip ? <Tooltip key={o.value} title={o.tip}>{button}</Tooltip> : button;
      })}
    </ToggleButtonGroup>
  );
}

export function LabeledSwitch({ label, checked, onChange, size, body2, sx }) {
  return (
    <FormControlLabel sx={sx} label={label} slotProps={body2 ? { typography: { variant: 'body2' } } : undefined}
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
