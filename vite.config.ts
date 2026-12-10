import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
// @ts-expect-error type error without @types/node package
import process from "node:process";
const host = process.env.TAURI_DEV_HOST;

// https://vite.dev/config/
export default defineConfig(() => ({
  plugins: [react()],
  // TAURI_ENV_PLATFORM tells the page it's a phone build (src/platform.ts). The TAURI_ENV_*
  // values are the build's platform, arch and debug flag: nothing secret.
  envPrefix: ["VITE_", "TAURI_ENV_"],

  // Vite options tailored for Tauri development and only applied in `tauri dev` or `tauri build`
  //
  // 1. prevent Vite from obscuring rust errors
  clearScreen: false,
  // 2. tauri expects a fixed port, fail if that port is not available
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    // A phone dev session serves on the Wi-Fi address, and Vite serves any file under the project
    // root. Setting `deny` replaces Vite's defaults, so they're repeated first; the rest keeps
    // Claude's local settings and Android signing material (8c) off the network.
    fs: {
      deny: [
        ".env",
        ".env.*",
        "*.{crt,pem}",
        "**/.git/**",
        "**/.claude/**",
        "**/*.jks",
        "**/*.keystore",
        "**/key.properties",
        "**/keystore.properties",
      ],
    },
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      // 3. tell Vite to ignore watching `src-tauri`
      ignored: ["**/src-tauri/**"],
    },
  },
}));
