# Tasks and sessions

A user keeps a list of tasks with weekly targets, edits them in the app, archives the ones they're done with, sees this week's progress per task, and can edit the sessions that were logged.

## Sub-features

- `task-add`: Add item creates a task that appears in the Menu list. Last proven: never
- `task-edit`: Edit changes a task's name, targets and Pomodoro override. Last proven: never
- `task-archive`: Archive hides a task from the list but keeps its logged time. Last proven: never
- `task-progress`: each task's row shows this week's hours against its target, and a block count. Last proven: 2026-12-17 ed374ac
- `sessions-edit`: a logged session's task, minutes or note can be edited in the Sessions dialog. Last proven: never

## How to get to it (user POV)

- Menu tab: `Add item` (new task), `Edit <task name>` (pencil on each row), `Sessions` (this week's sessions).

## Driving it

Preconditions: the README baseline, on the Menu tab. `sessions-edit` and `task-progress` need one completed block first (`timer.md`, `timer-complete`).

- **Add** (`task-add`). `verify click --role button --name "Add item"`, then `verify type --role textbox --name Name "Reading group"` and `verify type --role spinbutton --name "Weekly target (h)" 3`, then `verify click --role button --name Save`. A button `Edit Reading group` appears in the list, and `verify sql "select name, weekly_target_minutes, archived from tasks where name = 'Reading group'"` shows `180 | 0`.
- **Edit** (`task-edit`). `verify click --role button --name "Edit LeetCode"`, change the weekly target, Save. The row's target changes (`0 / 5 h`) and `tasks.weekly_target_minutes` is 300. The Focus (min), Short break and Long break fields are the Pomodoro override: `verify type --role spinbutton --name "Focus (min)" 90`.
- **Archive** (`task-archive`). Edit the task, `verify click --role button --name Archive`, then `verify click --role button --name-has "Archive — logged time is kept"`. The row disappears; `tasks.archived` is 1 and its sessions remain. Archive is disabled (with a hint) during that task's own focus block.
- **Progress** (`task-progress`). After one completed 25 s block on LeetCode, `verify snap` on the Menu tab shows its row; `verify shot` shows hours and the block count; `select sum(duration_minutes), count(*) from sessions where completed = 1` agrees (25 minutes, 1 block).
- **Edit a session** (`sessions-edit`). `verify click --role button --name Sessions`, then scope to the row: `verify click --css "dialog[open] .session:first-of-type button[aria-label='Edit session']"` (the list is newest first). `verify type --css "dialog[open] input[placeholder='Note (optional)']" "wrote the verify map"` and `verify click --role button --name Save`. `verify sql "select id, note from sessions order by id desc limit 1"` shows the note.
- **Proof** (all). A `shot` of the dialog before saving and of the list after, `snap` of both, and the `sql` views above.

## Gotchas

- The task editor's colour swatches have no accessible name: leave the default colour.
- `Edit session` / `Delete session` repeat per row; scope with `.session:first-of-type` (one day's group) or `:nth-of-type`.
- The editor's fields have names from their labels (`Name`, `Weekly target (h)`, `Long-term total (h)`, `Focus (min)`, `Short break`, `Long break`); the Sessions edit form's minutes field has no name: use `dialog[open] input.minutes`.
- A `<select>` (the session form's task picker) has no command in `verify.mjs`. Clicking one of its `<option>` elements may select it; that is untested, so check with `snap` that the value changed.
- Enter doesn't submit: press the `Save` button.
