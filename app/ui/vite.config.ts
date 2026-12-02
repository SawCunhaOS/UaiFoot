import { defineConfig } from 'vitest/config';
import type { Plugin } from 'vite';
import react from '@vitejs/plugin-react';
import { uaifootPrecacheManifestPlugin } from './scripts/precache-plugin.mjs';

function devOnlyRelaxCspPlugin(): Plugin {
  return {
    name: 'uaifoot-dev-csp',
    apply: 'serve',
    transformIndexHtml(html) {
      // Apenas em `vite dev`, o React Fast Refresh injeta preambulo inline.
      // Em `vite build`, a CSP estrita de index.html permanece intacta sem unsafe-inline.
      return html.replace(
        "script-src 'self' 'wasm-unsafe-eval'",
        "script-src 'self' 'wasm-unsafe-eval' 'unsafe-inline'",
      );
    },
  };
}

export default defineConfig({
  base: './',
  plugins: [react(), devOnlyRelaxCspPlugin(), uaifootPrecacheManifestPlugin()],
  resolve: {
    alias: {
      '@': // sem @types/node (fileURLToPath indisponivel): decodifica %20 e remove a barra inicial de /C:/ no Windows
      decodeURIComponent(new URL('./src', import.meta.url).pathname).replace(/^\/([A-Za-z]:)/, '$1'),
    },
  },
  server: {
    port: 1420,
    strictPort: true,
  },
  preview: {
    port: 1420,
    strictPort: true,
  },
  worker: {
    format: 'es',
  },
  test: {
    environment: 'jsdom',
    globals: false,
    setupFiles: ['./src/__tests__/setup.ts'],
    exclude: ['**/node_modules/**', '**/dist/**', 'e2e/**'],
  },
});
