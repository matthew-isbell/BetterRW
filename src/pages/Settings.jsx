import { Button, Chip, MenuItem, Select, Stack, Tooltip } from '@mui/material';
import { useTelemetry } from '../state/telemetry.jsx';
import { useSettings } from '../state/settings.jsx';
import { linkStatus } from '../model/lcd.js';
import { isNum } from '../utils/numbers.js';
import { confirm, notify } from '../utils/alerts.js';
import { Panel, PageGrid, Section, SettingRow, LabelRow, NumberField, Choice, Muted } from '../components/common/ui.jsx';

// The Status panel's words for the CPU's temperature and the graphics card.
function cpuTempDetail(src) {
  if (src?.cpuTemp) return 'Reading';
  if (src?.sensors === 'starting') return 'Starting';
  if (src?.sensors === 'unsupported') return 'Not supported on this CPU';
  return src?.admin ? 'Not reading' : 'Needs admin';
}

function gpuDetail(gpu) {
  if (!gpu) return 'None found';
  if (isNum(gpu.temp)) return 'Reading';
  return isNum(gpu.load) ? 'Load only (no temperature)' : 'Not reading';
}

// Settings' number boxes: 120 wide, 0–200 unless told otherwise.
const Num = (props) => <NumberField width={120} min={0} max={200} {...props} />;

// One line of the Status panel: a name, and a green or amber chip.
const StatusRow = ({ label, ok, detail, tip = '' }) => (
  <LabelRow label={label}>
    <Tooltip title={tip}><Chip variant="outlined" color={ok ? 'success' : 'warning'} label={detail} /></Tooltip>
  </LabelRow>
);

export default function Settings() {
  const { settings, update, updateIn, reset } = useSettings();
  const { snap, offline } = useTelemetry();
  const a = settings.alerts;
  const resetAll = async () => {
    const sure = await confirm({
      title: 'Reset all settings?', text: 'Every setting, your warnings and heatsink screen included, goes back to its default.',
      confirmText: 'Reset', danger: true,
    });
    if (!sure) return;
    reset();
    notify('All settings, warnings and heatsink screen have been reset!');
  };
  const setAlert = (k) => (v) => updateIn('alerts', { [k]: v });
  const src = snap?.source;
  const link = linkStatus(snap?.lcd);
  const connected = !!link.ok;

  return (
    <PageGrid cols={{ xs: '1fr', lg: '3fr 2fr' }}>
      <Panel title="Preferences">
        <Section>
          <SettingRow label="Temperature units" hint="On this window and the heatsink.">
            <Choice value={settings.units} onChange={(units) => update({ units })}
              options={[{ value: 'C', label: '°C' }, { value: 'F', label: '°F' }]} />
          </SettingRow>
          <SettingRow label="Refresh rate" hint="How often this window updates.">
            <Select value={settings.pollMs} onChange={(e) => update({ pollMs: e.target.value })} sx={{ width: 120 }}>
              {[500, 1000, 2000, 5000].map((ms) => <MenuItem key={ms} value={ms}>{ms < 1000 ? `${ms} ms` : `${ms / 1000} s`}</MenuItem>)}
            </Select>
          </SettingRow>
        </Section>
        <Section label="Warnings">
          <SettingRow label="CPU too hot"><Num value={a.cpuTemp} onChange={setAlert('cpuTemp')} unit="°C" /></SettingRow>
          <SettingRow label="GPU too hot"><Num value={a.gpuTemp} onChange={setAlert('gpuTemp')} unit="°C" /></SettingRow>
          <SettingRow label="Drive nearly full"><Num value={a.diskFull} onChange={setAlert('diskFull')} unit="%" max={100} /></SettingRow>
        </Section>
        <Section>
          <SettingRow label="Reset everything" hint="Puts every setting back to its default.">
            <Button color="error" variant="outlined" size="small" onClick={resetAll}>Reset</Button>
          </SettingRow>
        </Section>
      </Panel>

      <Stack sx={{ gap: 2 }}>
        <Panel title="Status">
          <StatusRow label="BetterRW" ok={!offline} detail={offline ? 'Not answering' : 'Running'} />
          <StatusRow label="Administrator" ok={!!src?.admin} detail={src?.admin ? 'Yes' : 'No'} />
          <StatusRow label="CPU temperature" ok={!!src?.cpuTemp} detail={cpuTempDetail(src)} tip={src?.error ?? ''} />
          <StatusRow label="Graphics card" ok={isNum(snap?.gpu?.temp) || isNum(snap?.gpu?.load)} detail={gpuDetail(snap?.gpu)} tip={snap?.gpu?.name ?? ''} />
          <StatusRow label="Heatsink screen" ok={connected} detail={link.short} />
        </Panel>
        <Panel title="Running BetterRW">
          <Muted variant="body2" sx={{ lineHeight: 1.7 }}>
            BetterRW starts when you sign in to Windows and lives in the tray: click its icon to open this window,
            right-click it to quit. Closing the window leaves it running in the tray, still driving the heatsink screen.
            It runs with administrator rights, through the scheduled task its installer sets up, to read the CPU's
            temperature with the PawnIO driver. It only reads sensors; it never changes fan speeds.
          </Muted>
        </Panel>
      </Stack>
    </PageGrid>
  );
}
