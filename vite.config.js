import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

// Development (dev.cmd): Vite serves the page with hot reload on 127.0.0.1:5184, and the Rust engine on 5183
// sits in front of it, handling the API (stats, sensors, settings, the heatsink screen) and passing the page
// through. 5183 is the address to open.
// `npm run build` writes dist/, which betterRW serves itself.
export default defineConfig({
  plugins: [react()],
  // The page is opened through the engine on 5183; hot reload talks to Vite directly.
  server: { host: '127.0.0.1', port: 5184, strictPort: true, hmr: { clientPort: 5184 } },
  preview: { host: '127.0.0.1', port: 5184 },
});
