// A button that picks a picture for the Image screen, shrunk to the screen's size before it's saved.
import { Button } from '@mui/material';
import ImageOutlined from '@mui/icons-material/ImageOutlined';
import { useSettings } from '../../state/settings.jsx';
import { fileToLcdImage } from '../../model/lcd.js';
import useFilePick from '../../hooks/useFilePick.jsx';

export default function ImagePicker() {
  const { settings, updateLcd } = useSettings();
  const [input, open] = useFilePick('image/*', async (f) => updateLcd({ image: await fileToLcdImage(f) }));
  return (
    <>
      {input}
      <Button variant="outlined" size="small" startIcon={<ImageOutlined />} onClick={open}>{settings.lcd.image ? 'Change image' : 'Choose image'}</Button>
    </>
  );
}
