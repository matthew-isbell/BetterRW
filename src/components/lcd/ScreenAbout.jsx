// What the Image, Clock and Off screens are, at the top of the Screen panel.
import { Box, Stack, Typography } from '@mui/material';
import { alpha } from '@mui/material/styles';
import ImageOutlined from '@mui/icons-material/ImageOutlined';
import AccessTimeRounded from '@mui/icons-material/AccessTimeRounded';
import PowerSettingsNewRounded from '@mui/icons-material/PowerSettingsNewRounded';
import { colors } from '../../theme.js';

const ABOUT = {
  image: { icon: ImageOutlined, text: 'Your own picture (a GIF plays), cropped to fill the screen, with up to three readings along the bottom.' },
  clock: { icon: AccessTimeRounded, text: 'The time and date, large, with up to three readings underneath in the accent colour.' },
  off: { icon: PowerSettingsNewRounded, text: 'The heatsink screen stays dark until you pick another screen.' },
};

export default function ScreenAbout({ mode }) {
  const { icon: Icon, text } = ABOUT[mode];
  return (
    <Stack sx={{ gap: 1.5, p: 3, borderRadius: 2, bgcolor: colors.raised, alignItems: 'center', justifyContent: 'center', textAlign: 'center' }}>
      <Box sx={{ width: 48, height: 48, borderRadius: '50%', display: 'grid', placeItems: 'center', bgcolor: alpha(colors.accent, 0.12), color: colors.accent }}>
        <Icon />
      </Box>
      <Typography variant="body2" sx={{ color: 'text.secondary', lineHeight: 1.6, maxWidth: 360 }}>{text}</Typography>
    </Stack>
  );
}
