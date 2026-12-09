import { createContext, useContext, useEffect, useState } from 'react';
import { useSettings } from './settings.jsx';
import { every } from '../utils/ticker.js';
import { METRICS } from '../model/metrics.js';
import { getJson } from '../services/api.js';

// How many readings Home's charts show: two minutes at the default refresh rate.
export const HISTORY_POINTS = 120;

const TelemetryContext = createContext(null);

// A history point: every reading, null where it's missing.
const toPoint = (s) => ({ t: s.ts, ...Object.fromEntries(Object.entries(METRICS).map(([k, m]) => [k, m.get(s) ?? null])) });

export function TelemetryProvider({ children }) {
  const { settings } = useSettings();
  const [snap, setSnap] = useState(null);
  const [history, setHistory] = useState([]);
  const [offline, setOffline] = useState(false);

  useEffect(() => {
    let alive = true;
    let failures = 0;
    const tick = async () => {
      let s;
      try {
        s = await getJson('/api/stats');
        failures = 0;
      } catch {
        failures += 1;
        if (alive && failures >= 3) setOffline(true);
        return;
      }
      if (!alive) return;
      setOffline(false);
      setSnap(s);
      setHistory((h) => [...h.slice(-(HISTORY_POINTS - 1)), toPoint(s)]);
    };
    tick();
    const stop = every(settings.pollMs, tick);
    return () => { alive = false; stop(); };
  }, [settings.pollMs]);

  return <TelemetryContext.Provider value={{ snap, history, offline }}>{children}</TelemetryContext.Provider>;
}

export const useTelemetry = () => useContext(TelemetryContext);
