import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import tailwindcss from "@tailwindcss/vite";

// The phone companion's interface: the same source tree, tokens and parts as the desktop app, with
// a page of its own (mobile.html). See docs/mobile.md.
export default defineConfig({
  plugins: [tailwindcss(), svelte()],
  clearScreen: false,
  server: { port: 5174, strictPort: true },
  build: {
    target: "es2022",
    outDir: "dist-mobile",
    emptyOutDir: true,
    sourcemap: false,
    rolldownOptions: { input: fileURLToPath(new URL("mobile.html", import.meta.url)) },
  },
});
