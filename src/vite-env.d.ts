/// <reference types="vite/client" />

interface ImportMetaEnv {
  /** Set by the Tauri CLI: "macos", "android", "ios", ... Unset outside it (e.g. Vitest). */
  readonly TAURI_ENV_PLATFORM?: string;
}
