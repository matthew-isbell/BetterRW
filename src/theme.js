import { createTheme, alpha } from '@mui/material/styles';

// One accent, quiet surfaces, hairline borders. Change the look here.
export const colors = {
  bg: '#0d0f12',
  surface: '#14171b',
  raised: '#1a1e23',
  selected: '#2a3037', // the picked option of a segmented control
  border: 'rgba(255,255,255,0.07)',
  text: '#e8eaed',
  muted: '#8b929b',
  accent: '#4dd0e1',
  cpu: '#4dd0e1',
  gpu: '#b39ddb',
  down: '#64b5f6',
  up: '#ffb74d',
  ok: '#81c784',
  warn: '#ffb74d',
  hot: '#ef5350',
  track: 'rgba(255,255,255,0.06)', // the empty part of a bar
};

export const hairline = `1px solid ${colors.border}`;

// The window's top bar, which pages that keep something in view (the LCD preview) stay below.
export const TOP_BAR_H = 52;

const theme = createTheme({
  palette: {
    mode: 'dark',
    primary: { main: colors.accent },
    secondary: { main: colors.gpu },
    success: { main: colors.ok },
    warning: { main: colors.warn },
    error: { main: colors.hot },
    background: { default: colors.bg, paper: colors.surface },
    text: { primary: colors.text, secondary: colors.muted },
    divider: colors.border,
  },
  shape: { borderRadius: 10 },
  typography: {
    fontFamily: '"Inter", "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif',
    h5: { fontWeight: 600, letterSpacing: '-0.01em' },
    h6: { fontWeight: 600, fontSize: '0.95rem' },
    overline: { fontSize: '0.68rem', letterSpacing: '0.08em', fontWeight: 600, lineHeight: 1.6 },
    button: { textTransform: 'none', fontWeight: 600 },
  },
  components: {
    MuiPaper: {
      defaultProps: { elevation: 0 },
      styleOverrides: { root: { backgroundImage: 'none', border: hairline } },
    },
    MuiCard: { defaultProps: { variant: 'outlined' } },
    MuiAppBar: { styleOverrides: { root: { border: 'none' } } },
    MuiDrawer: { styleOverrides: { paper: { border: 'none', borderRight: hairline, backgroundColor: colors.bg } } },
    MuiListItemButton: {
      styleOverrides: {
        root: {
          borderRadius: 8,
          margin: '2px 8px',
          '&.Mui-selected': { backgroundColor: alpha(colors.accent, 0.12), color: colors.accent },
          '&.Mui-selected .MuiListItemIcon-root': { color: colors.accent },
        },
      },
    },
    MuiListItemIcon: { styleOverrides: { root: { minWidth: 36, color: colors.muted } } },
    // Keyboard focus shows as an accent ring on everything clickable.
    MuiButtonBase: { styleOverrides: { root: { '&.Mui-focusVisible': { outline: `2px solid ${colors.accent}`, outlineOffset: 2 } } } },
    // Toggle buttons come as a segmented control: options in a sunken track, the picked one raised.
    MuiToggleButton: { styleOverrides: { root: { textTransform: 'none', fontWeight: 600 } } },
    MuiToggleButtonGroup: {
      defaultProps: { size: 'small', exclusive: true },
      styleOverrides: {
        root: {
          padding: 3, gap: 2, flexWrap: 'wrap', maxWidth: '100%', backgroundColor: colors.raised, border: hairline, borderRadius: 9,
          '& .MuiToggleButtonGroup-grouped.MuiToggleButton-root': {
            border: 'none', borderRadius: 6, margin: 0, padding: '4px 12px', color: colors.muted, whiteSpace: 'nowrap',
            // Equal shares of one line; options only wrap when they can't fit.
            '&.MuiToggleButton-fullWidth': { flex: '1 1 0', width: 'auto' },
            '&:hover': { backgroundColor: 'rgba(255,255,255,0.04)' },
            '&.Mui-selected, &.Mui-selected:hover': { backgroundColor: colors.selected, color: colors.text, boxShadow: '0 1px 2px rgba(0,0,0,0.4)' },
          },
        },
      },
    },
    MuiTextField: { defaultProps: { size: 'small' } },
    MuiSelect: { defaultProps: { size: 'small' } },
    MuiChip: { defaultProps: { size: 'small' }, styleOverrides: { root: { fontWeight: 600 } } },
    MuiTooltip: { defaultProps: { arrow: true } },
  },
});

export default theme;
