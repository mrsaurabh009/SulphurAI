import { defineConfig } from 'vite';

// https://vitejs.dev/config/
export default defineConfig(async () => ({
  // Vite options tailored for Tauri development
  clearScreen: false,
  // to make use of `TAURI_DEBUG` and other env variables
  envPrefix: ['VITE_', 'TAURI_'],
  build: {
    // Tauri supports es2021
    target: process.env.TAURI_PLATFORM == 'windows' ? 'chrome105' : 'safari13',
    // don't minify for debug builds
    minify: !process.env.TAURI_DEBUG ? 'esbuild' : false,
    // produce sourcemaps for debug builds
    sourcemap: !!process.env.TAURI_DEBUG,
    // build output directory
    outDir: 'dist',
    // assets directory
    assetsDir: 'assets',
    // copy assets
    copyPublicDir: true,
  },
  // Vite plugins
  plugins: [],
  // CSS options
  css: {
    modules: false,
  },
  // Development server options
  server: {
    port: 1420,
    strictPort: true,
    host: '0.0.0.0',
    hmr: {
      port: 1421,
    },
    // Proxy API requests during development
    proxy: {},
  },
  // Assets handling
  publicDir: 'public',
  // Base URL
  base: './',
}));
