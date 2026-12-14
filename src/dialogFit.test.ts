import { describe, expect, it } from "vitest";
// @ts-expect-error type error without @types/node package
import { execFileSync } from "node:child_process";
// @ts-expect-error type error without @types/node package
import { existsSync, readFileSync } from "node:fs";

// Vitest has no layout engine, and this bug only shows below ~400 px (a phone, or the Mac
// window's 480 px minimum): a cream card wider than the screen has its right border cut off
// (#14). So the test asks a real browser. It opens each card as a modal in a narrow iframe and
// reads back where the card landed. Chromium is the engine that matters here, since Android's
// WebView is Chromium; the Mac's WebKit isn't covered.
// Read as a file: Vitest turns CSS imports (even `?raw`) into empty strings.
const appCss: string = readFileSync(new URL("./App.css", import.meta.url), "utf8");
const CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";

// Each card class, with the form content a real one would have.
const CARDS = ["editor", "editor sessions", "editor shop"];
// A Galaxy S24+ in portrait (1080 px at 2.8125x), and the Mac window's minWidth.
const WIDTHS = [384, 480];

type Box = { left: number; right: number };

/** Opens `card` as a modal dialog in an iframe `width` px wide; returns its box in the iframe. */
function measure(card: string, width: number): Box {
  const inner = `<!DOCTYPE html><html><head><style>${appCss}</style></head><body>
<dialog class="${card}"><form><h2>Title</h2>
<div class="grid"><label>Focus (min)<input type="number" value="25"></label><label>Break (min)<input type="number" value="5"></label></div>
<div class="actions"><button type="button">Cancel</button><button type="submit">Save</button></div></form></dialog>
<script>
const dialog = document.querySelector("dialog");
dialog.showModal();
const r = dialog.getBoundingClientRect();
parent.postMessage(JSON.stringify({ left: r.left, right: r.right }), "*");
</script></body></html>`;
  // The page wraps the card in an iframe because headless Chrome won't make a window narrower
  // than ~500 px, but an iframe can be any width. The iframe's viewport is what the card sees.
  const srcdoc = inner.replace(/&/g, "&amp;").replace(/"/g, "&quot;");
  const outer = `<!DOCTYPE html><html><body>
<script>addEventListener("message", (e) => document.body.setAttribute("data-box", e.data));</script>
<iframe style="width:${width}px;height:700px;border:0" srcdoc="${srcdoc}"></iframe></body></html>`;
  const url = `data:text/html;charset=utf-8,${encodeURIComponent(outer)}`;
  const dom: string = execFileSync(
    CHROME,
    ["--headless=new", "--disable-gpu", "--virtual-time-budget=3000", "--window-size=800,800", "--dump-dom", url],
    { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] },
  );
  const match = dom.match(/data-box="([^"]*)"/);
  if (!match) throw new Error(`Chrome reported no box for "${card}" at ${width}px`);
  return JSON.parse(match[1].replace(/&quot;/g, '"'));
}

// Skipped (not passed) where Chrome isn't installed, so a missing browser can't look like a pass.
describe.skipIf(!existsSync(CHROME))("cream dialog cards", () => {
  for (const width of WIDTHS) {
    for (const card of CARDS) {
      it(`"${card}" fits inside a ${width}px screen`, () => {
        const { left, right } = measure(card, width);
        expect(left).toBeGreaterThanOrEqual(0);
        expect(right).toBeLessThanOrEqual(width);
      }, 20_000);
    }
  }
});
