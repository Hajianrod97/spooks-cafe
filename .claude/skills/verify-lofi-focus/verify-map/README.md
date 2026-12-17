# Verify map

What a verifier needs to drive Spook's Cafe's features the way a user does. `SKILL.md` has the launch, doctor, drive, evidence and cleanup mechanics; these pages have the app-specific paths. Plans name sub-feature IDs (`shop-buy`) in their `[app]` criteria, and each ID's `Last proven:` line says when a verifier run last proved it (`never` until then).

**Who edits what:** feature branches add and edit pages here as their plans need. Only `chore/verify-*` branches change `SKILL.md` and `scripts/`.

## Pages

| Page | Sub-feature IDs |
| --- | --- |
| [timer.md](timer.md) | `timer-focus`, `timer-complete`, `timer-pause`, `timer-discard`, `timer-end-break`, `timer-continue`, `timer-task-lock` |
| [tasks.md](tasks.md) | `task-add`, `task-edit`, `task-archive`, `task-progress`, `sessions-edit` |
| [todos.md](todos.md) | `todo-add`, `todo-tick`, `todo-delete`, `todo-daily-stop` |
| [shop.md](shop.md) | `shop-open`, `shop-buy`, `shop-broke`, `shop-hat`, `shop-decorate` |
| [report.md](report.md) | `report-week`, `report-step`, `report-trends`, `report-empty` |

## The baseline every page starts from

A fresh `launch.sh` (no flags) gives:

- The Counter scene, timer idle (`.sign-label` reads `Ready`, `.sign-clock` `00:00`), the caption `Pick something from the menu below`, and `Start focus` disabled until a task is picked.
- The seven seed tasks (LeetCode 8 h, Job Search 7 h, System Design 4 h, AI Engineering 4 h, Side Projects / OSS 4 h, CS Fundamentals 2 h, Debugging 1 h per week), no sessions, no to-dos, **0 beans**, nothing owned.
- Minutes run as seconds: a focus block is **25 s**, a short break **5 s**, a long break **15 s** (every 4th block). The chime is off.
- **Beans:** `HOME=$PWD/.verify-run/home npm run db:grant-beans` adds 1000 (a precondition, not proof), then `verify reload`: the page only learns of beans written from outside on a reload.

In these pages `verify` means `node .claude/skills/verify-lofi-focus/scripts/verify.mjs`.

## Conventions

- **Click your tab first.** The open chalkboard tab (Menu, To-do, Report) and the Report view (Week, Trends) are remembered in `localStorage`, which for this debug binary is shared with the user's own `tauri dev` runs. The first screen can be any tab: `verify click --role tab --name Menu` (or `To-do`, `Report`) before anything else.
- **Names with counts change** (`Shop, 10 beans`): use `--name-has`. **Row buttons repeat** (`Edit session` per row): scope with `--css`.
- **Pick a task** with the hidden radio: `verify click --role radio --name-has "LeetCode"` (its name is the spoken row, `LeetCode, 0 of 8 hours, 0 focus blocks`).
- **Dialogs** are `dialog[open]`; `verify key Escape` closes them. After closing, `verify wait --css "dialog[open]" --gone`.
- **Enter does not submit a form.** Keys are synthetic, and the browser's implicit form submission needs a trusted key. Click the form's visible submit button (`Save`, `Add`). Forms with no button (the session-note prompt during a break) can't be submitted this way: use the Sessions dialog (`sessions-edit`) for notes.
- **Breaks are short.** A 5 s short break ends before a slow command sequence finishes. Press `Pause` the moment the sign reads `Break` to hold it, then act, then `Resume` or `End break`. The 4th block of a run gets a **Long break**, whose label is `Long break`, not `Break`.
- **Never press Play music, YouTube or Spotify.** It would start real audio or drive the user's Spotify.
- **Seeding by SQL is a precondition.** Proof of an effect always comes from the UI plus a read-only `verify sql` view.
- The tables worth querying: `sessions`, `bean_ledger` (`reason`: focus, todo, target, purchase, backfill), `tasks`, `todos`, `todo_ticks`, `owned_items`, `placements`, `week_targets`, `settings`.
