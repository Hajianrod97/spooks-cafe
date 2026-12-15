# To-do list

A user keeps a plain checklist on the chalkboard, written in chalk: one-time items that carry over until done, and daily items that come back unticked every morning. Ticking an item can earn beans.

## Sub-features

- `todo-add`: the New to-do dialog adds a one-time or daily item, optionally tagged with a task. Last proven: never
- `todo-tick`: ticking an item strikes it through and records the tick; a tick can pay 2 beans. Last proven: never
- `todo-delete`: deleting a one-time item removes it straight away but keeps its ticks. Last proven: never
- `todo-daily-stop`: deleting a daily item first asks inline (Stop / Keep) because it stops every future day. Last proven: never

## How to get to it (user POV)

- Chalkboard tab `To-do`, then `Add to-do` below the list. Items are grouped Daily, then Today.

## Driving it

Preconditions: the README baseline, on the To-do tab (`verify click --role tab --name "To-do"`).

- **Add** (`todo-add`). `verify click --role button --name-has "Add to-do"`, `verify wait --css "dialog[open]"`. The dialog heading is `New to-do`. `verify type --role textbox --name "To-do" "write the verify skill"`; the `Add` button starts disabled and enables once text is typed. Choose a kind with `verify click --role radio --name-has "Daily"` (or `One-time`, the default). `verify click --role button --name Add`. The dialog closes and the item is listed; `verify sql "select id, text, task_id, done_at from todos"` shows it with `done_at` empty.
- **Tick** (`todo-tick`). `verify click --role checkbox --name-has "write the verify skill"`. The row is struck through (`verify shot`), `todos.done_at` is set, and `verify sql "select * from todo_ticks"` has a row. Whether it paid: `verify sql "select amount, reason from bean_ledger where reason = 'todo'"`.
- **Delete** (`todo-delete`). On a one-time item: `verify click --role button --name 'Delete "write the verify skill"'`. The item leaves the list at once; its `todo_ticks` rows remain.
- **Stop a daily** (`todo-daily-stop`). On a daily: `verify click --role button --name 'Stop repeating "<text>"'`. The row turns into `Stop repeating “<text>”?` with two buttons: `verify click --role button --name Keep` leaves it, `verify click --role button --name Stop` removes it.
- **Proof** (all). `shot` of the list before and after each action, `snap` with `--css '[role=tabpanel]'`, and the `todos` / `todo_ticks` / `bean_ledger` views.

## Gotchas

- **A tick pays 2 beans only if the item was added at least 5 minutes before the tick**, and at most 10 paying ticks per local day. A fresh run ticks immediately, so it pays nothing: that is correct. To prove the payment, back-date the item first with `sqlite3` on the run's database (a precondition, not proof): `sqlite3 .verify-run/home/Library/Application\ Support/Lofi\ Focus/lofi-focus-dev.db "update todos set created_at = created_at - 600"`, then tick, then `verify sql` the ledger.
- The Tag selector is a `<select>`, which `verify.mjs` has no command for; leave it on `No tag` or try clicking its `<option>` (untested).
- Quotes in the delete button's name are plain `"`: pass the whole name in single quotes as above.
- Enter does not submit the dialog: press the `Add` button.
