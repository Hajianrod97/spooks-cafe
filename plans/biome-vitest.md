# Frontend checks: Biome + Vitest

**Goal:** Give the React/TypeScript side the same per-step checks the Rust side has: Biome formats and lints `src/`, and Vitest runs unit tests on the frontend's pure logic. This is item 2 of STATUS.md → Next. From now on every step's checks include `npm run lint` and `npm test`.

**Contract:** new npm scripts:
- `npm run format`: `biome format --write`
- `npm run lint`: `biome lint`
- `npm test`: `vitest run`

There's a new `biome.json` at the root. No app behavior changes.

## Steps

1. **Add Biome config and scripts.** `biome.json` (Biome 2.x):
   - formatter: 2-space indent, `lineWidth: 120`. The source already runs past 100 in 148 lines, and 120 keeps the sweep small.
   - double quotes and semicolons, which match the code today.
   - `files.includes`: `src/**` and `vite.config.ts`, excluding `src/assets/**` (generated SVGs, never hand-edited).
   - `vcs.useIgnoreFile: true`.
   - Recommended lint rules.

   Add the `format` and `lint` scripts to `package.json`, and the format and lint commands to CLAUDE.md → Commands.
   **Check:** `npx biome format` (dry run) lists the files it would change, and that's the input to step 2. `npm run build` passes.
2. **Format `src/` with Biome** `[mechanical]`. `npm run format`, nothing else.
   **Check:** `npx biome format` reports no changes. `npm run build` passes. Report the number of files touched and spot-check three files to confirm the diff is formatting only.
3. **Fix the Biome config.** (Split from the original step 3 after `npm run lint` found about 97 findings.) Replace the deprecated `"recommended": true` key and the `!src/assets/**` pattern (use `!src/assets`). Turn off `style/noDescendingSpecificity` (36 CSS hits): the stylesheets are global and order-sensitive, so reordering rules is risky, and the reason goes in a comment next to the rule. No source changes.
   **Check:** `npx biome lint` no longer reports the config diagnostics or `noDescendingSpecificity`. `npm run build` passes.
4. **Add `type` to buttons (`a11y/useButtonType`, about 33).** `type="button"` unless the button submits a form. Six components contain forms (`MusicBar`, `NotePrompt`, `SessionsDialog`, `TaskEditor`, `SettingsDialog`, `TodoEditor`), so check each bare button inside them for reliance on submit.
   **Check:** `npx biome lint` shows no `useButtonType`. `npm run build` passes. `npm run tauri dev` smoke test: a form still submits (Settings save, task editor).
5. **Resolve the remaining findings (about 30).** `a11y/*` roles, `tabIndex` and `autoFocus`; `noArrayIndexKey`; `useExhaustiveDependencies`; `noNonNullAssertion`; `useIterableCallbackReturn`. Fix each, or suppress it with a `biome-ignore` comment that gives the reason when the pattern is deliberate. Confirm each deliberate case before suppressing it. Don't change a `useEffect` dependency array without checking it can't loop.
   **Check:** `npm run lint` exits 0. `npm run build` passes. `npm run tauri dev` smoke test: the cafe renders, the timer starts, and the heatmap, donut and music bar still respond. **Stop rule:** if a fix would change behavior, stop and ask.
6. **Add Vitest and the first tests.** No Vitest config is needed: Vitest reuses `vite.config.ts`, so asset imports and `import.meta.glob` resolve the same way they do in the app. The default `**/*.test.ts` include and node environment fit. Add the `test` script and the CLAUDE.md command, plus a short "Frontend tests" bullet in ARCHITECTURE.md → Testing and previews. Tests go next to the code:
   - `src/cafe/timeOfDay.test.ts`: `timeOfDay` at each boundary hour, including night wrapping past midnight, before `morningStart`, and custom starts. Dates are built with `new Date(y, m, d, h)` so the result doesn't depend on the machine's timezone.
   - `src/cafe/mochi.test.ts`: `mochiArt` gives the petted art only outside on a break.
   - `src/cafe/shop.test.ts`: every hat in `CATALOGUE` has `hatArt` for every scene × pose. This catches a hat the builder failed to draw.

   **Check:** `npm test` shows 3 files passing. `npm run lint` and `npm run build` pass.

## Dependencies

The user installs these:
- `@biomejs/biome` (dev, pinned exact with `-E`, as Biome recommends): one tool for format and lint, per builder conventions.
- `vitest` (dev): the test runner for Vite projects. It shares Vite's config and transforms, so nothing extra is needed for TS, SVG imports or `import.meta.glob`.

## Out of scope

- `design/*/build.mjs` (about 1,000 lines of art builders). They stay out of Biome for now, and including them later is a one-line change.
- React component tests (jsdom and Testing Library). The hooks are thin IPC wrappers, and Rust holds the logic.
- Tests on the hooks and UI. Testing only pure functions now follows "test what could break".
- A test that `shop.ts` ids match `shop.rs`. It's a cross-language contract worth a test, but it needs its own design. I'll log it in DEFECTS.md as a follow-up idea.
- CI and pre-commit hooks.

## Risks

- **The lint findings may be large or noisy.** React a11y rules fire on drag regions and art layers. Step 3's stop rule handles it, and rules are turned off with reasons rather than worked around in code.
- **Formatting could churn the whole frontend.** `lineWidth: 120` and the matching quote and semicolon settings keep it down. It's isolated in a `[mechanical]` step to verify, not read.
- **CSS collisions (memory: CSS is global).** Biome formats CSS too, but formatting doesn't change selectors. The step 3 smoke test covers it.

## Why

- Biome over eslint + prettier: the project has neither, and builder conventions name Biome for new TS setups. One dependency instead of about five.
- Zero Vitest config: a `vitest.config.ts` would duplicate Vite's and drift from it. Adding a `test` block only becomes worth it when we need jsdom.
- Format, lint and tests are separate steps so each commit is reviewable. The format diff is mechanical, the lint diff is judgment, and the tests are new code.
