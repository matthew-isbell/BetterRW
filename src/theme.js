import { createTheme, alpha } from '@mui/material/styles';

// One accent, quiet surfaces, hairline borders. Change the look here.
export const colors = {
  bg: '#0d0f12',
  surface: '#14171b',
  raised: '#1a1e23',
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
    MuiToggleButton: { styleOverrides: { root: { textTransform: 'none', fontWeight: 600, paddingTop: 4, paddingBottom: 4 } } },
    MuiToggleButtonGroup: { defaultProps: { size: 'small', exclusive: true } },
    MuiTextField: { defaultProps: { size: 'small' } },
    MuiSelect: { defaultProps: { size: 'small' } },
    MuiChip: { defaultProps: { size: 'small' }, styleOverrides: { root: { fontWeight: 600 } } },
    MuiTooltip: { defaultProps: { arrow: true } },
  },
});

export default theme;
