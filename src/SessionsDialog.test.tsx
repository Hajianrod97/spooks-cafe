import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, describe, expect, it, vi } from "vitest";
import { SessionsDialog } from "./SessionsDialog";

const buttons = (html: string) => [...html.matchAll(/<button[^>]*>(.*?)<\/button>/g)].map((m) => m[1]);
const render = (Dialog: typeof SessionsDialog) =>
  buttons(renderToStaticMarkup(<Dialog tasks={[]} onClose={() => {}} onChanged={() => {}} />));

describe("SessionsDialog footer", () => {
  afterEach(() => {
    vi.unstubAllEnvs();
  });

  it("offers both exports on the Mac", () => {
    // React puts a comment between "Export " and the format in static markup.
    expect(render(SessionsDialog).map((b) => b.replace("<!-- -->", ""))).toEqual([
      "Export CSV",
      "Export JSON",
      "Close",
    ]);
  });

  it("has no export on the phone", async () => {
    // platform.ts reads this once, when it loads, so the dialog is imported again after setting it.
    vi.stubEnv("TAURI_ENV_PLATFORM", "android");
    vi.resetModules();
    const phone = await import("./SessionsDialog");
    expect(render(phone.SessionsDialog)).toEqual(["Close"]);
  });
});
