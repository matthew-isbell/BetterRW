// The heatsink screen: a live preview, what the screen shows, and how it looks.
import { useState } from 'react';
import { Box, Slider, Stack } from '@mui/material';
import { useTelemetry } from '../state/telemetry.jsx';
import { TOP_BAR_H } from '../theme.js';
import { useSettings } from '../state/settings.jsx';
import { SCREEN_MODES, lcdView, showsTime, tileCount } from '../model/lcd.js';
import { Panel, PageGrid, Choice, LabeledSwitch, LabelRow, Section, Muted, tabular } from '../components/common/ui.jsx';
import LcdPreview from '../components/lcd/LcdPreview.jsx';
import { LinkAlert, LinkLine } from '../components/lcd/LinkStatus.jsx';
import ScreenAbout from '../components/lcd/ScreenAbout.jsx';
import ImagePicker from '../components/lcd/ImagePicker.jsx';
import ReadingsPicker from '../components/lcd/ReadingsPicker.jsx';
import Swatches from '../components/lcd/Swatches.jsx';
import { TileOverlay, TileSections } from '../components/lcd/TileEditor.jsx';

const MODE_OPTIONS = SCREEN_MODES.map((m) => ({ value: m.id, label: m.label }));
const ORIENTATIONS = [
  { value: 0, label: 'Normal' },
  { value: 180, label: 'Upside down', tip: 'Use it if the screen reads upside down in your case.' },
];
const CLOCKS = [{ value: false, label: '12-hour' }, { value: true, label: '24-hour' }];
const BACKGROUNDS = [{ value: false, label: 'None' }, { value: true, label: 'Picture' }];
const LABEL_W = 110; // the setting names down the left of the Screen panel

export default function Lcd() {
  const { snap } = useTelemetry();
  const { settings, updateLcd } = useSettings();
  const { lcd } = settings;
  const view = lcdView(snap, lcd);
  const [wanted, setSelected] = useState(0);
  // The tile being edited; there always is one. The layout can shrink under it (Settings → Reset everything).
  const selected = Math.min(wanted, tileCount(lcd.layout) - 1);
  const readingsKey = `${lcd.mode}Readings`; // the Image or Clock screen's own list

  return (
    <Stack sx={{ gap: 2 }}>
      <LinkAlert link={snap?.lcd} />
      {/* The preview keeps its own height and stays in view while the settings beside it scroll. */}
      <PageGrid cols={{ xs: '1fr', md: 'minmax(260px, 2fr) minmax(360px, 3fr)' }} sx={{ alignItems: 'start' }}>
        <Panel title="Preview" subtitle={<LinkLine link={snap?.lcd} />} sx={{ position: { md: 'sticky' }, top: { md: TOP_BAR_H + 16 } }}
          action={<LabeledSwitch body2 labelPlacement="start" label="Show on heatsink" checked={lcd.drive} onChange={(drive) => updateLcd({ drive })} sx={{ ml: 0 }} />}>
          <Box sx={{ py: 1 }}>
            <LcdPreview view={view} maxWidth={432}>
              {view.mode === 'tiles' && <TileOverlay layout={lcd.layout} selected={selected} onSelect={setSelected} />}
            </LcdPreview>
          </Box>
        </Panel>

        <Panel title="Screen"
          action={<Choice fullWidth value={lcd.mode} onChange={(mode) => updateLcd({ mode })} options={MODE_OPTIONS} sx={{ flex: '1 1 240px', maxWidth: 320 }} />}>
          {lcd.mode === 'tiles' ? (
            <TileSections layout={lcd.layout} selected={selected} onSelect={setSelected} onChange={(layout) => updateLcd({ layout })} labelWidth={LABEL_W}>
              <LabelRow label="Background" width={LABEL_W}>
                <Choice value={lcd.tilesImage} options={BACKGROUNDS} onChange={(tilesImage) => updateLcd({ tilesImage })} />
                {lcd.tilesImage && <ImagePicker />}
              </LabelRow>
            </TileSections>
          ) : (
            <>
              <Section><ScreenAbout mode={lcd.mode} /></Section>
              {lcd.mode !== 'off' && (
                <Section>
                  {lcd.mode === 'image' && <LabelRow label="Picture" width={LABEL_W}><ImagePicker /></LabelRow>}
                  <LabelRow label="Readings" width={LABEL_W}>
                    <ReadingsPicker value={lcd[readingsKey]} onChange={(list) => updateLcd({ [readingsKey]: list })} />
                  </LabelRow>
                </Section>
              )}
            </>
          )}

          <Section label="Display">
            <LabelRow label="Brightness" width={LABEL_W}>
              <Slider value={lcd.brightness} min={5} max={100} onChange={(_, v) => updateLcd({ brightness: v })} sx={{ flex: 1, maxWidth: 300, mx: 0.75 }}
                slotProps={{ input: { 'aria-label': 'Brightness' } }} />
              <Muted variant="body2" sx={{ width: 40, flexShrink: 0, ...tabular }}>{lcd.brightness}%</Muted>
            </LabelRow>
            <LabelRow label="Orientation" width={LABEL_W}>
              <Choice fullWidth value={lcd.rotation === 180 ? 180 : 0} options={ORIENTATIONS} onChange={(rotation) => updateLcd({ rotation })} sx={{ width: 1, maxWidth: 240 }} />
            </LabelRow>
            {showsTime(lcd) && (
              <LabelRow label="Clock" width={LABEL_W}>
                <Choice fullWidth value={lcd.clock24} options={CLOCKS} onChange={(clock24) => updateLcd({ clock24 })} sx={{ width: 1, maxWidth: 240 }} />
              </LabelRow>
            )}
            <LabelRow label="Accent" width={LABEL_W}>
              <Swatches value={lcd.accent} onChange={(accent) => updateLcd({ accent })} size={18} />
            </LabelRow>
          </Section>
        </Panel>
      </PageGrid>
    </Stack>
  );
}
