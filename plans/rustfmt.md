# Fix: the Rust crate fails `cargo fmt --check`

**Bug:** `cargo fmt --check` in `src-tauri/` fails on code nobody touched. Running `cargo fmt` rewrites about 18 files, which is how a feature step once picked up 936 lines of unrelated churn. It should pass on `master`, and stay passing as part of every step's checks.
- `DEFECTS.md` → Tooling and hardening → "The Rust crate has never been formatted with `cargo fmt`."

**Reproduction** (2026-12-08, on `fix/rustfmt` at base `c351d30`, rustfmt 1.10.0-stable):
- `cd src-tauri && cargo fmt --check` exits **1**, with **146** `Diff in` hunks across **18** files.
  - The worst files are `shop.rs` (28 hunks), `report/trends.rs` (15) and `todos.rs` (14).
- There is no `rustfmt.toml` or `.rustfmt.toml` in the crate.

**Root cause:** the crate has no rustfmt config, so `cargo fmt` applies rustfmt's defaults (`max_width = 100`, default small heuristics). The code was written in a wider, denser style: one-line struct literals and short `if`/`else` on one line, with lines up to 120. Nothing in `CLAUDE.md` → Commands runs a format check, so the mismatch was never caught.
- **Confidence: high.** Evidence from read-only runs of `cargo fmt --check -- --config …`:

  | config | hunks | files |
  | --- | --- | --- |
  | defaults | 146 | 18 |
  | `max_width=120` | 88 | 16 |
  | `max_width=120,use_small_heuristics=Max` | **19** | **11** |

- The remaining 19 hunks are genuine drift: long `assert_eq!` calls and `for bad in [...]` lists wrapped, plus one short `if` collapsed onto a line (`lib.rs` `set_dock_visible`).
- **Style chosen by the user:** match the existing style.

**Security review:** skip: config and formatting only. `rustfmt` doesn't change semantics, and nothing new happens at runtime. That's verified below by build, tests and a token comparison.

## Affects

- **Rust source:** about 11 files in `src-tauri/src/` get layout-only changes. Among them are `lib.rs`, `music.rs`, `music/youtube.rs`, `report.rs`, `report/trends.rs` and `shop.rs`. Behavior can't change. The only risk is a formatter bug, which the checks below would catch.
- **Future steps:** `cargo fmt` and `cargo fmt --check` become part of every Rust step's checks. Anything formatted by hand in the old style now gets normalized, which is the intended effect.
- **Other branches:** none are open, so there are no merge conflicts to manage.
- **`CLAUDE.md`:** gains one line under Commands.

## Steps

1. **Reproduce with the check, then fix** `[mechanical]`.
   - **Test:** `cargo fmt --check` in `src-tauri/`. It must fail on today's code (exit 1, 146 hunks) before anything changes. Record the key output line.
   - **Fix:**
     - Add `src-tauri/rustfmt.toml` with `max_width = 120` and `use_small_heuristics = "Max"` (both stable options).
     - Run `cargo fmt` in `src-tauri/`.
     - Add `cargo fmt --check` to `CLAUDE.md` → Commands next to `cargo test`. The wording: "Rust format: `cargo fmt` (writes), `cargo fmt --check`, in `src-tauri/`. Config in `src-tauri/rustfmt.toml`."
   - **Check:**
     - `cargo fmt --check` exits 0.
     - `cargo test` gives 65 passed, unchanged from before.
     - `cargo clippy -- -D warnings` is clean.
     - **Token comparison:** strip whitespace and commas from each changed `.rs` file at `HEAD` and in the working tree, then compare. Every differing file gets its remaining differences listed and checked to be rustfmt's known rewrites: wraps, block braces around closures, trailing semicolons on `continue`/`return`.
     - **Scope:** only `.rs` files, `rustfmt.toml` and `CLAUDE.md` changed.
     - Spot-check three files' diffs.
   - Like any `[mechanical]` step, this one is verified, not read line by line.

## Dependencies

None. `rustfmt` ships with the stable toolchain already in use.

## Out of scope

- `csp: null` (`DEFECTS.md`, its own hardening item).
- Any non-formatting cleanup noticed in the reformatted files. That goes in `DEFECTS.md`.
- A CI or pre-commit hook. The project has no CI, and the conventions advise against large hook stacks.
