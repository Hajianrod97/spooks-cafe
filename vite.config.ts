import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import { configDefaults } from "vitest/config";
// @ts-expect-error type error without @types/node package
import process from "node:process";
const host = process.env.TAURI_DEV_HOST;

// https://vite.dev/config/
export default defineConfig(() => ({
  plugins: [react()],
  // TAURI_ENV_PLATFORM tells the page it's a phone build (src/platform.ts). The TAURI_ENV_*
  // values are the build's platform, arch and debug flag: nothing secret.
  envPrefix: ["VITE_", "TAURI_ENV_"],

  test: {
    // .verify-evidence/ is the verifier's git-ignored output; a test file saved there must not
    // join the suite and fail a commit that never touched it. `exclude` replaces vitest's
    // defaults (node_modules, .git) instead of adding to them, hence the spread.
    exclude: [...configDefaults.exclude, "**/.verify-evidence/**"],
  },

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
    // root. Setting `deny` replaces Vite's defaults rather than adding to them, so the first six
    // are Vite 8.3.3's own list, copied from node_modules/vite (re-check after a Vite upgrade:
    // Vite doesn't export it). The rest keep Claude's local settings, the Tauri CLI's options file
    // (it holds a token) and Android signing material (8c) off the network.
    fs: {
      deny: [
        ".env",
        ".env.*",
        "*.{crt,pem,key,p12,pfx,cer,der}",
        ".npmrc",
        ".yarnrc.yml",
        "**/.git/**",
        "**/.claude/**",
        "**/.tauri/**",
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
