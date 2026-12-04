import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";

// Tauri expects a fixed dev port. 1430 (not 1420) so rubycast and rubychat can run side by side.
// Tauri sabit bir geliştirme portu ister. 1420 değil 1430: rubycast ile rubychat aynı anda açılabilsin.
export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: {
    port: 1430,
    strictPort: true,
    watch: { ignored: ["**/src-tauri/**"] },
  },
  build: { target: "es2022", sourcemap: false },
});
