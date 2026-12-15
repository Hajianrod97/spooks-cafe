# Timer

A user picks a task, starts a focus block, and the one global timer counts it down, logs it, and starts a break by itself. They can pause, discard, end a break early or carry straight on into the next focus.

## Sub-features

- `timer-focus`: picking a task and pressing Start focus begins a focus block for that task. Last proven: never
- `timer-complete`: a block that runs out is logged as a completed session, pays beans, and the break starts by itself. Last proven: 2026-12-14 98198c1
- `timer-pause`: Pause stops the clock and nothing is logged; Resume carries on. Last proven: never
- `timer-discard`: Discard ends a focus block early, logs the whole minutes done (not a completed block), and goes idle. Last proven: never
- `timer-end-break`: End break during a break goes idle without logging; the next focus waits for a click. Last proven: never
- `timer-continue`: Continue focus during a break ends it and starts the next focus right away. Last proven: never
- `timer-task-lock`: task choice is locked during a focus block and free again in a break. Last proven: never

## How to get to it (user POV)

- The Menu tab lists the tasks; the controls sit on the counter under the hanging chalk sign. The sign shows the phase and the clock.
- The menu bar icon has Start/Pause too, but that is outside the webview and is not driven here.

## Driving it

Preconditions: the README baseline, on the Menu tab (`verify click --role tab --name Menu`).

- **Start** (`timer-focus`). Pick a task, then press Start focus. `verify click --role radio --name-has "LeetCode"` then `verify click --role button --name "Start focus"`. `verify text --css .sign-label` is `Focus`, `verify text --css .caption` is `Brewing · LeetCode`, and `.sign-clock` counts down from `00:25`.
- **Complete** (`timer-complete`). `verify wait --css .sign-label --text reak --timeout 60` (`reak` matches both `Break` and the 4th block's `Long break`). Then `verify sql "select task_id, duration_minutes, completed from sessions"` shows one row, 25 minutes, completed 1; and `verify sql "select amount, reason from bean_ledger"` shows `10 focus`; the shop button reads `Shop, 10 beans`. The caption reads `Coffee break · next up LeetCode`.
- **Pause** (`timer-pause`). `verify click --role button --name Pause`: `.sign-label` is `Paused`, the caption `Paused · LeetCode`, and the button becomes `Resume`. Wait a few seconds and read `.sign-clock` twice: it hasn't moved. `verify click --role button --name Resume`: the label returns to `Focus`. No session row appears.
- **Discard** (`timer-discard`). A discard logs `elapsed seconds / 60` whole minutes, so it needs more than 60 s of focus, and a 25 s fast block can't. Either launch with `--real-time` and wait 61 s, or open the task editor (`tasks.md`, `task-edit`), set Focus (min) to 90, and in the fast run discard after 61 s. `verify click --role button --name Discard`: the sign reads `Ready`, and `select duration_minutes, completed from sessions` shows `1 | 0`. Discarding sooner logs nothing, which is also the rule.
- **End break** (`timer-end-break`). After a block ends, `Pause` at once (the short break is 5 s), then `verify click --role button --name "End break"`: the sign reads `Ready`, `Start focus` is back, and no session row was added.
- **Continue** (`timer-continue`). In a (paused) break, `verify click --role button --name "Continue focus"`: the sign reads `Focus` and the clock restarts at `00:25`.
- **Lock** (`timer-task-lock`). During focus, `verify snap` shows every `radio` task `disabled`. In a break they are expected to be enabled again (the spec says switching is allowed in breaks).
- **Proof** (all). For each, a `shot` before and after the click, a `snap` after, `VERIFY_LOG` for the commands, and the `verify sql` view named above.

## Gotchas

- Short breaks last 5 s and the 4th block of a run gets a 15 s **Long break**. Pause the break immediately to hold it.
- The note prompt that appears during a break has no submit button, so it can't be driven. Test notes through `sessions-edit`.
- A discard needs real minutes: see `timer-discard`.
- The sign's `.sign-label` values: `Ready`, `Focus`, `Paused`, `Break`, `Long break`.
- The chime and notifications can't be observed (see `SKILL.md`): criteria about them stay `[you]`.
