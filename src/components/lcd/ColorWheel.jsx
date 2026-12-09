// A colour wheel for any colour beyond the swatches: hue around the ring, saturation from the centre out,
// brightness on a slider under it, and the hex code to type or paste.
import { useRef, useState } from 'react';
import { Box, Slider, Stack, TextField } from '@mui/material';
import { colors } from '../../theme.js';

const HEX = /^#[0-9a-f]{6}$/i;

function hexToHsv(hex) {
  if (!HEX.test(hex ?? '')) return { h: 0, s: 0, v: 1 };
  const [r, g, b] = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255);
  const max = Math.max(r, g, b);
  const d = max - Math.min(r, g, b);
  let h = 0;
  if (d) h = max === r ? ((g - b) / d) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
  return { h: (h * 60 + 360) % 360, s: max ? d / max : 0, v: max };
}

function hsvToHex({ h, s, v }) {
  const f = (n) => {
    const k = (n + h / 60) % 6;
    return Math.round((v - v * s * Math.max(0, Math.min(k, 4 - k, 1))) * 255);
  };
  return `#${[f(5), f(3), f(1)].map((x) => x.toString(16).padStart(2, '0')).join('')}`;
}

// Every hue, clockwise from red on the right (the angle the pointer is read at). Swatches' wheel dot uses it too.
export const HUES = 'conic-gradient(from 90deg, #f00, #ff0, #0f0, #0ff, #00f, #f0f, #f00)';

export default function ColorWheel({ value, onChange, size = 184 }) {
  // Kept here as hue/saturation/brightness, so turning brightness down to black doesn't forget the hue.
  const [hsv, setHsv] = useState(() => hexToHsv(value));
  const [text, setText] = useState(() => hsvToHex(hexToHsv(value))); // the hex box, which can be half typed
  const wheel = useRef(null);
  const hex = hsvToHex(hsv);

  const pick = (next) => {
    const nextHex = hsvToHex(next);
    setHsv(next);
    setText(nextHex);
    onChange(nextHex);
  };

  const fromPointer = (e) => {
    const box = wheel.current.getBoundingClientRect();
    const dx = e.clientX - (box.left + box.width / 2);
    const dy = e.clientY - (box.top + box.height / 2);
    const h = ((Math.atan2(dy, dx) * 180) / Math.PI + 360) % 360;
    const s = Math.min(1, Math.hypot(dx, dy) / (box.width / 2));
    // Picking on the wheel at zero brightness would show nothing happening, so it brings brightness back.
    pick({ h, s, v: hsv.v < 0.15 ? 1 : hsv.v });
  };

  const r = size / 2;
  const angle = (hsv.h * Math.PI) / 180;
  const knob = { x: r + Math.cos(angle) * hsv.s * r, y: r + Math.sin(angle) * hsv.s * r };

  return (
    <Stack sx={{ gap: 1.75, width: size }}>
      <Box ref={wheel} role="slider" aria-label="Colour wheel" aria-valuetext={hex}
        onPointerDown={(e) => { e.currentTarget.setPointerCapture(e.pointerId); fromPointer(e); }}
        onPointerMove={(e) => e.buttons && fromPointer(e)}
        sx={{
          position: 'relative', width: size, height: size, borderRadius: '50%', cursor: 'crosshair', touchAction: 'none',
          background: `radial-gradient(circle closest-side, #fff, rgba(255,255,255,0)), ${HUES}`,
        }}>
        {/* Darkens the wheel to the chosen brightness. */}
        <Box sx={{ position: 'absolute', inset: 0, borderRadius: '50%', bgcolor: '#000', opacity: 1 - hsv.v, pointerEvents: 'none' }} />
        <Box sx={{
          position: 'absolute', left: knob.x - 8, top: knob.y - 8, width: 16, height: 16, borderRadius: '50%', pointerEvents: 'none',
          bgcolor: hex, border: '2px solid #fff', boxShadow: '0 0 0 1px rgba(0,0,0,0.5), 0 1px 4px rgba(0,0,0,0.5)',
        }} />
      </Box>

      <Slider value={Math.round(hsv.v * 100)} min={0} max={100} onChange={(_, v) => pick({ ...hsv, v: v / 100 })}
        slotProps={{ input: { 'aria-label': 'Brightness of the colour' } }}
        sx={{
          mx: 0.75, width: 'auto', height: 8,
          '& .MuiSlider-rail': { opacity: 1, background: `linear-gradient(90deg, #000, ${hsvToHex({ ...hsv, v: 1 })})` },
          '& .MuiSlider-track': { display: 'none' },
          '& .MuiSlider-thumb': { width: 16, height: 16, bgcolor: hex, border: '2px solid #fff' },
        }} />

      <Stack direction="row" sx={{ gap: 1, alignItems: 'center' }}>
        <Box sx={{ width: 32, height: 32, borderRadius: 1.5, bgcolor: hex, border: `1px solid ${colors.border}`, flexShrink: 0 }} />
        <TextField value={text} size="small" slotProps={{ htmlInput: { 'aria-label': 'Hex colour code', spellCheck: false, maxLength: 7 } }}
          onChange={(e) => {
            const t = e.target.value.trim();
            setText(t);
            const full = (t.startsWith('#') ? t : `#${t}`).toLowerCase();
            if (!HEX.test(full)) return;
            setHsv(hexToHsv(full));
            onChange(full);
          }}
          sx={{ flex: 1, '& input': { fontFamily: 'Consolas, "Cascadia Mono", monospace', textTransform: 'lowercase' } }} />
      </Stack>
    </Stack>
  );
}
