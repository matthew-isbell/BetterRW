// The heatsink screen: a live preview, what the screen shows, and how it looks.
import { useState } from 'react';
import { Box, Button, Slider, Stack, Tooltip } from '@mui/material';
import SwapVertRounded from '@mui/icons-material/SwapVertRounded';
import { useTelemetry } from '../state/telemetry.jsx';
import { useSettings } from '../state/settings.jsx';
import { SCREEN_MODES, lcdView } from '../model/lcd.js';
import { Panel, PageGrid, Choice, LabeledSwitch, LabelRow, SectionLabel, Muted } from '../components/common/ui.jsx';
import LcdPreview from '../components/lcd/LcdPreview.jsx';
import LinkStatus from '../components/lcd/LinkStatus.jsx';
import ScreenAbout from '../components/lcd/ScreenAbout.jsx';
import ImagePicker from '../components/lcd/ImagePicker.jsx';
import Swatches from '../components/lcd/Swatches.jsx';
import { TileOverlay, TilePanel } from '../components/lcd/TileEditor.jsx';

const MODE_OPTIONS = SCREEN_MODES.map((m) => ({ value: m.id, label: m.label }));
const LABEL_W = 80; // the Display rows' names

export default function Lcd() {
  const { snap } = useTelemetry();
  const { settings, updateLcd } = useSettings();
  const { lcd } = settings;
  const view = lcdView(snap, lcd);
  const [selected, setSelected] = useState(null);

  return (
    <Stack sx={{ gap: 2 }}>
      <LinkStatus link={snap?.lcd} />
      <PageGrid cols={{ xs: '1fr', md: '470px 1fr' }}>
        <Panel title="Preview" action={snap?.lcd?.connected && <Muted>{snap.lcd.width} × {snap.lcd.height}px panel</Muted>}>
          <Box sx={{ flex: 1, display: 'flex', alignItems: 'center', pt: 0.5, pb: 1 }}>
            <LcdPreview view={view} maxWidth={438}>
              {view.mode === 'tiles' && <TileOverlay layout={lcd.layout} selected={selected} onSelect={setSelected} />}
            </LcdPreview>
          </Box>
        </Panel>

        <Panel title="Screen"
          action={<Choice value={lcd.mode} onChange={(mode) => updateLcd({ mode })} options={MODE_OPTIONS} itemSx={{ px: 1.5 }} />}>
          {lcd.mode === 'tiles' ? (
            <TilePanel layout={lcd.layout} selected={selected} onSelect={setSelected} onChange={(layout) => updateLcd({ layout })} />
          ) : (
            <ScreenAbout mode={lcd.mode}>
              {lcd.mode === 'image' && (
                <Stack direction="row" sx={{ gap: 2, alignItems: 'center', justifyContent: 'center', flexWrap: 'wrap' }}>
                  <ImagePicker />
                  <LabeledSwitch body2 label="Show temps on top" checked={lcd.imageOverlay} onChange={(imageOverlay) => updateLcd({ imageOverlay })} />
                </Stack>
              )}
            </ScreenAbout>
          )}

          <Box sx={{ pt: 2 }}>
            <SectionLabel>Display</SectionLabel>
            <Stack sx={{ mt: 0.5 }}>
              <LabelRow label="Brightness" width={LABEL_W}>
                <Slider value={lcd.brightness} min={5} max={100} onChange={(_, v) => updateLcd({ brightness: v })} valueLabelDisplay="auto" sx={{ maxWidth: 320 }} />
              </LabelRow>
              <LabelRow label="Flip" width={LABEL_W}>
                <Tooltip title="Turns the heatsink's picture upside down. Use it if the screen reads upside down in your case.">
                  <Button size="small" variant="outlined" startIcon={<SwapVertRounded />} onClick={() => updateLcd((l) => ({ rotation: l.rotation === 180 ? 0 : 180 }))}>
                    {lcd.rotation === 180 ? 'Upside down' : 'Normal'}
                  </Button>
                </Tooltip>
              </LabelRow>
              <LabelRow label="Accent" width={LABEL_W}>
                <Swatches value={lcd.accent} onChange={(accent) => updateLcd({ accent })} />
              </LabelRow>
            </Stack>
          </Box>
        </Panel>
      </PageGrid>
    </Stack>
  );
}
