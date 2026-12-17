// Tests the page-side half of `verify.mjs attrs` in Node: attributes() only touches `document`, so
// a stub with one fake element is enough. The WebDriver half (one(), exec()) needs the live app and
// is proved by the verifier's run, not here. Run: node --test .claude/skills/verify-lofi-focus/tests/verify.test.mjs
import assert from "node:assert/strict";
import { test } from "node:test";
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
  assert.equal(out, 'role="tab"\naria-selected="true"');
});

test("skips data-verify-hit", () => {
  for (const attrs of [[TAG, { name: "id", value: "a" }], [{ name: "id", value: "a" }, TAG]]) {
    assert.equal(withHit(attrs, attributes), 'id="a"');
  }
});

test('empty value is shown as ""', () => {
  assert.equal(withHit([{ name: "hidden", value: "" }, TAG], attributes), 'hidden=""');
});

test("no attributes", () => {
  assert.equal(withHit([TAG], attributes), "(no attributes)");
});

test("a quote or newline in a value stays on one line", () => {
  const out = withHit([{ name: "aria-label", value: 'say "hi"\nthere' }, TAG], attributes);
  assert.equal(out, 'aria-label="say \\"hi\\"\\nthere"');
});
