// The window's frame: the side menu, the top bar, and the page picked in the address.
import { useState } from 'react';
import { AppBar, Box, Drawer, IconButton, Toolbar, Typography, useMediaQuery } from '@mui/material';
import DashboardOutlined from '@mui/icons-material/DashboardOutlined';
import TvOutlined from '@mui/icons-material/TvOutlined';
import TuneOutlined from '@mui/icons-material/TuneOutlined';
import MenuIcon from '@mui/icons-material/Menu';
import { hairline, TOP_BAR_H } from './theme.js';
import useHashPage from './hooks/useHashPage.js';
import NavMenu from './components/common/NavMenu.jsx';
import SourceChip from './components/common/SourceChip.jsx';
import Home from './pages/Home.jsx';
import Lcd from './pages/Lcd.jsx';
import Settings from './pages/Settings.jsx';

const PAGES = [
  { id: 'home', label: 'Home', icon: DashboardOutlined, el: Home },
  { id: 'lcd', label: 'Heatsink LCD', icon: TvOutlined, el: Lcd, noChip: true }, // the screen's own status is on the page
  { id: 'settings', label: 'Settings', icon: TuneOutlined, el: Settings, bottom: true },
];
const PAGE_IDS = PAGES.map((p) => p.id);
const DRAWER = 220;

export default function App() {
  const [page, go] = useHashPage(PAGE_IDS, 'home');
  const wide = useMediaQuery('(min-width: 900px)');
  const [open, setOpen] = useState(false);
  const current = PAGES.find((p) => p.id === page);
  const Page = current.el;

  return (
    <Box sx={{ display: 'flex', minHeight: '100vh' }}>
      <Drawer variant={wide ? 'permanent' : 'temporary'} open={wide || open} onClose={() => setOpen(false)}
        sx={{ ...(wide && { width: DRAWER, flexShrink: 0 }), '& .MuiDrawer-paper': { width: DRAWER } }}>
        <NavMenu pages={PAGES} page={page} onPick={(id) => { go(id); setOpen(false); }} />
      </Drawer>
      <Box sx={{ flex: 1, minWidth: 0 }}>
        <AppBar position="sticky" color="transparent" sx={{ backdropFilter: 'blur(8px)', bgcolor: 'rgba(13,15,18,0.8)', borderBottom: hairline }}>
          <Toolbar variant="dense" sx={{ gap: 1, minHeight: TOP_BAR_H }}>
            {!wide && <IconButton edge="start" onClick={() => setOpen(true)} aria-label="Open menu"><MenuIcon /></IconButton>}
            <Typography variant="h6" sx={{ flex: 1 }}>{current.label}</Typography>
            {!current.noChip && <SourceChip />}
          </Toolbar>
        </AppBar>
        <Box component="main" sx={{ p: { xs: 2, md: 3 }, maxWidth: 1480, mx: 'auto' }}>
          <Page go={go} />
        </Box>
      </Box>
    </Box>
  );
}
