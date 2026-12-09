// Home: CPU, GPU and network at a glance, the drives, and what the heatsink screen is showing.
import { useMemo } from 'react';
import { Box, Button, Skeleton, Stack, Typography } from '@mui/material';
import { useTelemetry, HISTORY_POINTS } from '../state/telemetry.jsx';
import { useSettings } from '../state/settings.jsx';
import { lcdView, SCREEN_MODES } from '../model/lcd.js';
import { heatState } from '../model/metrics.js';
import { tempChart, pctChart, speedChart } from '../model/charts.js';
import { colors } from '../theme.js';
import { temp, pct, rate } from '../utils/format.js';
import { isNum } from '../utils/numbers.js';
import { Panel, PageGrid, Muted } from '../components/common/ui.jsx';
import MetricCard from '../components/home/MetricCard.jsx';
import HealthChips from '../components/home/HealthChips.jsx';
import DrivesPanel from '../components/home/DrivesPanel.jsx';
import LcdPreview from '../components/lcd/LcdPreview.jsx';

export default function Home({ go }) {
  const { snap, history } = useTelemetry();
  const { settings } = useSettings();
  const trend = useMemo(() => ({ times: history.map((p) => p.t), windowMs: HISTORY_POINTS * settings.pollMs }), [history, settings.pollMs]);
  const col = (key) => history.map((p) => p[key]);
  const { units: u, alerts } = settings;

  if (!snap) {
    return <PageGrid>{[0, 1, 2].map((i) => <Skeleton key={i} variant="rounded" height={220} />)}</PageGrid>;
  }

  const view = lcdView(snap, settings.lcd);
  const { cpu, gpu, net } = snap;
  const hasCpuTemp = isNum(cpu?.temp);
  const hasGpuTemp = isNum(gpu?.temp);
  const screen = SCREEN_MODES.find((m) => m.id === settings.lcd.mode)?.label ?? '';

  return (
    <>
      <Stack direction={{ xs: 'column', md: 'row' }} sx={{ justifyContent: 'space-between', alignItems: { md: 'flex-end' }, gap: 1.5, mb: 2.5 }}>
        <Box sx={{ minWidth: 0 }}>
          <Typography variant="h5" noWrap>This PC</Typography>
          <Muted variant="body2" noWrap>{[cpu?.name, gpu?.name].filter(Boolean).join('  ·  ')}</Muted>
        </Box>
        <HealthChips snap={snap} settings={settings} go={go} />
      </Stack>

      <PageGrid cols={{ xs: '1fr', md: 'repeat(3, minmax(0, 1fr))' }}>
        <MetricCard
          title="CPU" subtitle={cpu?.name ?? ''} color={colors.cpu} {...trend}
          value={hasCpuTemp ? temp(cpu.temp, u) : pct(cpu?.load)} caption={hasCpuTemp ? 'Temperature' : 'Load'}
          state={heatState(cpu?.temp, alerts.cpuTemp)}
          stats={hasCpuTemp ? [{ label: 'Load', value: pct(cpu.load) }] : []}
          chart={hasCpuTemp
            ? tempChart({ key: 'cpu', label: 'CPU', color: colors.cpu, values: col('cpuTemp'), limit: alerts.cpuTemp, units: u })
            : pctChart({ key: 'cpu', label: 'CPU', color: colors.cpu, title: 'Load', values: col('cpuLoad') })}
        />
        <MetricCard
          title="GPU" subtitle={gpu ? gpu.name ?? '' : 'No graphics card found'} color={colors.gpu} {...trend}
          value={hasGpuTemp ? temp(gpu.temp, u) : pct(gpu?.load)} caption={hasGpuTemp ? 'Temperature' : 'Load'}
          state={heatState(gpu?.temp, alerts.gpuTemp)}
          stats={hasGpuTemp ? [{ label: 'Load', value: pct(gpu.load) }] : []}
          chart={hasGpuTemp
            ? tempChart({ key: 'gpu', label: 'GPU', color: colors.gpu, values: col('gpuTemp'), limit: alerts.gpuTemp, units: u })
            : pctChart({ key: 'gpu', label: 'GPU', color: colors.gpu, title: 'Load', values: col('gpuLoad') })}
        />
        <MetricCard
          title="Network" subtitle={net?.iface ?? ''} color={colors.down} {...trend}
          value={rate(net?.down)} caption="Download" stats={[{ label: 'Upload', value: rate(net?.up) }]}
          chart={speedChart(col('down'), col('up'))}
        />
      </PageGrid>

      <PageGrid cols={{ xs: '1fr', md: 'minmax(0, 2fr) minmax(0, 1fr)' }} sx={{ mt: 2 }}>
        <DrivesPanel disks={snap.disks ?? []} limit={alerts.diskFull} />
        <Panel title="Heatsink LCD" action={<Button size="small" onClick={() => go('lcd')}>Edit</Button>}>
          <LcdPreview view={view} maxWidth={260} />
          <Muted sx={{ mt: 1.5, textAlign: 'center' }}>Showing: {screen}</Muted>
        </Panel>
      </PageGrid>
    </>
  );
}
