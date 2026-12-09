// What the screens with little or nothing to set show, so the Screen panel says something useful.
// It fills the room those screens' settings leave, so the panel doesn't look half empty.
import { Box, Stack, Typography } from '@mui/material';
import { alpha } from '@mui/material/styles';
import ImageOutlined from '@mui/icons-material/ImageOutlined';
import AccessTimeRounded from '@mui/icons-material/AccessTimeRounded';
import PowerSettingsNewRounded from '@mui/icons-material/PowerSettingsNewRounded';
import { colors } from '../../theme.js';

const ABOUT = {
  image: { icon: ImageOutlined, text: 'Your own picture, cropped to fill the screen. CPU and GPU temperatures can sit along the bottom.' },
  clock: { icon: AccessTimeRounded, text: 'The time and date, large, with CPU and GPU temperatures underneath in the accent colour.' },
  off: { icon: PowerSettingsNewRounded, text: 'The heatsink screen stays dark until you pick another screen.' },
};

export default function ScreenAbout({ mode, children }) {
  const { icon: Icon, text } = ABOUT[mode];
  return (
    <Stack sx={{ flex: 1, gap: 1.5, p: 3, borderRadius: 2, bgcolor: colors.raised, alignItems: 'center', justifyContent: 'center', textAlign: 'center' }}>
      <Box sx={{ width: 48, height: 48, borderRadius: '50%', display: 'grid', placeItems: 'center', bgcolor: alpha(colors.accent, 0.12), color: colors.accent }}>
        <Icon />
      </Box>
      <Typography variant="body2" sx={{ color: 'text.secondary', lineHeight: 1.6, maxWidth: 360 }}>{text}</Typography>
      {children}
    </Stack>
  );
}
