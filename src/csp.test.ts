import { describe, expect, it } from "vitest";
import config from "../src-tauri/tauri.conf.json";

// The CSP is the webview's second line of defence behind the Rust prefix checks on artwork URLs.
// Tauri only applies it to built apps, so a regression here is invisible in `tauri dev`.
const csp = config.app.security.csp as Record<string, string> | null;

describe("content security policy", () => {
  it("is set, and defaults to the app's own files", () => {
    expect(csp).not.toBeNull();
    expect(csp?.["default-src"]).toBe("'self'");
  });

  it("allows images only from the app, data: URIs and the two artwork hosts", () => {
    expect(csp?.["img-src"]).toBe("'self' data: https://i.scdn.co https://i.ytimg.com");
  });

  it("lets Tauri IPC through", () => {
    expect(csp?.["connect-src"]).toContain("ipc: http://ipc.localhost");
  });
});
