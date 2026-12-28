import path from "path"
import tailwindcss from "@tailwindcss/vite"
import react from "@vitejs/plugin-react"
import { defineConfig } from "vite"
import { olderWebkitCss } from "./scripts/older-webkit-css"

// https://vite.dev/config/
export default defineConfig({
  plugins: [react(), tailwindcss(), olderWebkitCss()],
  server: {
    port: 3000,
    strictPort: true,
    watch: {
      // Keep the watcher out of multi-GB non-frontend dirs (Rust build
      // artifacts, ONNX models, NDI SDK). Crawling them blocks the dev
      // server's event loop for minutes on Windows, so the app windows
      // load before Vite can respond and stay white.
      ignored: [
        "**/src-tauri/**",
        "**/models/**",
        "**/embeddings/**",
        "**/sdk/**",
        "**/data/**",
        "**/build/**",
      ],
    },
  },
  build: {
    outDir: "build",
    // macOS 11, the oldest system Baruch supports. See public/boot.js.
    target: "safari14",
    cssTarget: "safari16.4", // olderWebkitCss() takes it down from there
    rollupOptions: {
      input: {
        main: path.resolve(__dirname, "index.html"),
        broadcast: path.resolve(__dirname, "broadcast-output.html"),
      },
    },
  },
  resolve: {
    alias: {
      "@": path.resolve(__dirname, "./src"),
    },
  },
})
