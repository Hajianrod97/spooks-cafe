import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { SessionsDialog } from "./SessionsDialog";

const buttons = (html: string) => [...html.matchAll(/<button[^>]*>(.*?)<\/button>/g)].map((m) => m[1]);
const render = (Dialog: typeof SessionsDialog) =>
  buttons(renderToStaticMarkup(<Dialog tasks={[]} onClose={() => {}} onChanged={() => {}} />));

describe("SessionsDialog footer", () => {
  it("offers both exports on the Mac", () => {
    // React puts a comment between "Export " and the format in static markup.
    expect(render(SessionsDialog).map((b) => b.replace("<!-- -->", ""))).toEqual([
      "Export CSV",
      "Export JSON",
      "Close",
    ]);
  });
});
