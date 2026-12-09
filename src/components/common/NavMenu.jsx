// The side menu: the betterRW name, then a link for each page.
import { Box, List, ListItemButton, ListItemIcon, ListItemText, Stack, Typography } from '@mui/material';
import logo from '../../assets/logo.svg';

export default function NavMenu({ pages, page, onPick }) {
  return (
    <Box sx={{ pt: 1.5 }}>
      <Stack direction="row" sx={{ alignItems: 'center', gap: 1.25, px: 2.5, pb: 2 }}>
        <Box component="img" src={logo} alt="" sx={{ width: 24, height: 24 }} />
        <Typography sx={{ letterSpacing: '-0.01em' }}>
          <Box component="span" sx={{ fontWeight: 500, color: 'text.secondary' }}>better</Box>
          <Box component="span" sx={{ fontWeight: 700 }}>RW</Box>
        </Typography>
      </Stack>
      <List dense disablePadding>
        {pages.map(({ id, label, icon: Icon }) => (
          <ListItemButton key={id} selected={id === page} onClick={() => onPick(id)}>
            <ListItemIcon><Icon fontSize="small" /></ListItemIcon>
            <ListItemText primary={label} slotProps={{ primary: { sx: { fontSize: '0.875rem', fontWeight: 500 } } }} />
          </ListItemButton>
        ))}
      </List>
    </Box>
  );
}
