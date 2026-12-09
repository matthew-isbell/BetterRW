// The side menu: the BetterRW name, a link for each page, and Settings at the bottom.
import { Box, List, ListItemButton, ListItemIcon, ListItemText, Stack, Typography } from '@mui/material';
import logo from '../../assets/logo.svg';

export default function NavMenu({ pages, page, onPick }) {
  const links = (list) => (
    <List dense disablePadding>
      {list.map(({ id, label, icon: Icon }) => (
        <ListItemButton key={id} selected={id === page} onClick={() => onPick(id)}>
          <ListItemIcon><Icon fontSize="small" /></ListItemIcon>
          <ListItemText primary={label} slotProps={{ primary: { sx: { fontSize: '0.875rem', fontWeight: 500 } } }} />
        </ListItemButton>
      ))}
    </List>
  );
  return (
    <Box sx={{ pt: 1.5, pb: 1.5, height: 1, display: 'flex', flexDirection: 'column' }}>
      <Stack direction="row" sx={{ alignItems: 'center', gap: 1.25, px: 2.5, pb: 2 }}>
        <Box component="img" src={logo} alt="" sx={{ width: 24, height: 24 }} />
        <Typography sx={{ letterSpacing: '-0.01em' }}>
          <Box component="span" sx={{ fontWeight: 500, color: 'text.secondary' }}>Better</Box>
          <Box component="span" sx={{ fontWeight: 700 }}>RW</Box>
        </Typography>
      </Stack>
      {links(pages.filter((p) => !p.bottom))}
      <Box sx={{ flex: 1 }} />
      {links(pages.filter((p) => p.bottom))}
    </Box>
  );
}
