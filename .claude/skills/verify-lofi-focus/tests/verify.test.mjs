// Tests the page-side half of `verify.mjs attrs` in Node: attributes() only touches `document`, so
// a stub with one fake element is enough. The WebDriver half (one(), exec()) needs the live app and
// is proved by the verifier's run, not here.
// Run: npx vitest run .claude/skills/verify-lofi-focus/tests/verify.test.mjs
// Vitest, not node:test: `npm test` collects every *.test.mjs in the repo, and a node:test file
// there fails it with "No test suite found". This way the project's test check gates it too.
import { expect, test } from "vitest";
import { attributes } from "../scripts/verify.mjs";

// What find() leaves on the matched element, whatever else it carries.
const TAG = { name: "data-verify-hit", value: "" };

function withHit(attrs, run) {
  globalThis.document = { querySelector: (sel) => (sel === "[data-verify-hit]" ? { attributes: attrs } : null) };
  try {
    return run();
  } finally {
    delete globalThis.document;
  }
}

test("lists attributes in order", () => {
  const out = withHit([{ name: "role", value: "tab" }, TAG, { name: "aria-selected", value: "true" }], attributes);
  expect(out).toBe('role="tab"\naria-selected="true"');
});

test("skips data-verify-hit", () => {
  for (const attrs of [[TAG, { name: "id", value: "a" }], [{ name: "id", value: "a" }, TAG]]) {
    expect(withHit(attrs, attributes)).toBe('id="a"');
  }
});

test('empty value is shown as ""', () => {
  expect(withHit([{ name: "hidden", value: "" }, TAG], attributes)).toBe('hidden=""');
});

test("no attributes", () => {
  expect(withHit([TAG], attributes)).toBe("(no attributes)");
});

test("a quote or newline in a value stays on one line", () => {
  const out = withHit([{ name: "aria-label", value: 'say "hi"\nthere' }, TAG], attributes);
  expect(out).toBe('aria-label="say \\"hi\\"\\nthere"');
});
