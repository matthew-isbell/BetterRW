// The tile editor for the heatsink screen: an overlay on the preview to pick a tile, and the panel that sets the
// grid shape, the time bar, and what the picked tile shows.
import { Box, Button, ListSubheader, MenuItem, Select, Stack, TextField, Typography } from '@mui/material';
import { alpha } from '@mui/material/styles';
import AddRounded from '@mui/icons-material/AddRounded';
import ChevronLeftRounded from '@mui/icons-material/ChevronLeftRounded';
import ChevronRightRounded from '@mui/icons-material/ChevronRightRounded';
import DeleteOutlineRounded from '@mui/icons-material/DeleteOutlineRounded';
import { WIDGETS, TEMPLATES, BASE_W, BASE_H, isReading, makeTile, tileName, tileRects, defaultLayout } from '../../model/lcd.js';
import { METRICS } from '../../model/metrics.js';
import { colors, hairline } from '../../theme.js';
import { Choice, Field, LabeledSwitch, TipButton, Muted } from '../common/ui.jsx';
import Swatches from './Swatches.jsx';

const pctOf = (v, of) => `${(v / of) * 100}%`;

// Sits over the preview: click a tile to choose what goes in it. Empty tiles show a "+".
export function TileOverlay({ layout, selected, onSelect }) {
  return (
    <Box onClick={() => onSelect(null)} sx={{ position: 'absolute', inset: 0, borderRadius: 2 }}>
      {tileRects(layout).map((r, i) => {
        const tile = layout.tiles[i];
        const sel = i === selected;
        return (
          <Box key={i} role="button" aria-label={`Tile ${i + 1}: ${tileName(tile)}`}
            onClick={(e) => { e.stopPropagation(); onSelect(sel ? null : i); }}
            sx={{
              position: 'absolute', left: pctOf(r.x, BASE_W), top: pctOf(r.y, BASE_H), width: pctOf(r.w, BASE_W), height: pctOf(r.h, BASE_H),
              borderRadius: '6px', cursor: 'pointer', display: 'grid', placeItems: 'center',
              outline: sel ? `2px solid ${colors.accent}` : tile ? 'none' : '1px dashed rgba(255,255,255,0.25)',
              outlineOffset: sel ? 1 : 0,
              '&:hover': { outline: sel ? undefined : '1px solid rgba(255,255,255,0.4)' },
            }}>
            {!tile && <AddRounded sx={{ color: 'rgba(255,255,255,0.45)' }} />}
          </Box>
        );
      })}
    </Box>
  );
}

// A small drawing of a grid shape, for the shape picker.
function TemplateIcon({ id }) {
  return (
    <Box sx={{ position: 'relative', width: 34, height: 25 }}>
      {TEMPLATES[id].cells.map(([x, y, w, h], i) => (
        <Box key={i} sx={{
          position: 'absolute', left: `${x * 100}%`, top: `${y * 100}%`, width: `${w * 100}%`, height: `${h * 100}%`,
          p: '1.5px', boxSizing: 'border-box',
        }}>
          <Box sx={{ width: 1, height: 1, borderRadius: '2px', bgcolor: 'currentColor', opacity: 0.55 }} />
        </Box>
      ))}
    </Box>
  );
}

const TEMPLATE_OPTIONS = Object.entries(TEMPLATES).map(([id, t]) => ({ value: id, label: <TemplateIcon id={id} />, tip: t.label, aria: t.label }));
const STYLE_OPTIONS = ['tile', 'number', 'gauge', 'graph'].map((t) => ({ value: t, label: WIDGETS[t].label, tip: WIDGETS[t].hint }));

// "What goes here": readings by name, then the other kinds of tile.
const CONTENT = {
  Readings: Object.entries(METRICS).map(([k, m]) => ({ value: `m:${k}`, label: m.label })),
  Other: [{ value: 'clock', label: 'Clock' }, { value: 'text', label: 'Text' }, { value: 'empty', label: 'Empty' }],
};
const contentOf = (t) => (!t ? 'empty' : isReading(t.type) ? `m:${t.metric}` : t.type);

