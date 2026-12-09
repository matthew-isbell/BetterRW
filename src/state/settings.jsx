import { createContext, useContext, useEffect, useMemo, useRef, useState, useCallback } from 'react';
import { SCREEN_MODES, DEFAULT_READINGS, defaultLayout, validLayout, validReadings } from '../model/lcd.js';
import { getJson, sendJson } from '../services/api.js';

// Settings live in the engine (%APPDATA%\BetterRW\settings.json), which drives the heatsink screen with no window
// open. This window loads them at start, sends every change back, and keeps a copy in its own storage so the first
// paint doesn't wait. The very first time, the engine has none yet and gets this window's stored copy.
const KEY = 'betterrw.settings.v1';
const SAVE_DELAY = 150;

const DEFAULT_SETTINGS = {
  units: 'C',
  pollMs: 1000,
  alerts: { cpuTemp: 85, gpuTemp: 80, diskFull: 90 },
  lcd: {
    drive: true, rotation: 0, brightness: 80, mode: 'tiles', accent: '#4dd0e1',
    clock24: false, layout: defaultLayout(), image: null, tilesImage: false,
    imageReadings: DEFAULT_READINGS, clockReadings: DEFAULT_READINGS,
  },
};

function normalize(saved) {
  try {
    if (!saved) return DEFAULT_SETTINGS;
    const lcd = { ...DEFAULT_SETTINGS.lcd, ...saved.lcd };
    if (lcd.rotation !== 0 && lcd.rotation !== 180) lcd.rotation = 0; // the panel only flips 0/180
    lcd.layout = validLayout(saved.lcd?.layout);
    // Before the Image screen's readings could be chosen, a switch turned CPU and GPU temperatures on or off.
    const overlayWasOff = saved.lcd?.imageReadings === undefined && saved.lcd?.imageOverlay === false;
    lcd.imageReadings = overlayWasOff ? [] : validReadings(lcd.imageReadings);
    lcd.clockReadings = validReadings(lcd.clockReadings);
    delete lcd.imageOverlay;
    if (!SCREEN_MODES.some((m) => m.id === lcd.mode)) lcd.mode = 'tiles';
    return {
      ...DEFAULT_SETTINGS,
      ...saved,
      alerts: { ...DEFAULT_SETTINGS.alerts, ...saved.alerts },
      lcd,
    };
  } catch {
    return DEFAULT_SETTINGS;
  }
}

function load() {
  try { return normalize(JSON.parse(localStorage.getItem(KEY))); } catch { return DEFAULT_SETTINGS; }
}

// A patch is an object to merge, or a function from the current value to one.
const apply = (patch, current) => (typeof patch === 'function' ? patch(current) : patch);
const save = (settings) => sendJson('/api/settings', settings, 'PUT');

const SettingsContext = createContext(null);

export function SettingsProvider({ children }) {
  const [settings, setSettings] = useState(load);
  const latest = useRef(settings);
  latest.current = settings;
  const synced = useRef(false);  // loaded from the engine (or found it unreachable)
  const fromEngine = useRef(null); // the last settings the engine sent, so they aren't sent straight back

  useEffect(() => {
    let alive = true;
    getJson('/api/settings')
      .then((r) => {
        if (!alive) return;
        synced.current = true;
        if (r.settings) {
          const s = normalize(r.settings);
          fromEngine.current = s;
          setSettings(s);
        } else {
          save(latest.current); // first run: hand the engine this window's settings
        }
      })
      .catch(() => { synced.current = true; }); // engine not answering: keep the local copy
    return () => { alive = false; };
  }, []);

  useEffect(() => {
    try { localStorage.setItem(KEY, JSON.stringify(settings)); } catch { /* storage full: images too large */ }
    if (!synced.current || settings === fromEngine.current) return undefined;
    const t = setTimeout(() => save(settings), SAVE_DELAY);
    return () => clearTimeout(t);
  }, [settings]);

  const update = useCallback((patch) => setSettings((s) => ({ ...s, ...apply(patch, s) })), []);
  // Changes one section (lcd, alerts): `patch` is merged into it, or a function of it.
  const updateIn = useCallback((key, patch) => setSettings((s) => ({ ...s, [key]: { ...s[key], ...apply(patch, s[key]) } })), []);
  const updateLcd = useCallback((patch) => updateIn('lcd', patch), [updateIn]);
  const reset = useCallback(() => setSettings(DEFAULT_SETTINGS), []);

  const value = useMemo(() => ({ settings, update, updateIn, updateLcd, reset }), [settings, update, updateIn, updateLcd, reset]);
  return <SettingsContext.Provider value={value}>{children}</SettingsContext.Provider>;
}

export const useSettings = () => useContext(SettingsContext);
