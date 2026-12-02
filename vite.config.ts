import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import tailwindcss from "@tailwindcss/vite";
import icons from "unplugin-icons/vite";

export default defineConfig({
  plugins: [tailwindcss(), svelte(), icons({ compiler: "svelte" })],
  base: "./",
  root: "ui",
  server: {
    port: 5173,
    strictPort: true,
  },
  build: {
    outDir: "dist",
    emptyOutDir: true,
  },
});
