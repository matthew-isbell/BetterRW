// The tile editor for the heatsink screen: an overlay on the preview to pick a tile, and the Screen panel's
// sections for the grid shape, the time bar, and what each tile shows.
import { Box, Button, ButtonBase, ListSubheader, MenuItem, Select, Stack, TextField, Typography } from '@mui/material';
import { alpha } from '@mui/material/styles';
import AddRounded from '@mui/icons-material/AddRounded';
import ChevronLeftRounded from '@mui/icons-material/ChevronLeftRounded';
import ChevronRightRounded from '@mui/icons-material/ChevronRightRounded';
import DeleteOutlineRounded from '@mui/icons-material/DeleteOutlineRounded';
import { WIDGETS, TEMPLATES, BASE_W, BASE_H, isReading, makeTile, tileName, tileLabel, tileRects, tileCount, defaultLayout } from '../../model/lcd.js';
import { METRICS } from '../../model/metrics.js';
import { colors, hairline } from '../../theme.js';
import { Choice, Field, LabeledSwitch, LabelRow, Section, TipButton, Muted } from '../common/ui.jsx';
import Swatches from './Swatches.jsx';
import { confirm } from '../../utils/alerts.js';

const pctOf = (v, of) => `${(v / of) * 100}%`;

// Sits over the preview: click a tile to edit it. Empty tiles show a "+".
export function TileOverlay({ layout, selected, onSelect }) {
  return (
    <Box sx={{ position: 'absolute', inset: 0, borderRadius: 2 }}>
      {tileRects(layout).map((r, i) => {
        const tile = layout.tiles[i];
        const sel = i === selected;
        return (
          <ButtonBase key={i} aria-label={`Tile ${i + 1}: ${tileName(tile)}`} aria-pressed={sel} onClick={() => onSelect(i)}
            sx={{
              position: 'absolute', left: pctOf(r.x, BASE_W), top: pctOf(r.y, BASE_H), width: pctOf(r.w, BASE_W), height: pctOf(r.h, BASE_H),
              borderRadius: '6px',
              outline: sel ? `2px solid ${colors.accent}` : tile ? 'none' : '1px dashed rgba(255,255,255,0.25)',
              outlineOffset: sel ? 1 : 0,
              '&:hover': { outline: sel ? undefined : '1px solid rgba(255,255,255,0.4)' },
            }}>
            {!tile && <AddRounded sx={{ color: 'rgba(255,255,255,0.45)' }} />}
          </ButtonBase>
        );
      })}
    </Box>
  );
}

