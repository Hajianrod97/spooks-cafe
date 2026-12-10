/**
 * True in a phone build. The Tauri CLI sets `TAURI_ENV_PLATFORM` when it runs Vite, so this is
 * fixed at build time: the Mac bundle keeps no mobile branches, and Vitest (no Tauri) sees desktop.
 */
export const IS_MOBILE =
  import.meta.env.TAURI_ENV_PLATFORM === "android" || import.meta.env.TAURI_ENV_PLATFORM === "ios";
