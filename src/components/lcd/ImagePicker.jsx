// A button that picks the heatsink screen's picture (the Image screen's, and the one behind the tiles). A still
// picture is shrunk to the screen's size before it's saved; a GIF is kept whole so it plays (model/lcd.js).
import { Button } from '@mui/material';
import ImageOutlined from '@mui/icons-material/ImageOutlined';
import { useSettings } from '../../state/settings.jsx';
import { fileToLcdImage } from '../../model/lcd.js';
import useFilePick from '../../hooks/useFilePick.jsx';
import { notify } from '../../utils/alerts.js';

export default function ImagePicker() {
  const { settings, updateLcd } = useSettings();
  const [input, open] = useFilePick('image/*', async (f) => {
    try {
      updateLcd({ image: await fileToLcdImage(f) });
    } catch (e) {
      notify(e.message, 4); // a problem stays up longer than a confirmation
    }
  });
  return (
    <>
      {input}
      <Button variant="outlined" size="small" startIcon={<ImageOutlined />} onClick={open}>{settings.lcd.image ? 'Change image' : 'Choose image'}</Button>
    </>
  );
}
