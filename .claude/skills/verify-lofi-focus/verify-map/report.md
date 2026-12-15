# Report

The chalkboard's Report tab shows how the week went, read-only: hours focused per task against target, to-dos done, and a Trends view over the last 16 weeks. Editing stays in the Sessions dialog.

## Sub-features

- `report-week`: the Week view shows the current week's totals for the sessions that were logged. Last proven: never
- `report-step`: the Previous week / Next week buttons step between weeks that have data. Last proven: never
- `report-trends`: the Trends view shows the heatmap, per-task bars, streaks and insights. Last proven: never
- `report-empty`: a week with nothing logged says so. Last proven: never

## How to get to it (user POV)

- Chalkboard tab `Report`. Under it, two pills, `Week` (default) and `Trends`.

## Driving it

Preconditions: the README baseline, on the Report tab (`verify click --role tab --name Report`). `report-week` and `report-trends` need one completed block (`timer.md`, `timer-complete`); do it first, then come back to the Report tab.

- **Week** (`report-week`). After one completed 25 s block on LeetCode, `verify click --role radio --name Week`. `verify snap --css '[role=tabpanel]'` and `verify shot` show the headline and the per-task chart; the figures must agree with `verify sql "select task_id, sum(duration_minutes) from sessions where completed = 1 group by task_id"` (25 minutes is about 0.4 h of LeetCode's 8 h target).
- **Step** (`report-step`). The buttons `Previous week` and `Next week` are `disabled` when there is no earlier or later week with data (on a fresh run both are). To exercise stepping, a past week must hold a session: back-date one with `sqlite3` on the run's database (`update sessions set started_at = started_at - 7*86400 where id = 1`; a precondition, not proof), `verify reload`, then `verify click --role button --name "Previous week"` and check the week label changes and that a `This week` link appears; `verify click --role button --name "Next week"` returns.
- **Trends** (`report-trends`). `verify click --role radio --name Trends`. `verify shot` shows the heatmap (an element labelled `Focus per day over the last 16 weeks. Arrow keys pick a day.`), the per-task bars, `Streaks` and `Insights` sections: `verify snap --css '[role=tabpanel]'`.
- **Empty** (`report-empty`). On the baseline (no sessions), `verify shot` shows Spook's face and `Nothing brewed this week` in the Week view, and `Nothing brewed yet` in Trends.
- **Proof** (all). `shot` of each view, `snap` of the panel, and the `sessions` aggregate query above.

## Gotchas

- Charts are drawn in chalk with no text for every figure; a screenshot is the main evidence, so compare it with the SQL totals.
- The Week/Trends choice is remembered across launches in the shared `localStorage` (see README): click the one you need.
- A session counts toward the week it started in; back-dating by SQL moves it between weeks, which is a precondition, not proof of anything else.
- The heatmap picks a day with the arrow keys or by hover and click. Hover is not exercised by this client, and whether synthetic arrow keys pick a day is untested: say so in the evidence rather than assume.
