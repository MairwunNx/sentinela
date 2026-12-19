import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

// In development Vite serves the app and hands the API to `cargo run` on port 8080.
export default defineConfig({
  plugins: [svelte()],
  server: {
    proxy: {
      "/health": "http://localhost:8080",
      "/api": { target: "http://localhost:8080", ws: true },
    },
  },
});
