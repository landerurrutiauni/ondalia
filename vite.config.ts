import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

// Tauri espera el servidor de desarrollo en un puerto fijo.
export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: ['**/src-tauri/**'] },
  },
  // `dist/` se usa para los ejecutables de prueba: la web va a `build/`.
  build: {
    outDir: 'build',
    emptyOutDir: true,
    target: 'chrome120',
    chunkSizeWarningLimit: 900,
  },
});
