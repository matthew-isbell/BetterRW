import { useEffect, useState } from 'react';
import { Box } from '@mui/material';
import { BASE_W, BASE_H } from '../../model/lcd.js';

// The heatsink screen as it is right now: the engine's own frames, streamed live (the same pictures it sends
// to the panel). The panel dims with its backlight, so the preview shows brightness by darkening.
// Children are laid over the picture, in the same box.
export default function LcdPreview({ view, maxWidth = 360, children }) {
  // Reconnect if the stream drops (betterRW restarting): a fresh URL makes the <img> ask again.
  const [attempt, setAttempt] = useState(0);
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    if (!failed) return undefined;
    const t = setTimeout(() => { setFailed(false); setAttempt((n) => n + 1); }, 3000);
    return () => clearTimeout(t);
  }, [failed]);

  const brightness = view.mode === 'off' ? 0 : view.brightness;
  return (
    <Box sx={{ width: '100%', maxWidth, mx: 'auto' }}>
      <Box sx={{
        position: 'relative', width: '100%', aspectRatio: `${BASE_W} / ${BASE_H}`,
        borderRadius: 2, bgcolor: '#000', outline: '6px solid #1f2328', overflow: 'hidden',
      }}>
        {!failed && (
          <img src={`/api/lcd/stream?n=${attempt}`} alt="" onError={() => setFailed(true)} draggable={false}
            style={{ position: 'absolute', inset: 0, width: '100%', height: '100%', borderRadius: 8, display: 'block' }} />
        )}
        {brightness < 100 && (
          <Box sx={{ position: 'absolute', inset: 0, borderRadius: 2, pointerEvents: 'none', bgcolor: `rgba(0,0,0,${(1 - brightness / 100) * 0.85})` }} />
        )}
        {children}
      </Box>
    </Box>
  );
}