// The picked tile's settings: what it shows, its style or text, its colour, and moving it.
function TileSettings({ tile, index, count, onChange, onMove }) {
  const patch = (p) => onChange({ ...tile, ...p });
  const setContent = (value) => {
    if (value === 'empty') return onChange(null);
    if (value.startsWith('m:')) {
      const metric = value.slice(2);
      return onChange(tile && isReading(tile.type) ? { ...tile, metric } : { ...makeTile('tile'), metric });
    }
    return onChange(makeTile(value));
  };

  return (
    <Box sx={{ p: 1.5, borderRadius: 2, border: hairline }}>
      <Field label={`Tile ${index + 1} shows`}>
        <Select value={contentOf(tile)} onChange={(e) => setContent(e.target.value)} sx={{ width: 1, maxWidth: 260 }}>
          {Object.entries(CONTENT).flatMap(([group, items]) => [
            <ListSubheader key={group}>{group}</ListSubheader>,
            ...items.map((c) => <MenuItem key={c.value} value={c.value}>{c.label}</MenuItem>),
          ])}
        </Select>
      </Field>
      {tile && isReading(tile.type) && (
        <Field label="Style">
          <Choice value={tile.type} options={STYLE_OPTIONS} itemSx={{ px: 1.25 }} onChange={(type) => patch({ type })} />
        </Field>
      )}
      {tile?.type === 'text' && (
        <Field label="Text">
          <TextField value={tile.text} onChange={(e) => patch({ text: e.target.value })} sx={{ width: 1, maxWidth: 260 }} />
        </Field>
      )}
      {tile?.type === 'clock' && (
        <Field label="Show">
          <LabeledSwitch size="small" label="Date" checked={tile.date} onChange={(date) => patch({ date })} />
          <LabeledSwitch size="small" label="Seconds" checked={tile.seconds} onChange={(seconds) => patch({ seconds })} />
        </Field>
      )}
      {tile && <Field label="Colour"><Swatches allowAccent size={18} value={tile.color} onChange={(color) => patch({ color })} /></Field>}
      <Stack direction="row" sx={{ gap: 1, alignItems: 'center' }}>
        <TipButton title="Swap with the tile before" size="small" disabled={index === 0} onClick={() => onMove(-1)}>
          <ChevronLeftRounded />
        </TipButton>
        <TipButton title="Swap with the tile after" size="small" disabled={index >= count - 1} onClick={() => onMove(1)}>
          <ChevronRightRounded />
        </TipButton>
        <Box sx={{ flex: 1 }} />
        {tile && <Button size="small" color="error" startIcon={<DeleteOutlineRounded />} onClick={() => onChange(null)}>Empty</Button>}
      </Stack>
    </Box>
  );
}

// Grid shape, time bar, the list of tiles, and the settings for the selected one.
export function TilePanel({ layout, selected, onSelect, onChange }) {
  const count = TEMPLATES[layout.template].cells.length;
  const picked = selected != null && selected < count;
  const setTiles = (tiles) => onChange({ ...layout, tiles });

  const setTemplate = (template) => {
    onChange({ ...layout, template });
    if (selected >= TEMPLATES[template].cells.length) onSelect(null);
  };
  const reset = () => {
    if (!window.confirm('Put the screen back to the standard four tiles?')) return;
    onChange(defaultLayout());
    onSelect(null);
  };
  const move = (dir) => {
    const j = selected + dir;
    if (j < 0 || j >= count) return;
    const tiles = layout.tiles.slice();
    [tiles[selected], tiles[j]] = [tiles[j], tiles[selected]];
    setTiles(tiles);
    onSelect(j);
  };

  return (
    <Box>
      <Stack direction="row" sx={{ alignItems: 'center', gap: 1, flexWrap: 'wrap' }}>
        <Choice value={layout.template} options={TEMPLATE_OPTIONS} sx={{ flexWrap: 'wrap' }} itemSx={{ px: 1, py: 0.75 }} onChange={setTemplate} />
        <Box sx={{ flex: 1 }} />
        <Button size="small" onClick={reset}>Reset</Button>
      </Stack>

      {/* The tile list and the selected tile's settings side by side, stacking when narrow. */}
      <Box sx={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(230px, 1fr))', gap: 2, alignItems: 'start' }}>
        <Box>
          <LabeledSwitch sx={{ mt: 0.5 }} size="small" body2 label="Time bar across the top"
            checked={layout.header} onChange={(header) => onChange({ ...layout, header })} />
          <Stack sx={{ gap: 0.5, mt: 1.5 }}>
            {Array.from({ length: count }, (_, i) => (
              <Stack key={i} direction="row" onClick={() => onSelect(i === selected ? null : i)}
                sx={{
                  alignItems: 'center', gap: 1.25, px: 1.25, py: 0.75, borderRadius: 1.5, cursor: 'pointer',
                  border: `1px solid ${i === selected ? colors.accent : colors.border}`,
                  bgcolor: i === selected ? alpha(colors.accent, 0.06) : 'transparent',
                }}>
                <Muted sx={{ width: 14 }}>{i + 1}</Muted>
                <Typography variant="body2" noWrap sx={{ flex: 1, color: layout.tiles[i] ? 'text.primary' : 'text.secondary' }}>
                  {tileName(layout.tiles[i])}
                </Typography>
              </Stack>
            ))}
          </Stack>
        </Box>

        <Box sx={{ mt: 1 }}>
          {picked ? (
            <TileSettings tile={layout.tiles[selected]} index={selected} count={count} onMove={move}
              onChange={(t) => setTiles(layout.tiles.map((x, i) => (i === selected ? t : x)))} />
          ) : (
            <Box sx={{ p: 2, borderRadius: 2, border: `1px dashed ${colors.border}`, textAlign: 'center' }}>
              <Muted>Click a tile, here or on the preview, to choose what it shows.</Muted>
            </Box>
          )}
        </Box>
      </Box>
    </Box>
  );
}
