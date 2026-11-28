import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

// The bundle is a plain static document: Stauri loads it from the dApp directory in an
// isolated webview, and the development host serves it on the same origin as
// `/api/market`. No dev-server proxy is needed — the UI always talks to its own origin.
export default defineConfig({
  // Relative asset paths: the page is served under /s/<token>/ on the host's loopback
  // server, so an absolute /assets/... would point outside the dApp's directory.
  base: './',
  plugins: [svelte()],
  build: { outDir: 'dist', emptyOutDir: true },
});
