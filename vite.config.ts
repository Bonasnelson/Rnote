import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

export default defineConfig({
  root: "ui",
  plugins: [svelte()],
  clearScreen: false,
  server: { port: 5173, strictPort: true },
  // Fonts and icons stay files: the content security policy has no data: source.
  build: { outDir: "dist", emptyOutDir: true, assetsInlineLimit: 0 },
});