// A small drawing of a grid shape, for the shape picker.
function TemplateIcon({ id }) {
  return (
    <Box sx={{ position: 'relative', width: 22, height: 16 }}>
      {TEMPLATES[id].cells.map(([x, y, w, h], i) => (
        <Box key={i} sx={{
          position: 'absolute', left: `${x * 100}%`, top: `${y * 100}%`, width: `${w * 100}%`, height: `${h * 100}%`,
          p: '1px', boxSizing: 'border-box',
        }}>
          <Box sx={{ width: 1, height: 1, borderRadius: '2px', bgcolor: 'currentColor' }} />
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
    <>
      <Field label={`Tile ${index + 1} shows`}>
        <Select value={contentOf(tile)} onChange={(e) => setContent(e.target.value)} sx={{ width: 1, bgcolor: colors.surface }}>
          {Object.entries(CONTENT).flatMap(([group, items]) => [
            <ListSubheader key={group}>{group}</ListSubheader>,
            ...items.map((c) => <MenuItem key={c.value} value={c.value}>{c.label}</MenuItem>),
          ])}
        </Select>
      </Field>
      {tile && isReading(tile.type) && (
        <Field label="Style">
          <Choice fullWidth value={tile.type} options={STYLE_OPTIONS} onChange={(type) => patch({ type })} />
        </Field>
      )}
      {tile?.type === 'text' && (
        <Field label="Text">
          <TextField value={tile.text} onChange={(e) => patch({ text: e.target.value })} sx={{ width: 1, bgcolor: colors.surface }} />
        </Field>
      )}
      {tile?.type === 'clock' && (
        <Field label="Show">
          <LabeledSwitch size="small" label="Date" checked={tile.date} onChange={(date) => patch({ date })} />
          <LabeledSwitch size="small" label="Seconds" checked={tile.seconds} onChange={(seconds) => patch({ seconds })} />
        </Field>
      )}
      {tile && <Field label="Colour"><Swatches allowAccent size={18} value={tile.color} onChange={(color) => patch({ color })} /></Field>}
      <Stack direction="row" sx={{ gap: 0.5, alignItems: 'center', mt: 0.5 }}>
        <TipButton title="Swap with the tile before" size="small" disabled={index === 0} onClick={() => onMove(-1)}>
          <ChevronLeftRounded fontSize="small" />
        </TipButton>
        <TipButton title="Swap with the tile after" size="small" disabled={index >= count - 1} onClick={() => onMove(1)}>
          <ChevronRightRounded fontSize="small" />
        </TipButton>
        <Box sx={{ flex: 1 }} />
        {tile && <Button size="small" color="inherit" sx={{ color: 'text.secondary' }} startIcon={<DeleteOutlineRounded />} onClick={() => onChange(null)}>Clear tile</Button>}
      </Stack>
    </>
  );
}

// One row of the tile list: its number, what it holds, and how it shows it.
function TileRow({ index, tile, selected, onClick }) {
  const { name, kind } = tileLabel(tile);
  return (
    <ButtonBase aria-pressed={selected} onClick={onClick}
      sx={{
        display: 'flex', width: 1, justifyContent: 'flex-start', textAlign: 'left', gap: 1.5, px: 1.5, py: 1.1, borderTop: hairline,
        '&:first-of-type': { borderTop: 'none' },
        bgcolor: selected ? alpha(colors.accent, 0.07) : 'transparent',
        '&:hover': { bgcolor: selected ? alpha(colors.accent, 0.07) : 'rgba(255,255,255,0.03)' },
        // The selected row's marker: short and set in from the edge, so the list's rounded corners don't cut it.
        '&::before': selected ? {
          content: '""', position: 'absolute', left: 4, top: 0, bottom: 0, my: 'auto', height: 16, width: 3, borderRadius: 2, bgcolor: colors.accent,
        } : undefined,
      }}>
      <Box sx={{
        width: 20, height: 20, borderRadius: '5px', display: 'grid', placeItems: 'center', flexShrink: 0, fontSize: 11, fontWeight: 600,
        bgcolor: selected ? colors.accent : colors.raised, color: selected ? colors.bg : 'text.secondary',
      }}>{index + 1}</Box>
      <Typography variant="body2" noWrap sx={{ flex: 1, color: tile ? 'text.primary' : 'text.secondary' }}>{name}</Typography>
      {kind && <Muted>{kind}</Muted>}
    </ButtonBase>
  );
}

// The Layout section (grid shape, time bar, and `children`: more rows for it) and the Tiles section (the list, and
// the selected tile's settings).
// A tile is always selected, so the settings beside the list always belong to one; the page keeps the selection
// within the layout when it shrinks.
export function TileSections({ layout, selected, onSelect, onChange, labelWidth, children }) {
  const count = tileCount(layout);
  const setTiles = (tiles) => onChange({ ...layout, tiles });

  const reset = async () => {
    if (!(await confirm({ title: 'Reset the layout?', text: 'The screen goes back to the standard four tiles.', confirmText: 'Reset' }))) return;
    onChange(defaultLayout());
    onSelect(0);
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
    <>
      <Section>
        <LabelRow label="Layout" width={labelWidth}>
          <Choice value={layout.template} options={TEMPLATE_OPTIONS} onChange={(template) => onChange({ ...layout, template })} />
        </LabelRow>
        <LabelRow label="Time bar" width={labelWidth}>
          <LabeledSwitch size="small" body2 muted label="Time and date across the top" checked={layout.header}
            onChange={(header) => onChange({ ...layout, header })} sx={{ mr: 0 }} />
        </LabelRow>
        {children}
      </Section>

      <Section label="Tiles" action={<Button size="small" onClick={reset}>Reset layout</Button>}>
        {/* The list and the picked tile's settings side by side, stacking when narrow. */}
        <Box sx={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(230px, 1fr))', gap: 2, alignItems: 'start' }}>
          <Box sx={{ border: hairline, borderRadius: 2.5, overflow: 'hidden' }}>
            {Array.from({ length: count }, (_, i) => (
              <TileRow key={i} index={i} tile={layout.tiles[i]} selected={i === selected} onClick={() => onSelect(i)} />
            ))}
          </Box>
          <Box sx={{ p: 1.75, borderRadius: 2.5, bgcolor: colors.raised }}>
            <TileSettings tile={layout.tiles[selected]} index={selected} count={count} onMove={move}
              onChange={(t) => setTiles(layout.tiles.map((x, i) => (i === selected ? t : x)))} />
          </Box>
        </Box>
      </Section>
    </>
  );
}
