import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { ThemeProvider, CssBaseline } from '@mui/material';
import theme from './theme.js';
import { SettingsProvider } from './state/settings.jsx';
import { TelemetryProvider } from './state/telemetry.jsx';
import App from './App.jsx';

createRoot(document.getElementById('root')).render(
  <StrictMode>
    <ThemeProvider theme={theme}>
      <CssBaseline />
      <SettingsProvider>
        <TelemetryProvider>
          <App />
        </TelemetryProvider>
      </SettingsProvider>
    </ThemeProvider>
  </StrictMode>,
);
