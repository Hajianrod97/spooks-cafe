import type { Task, TaskProgress } from "../types";
import { SpookFace } from "./SpookFace";
import { hours, weekLabel } from "./week";

export interface MenuProps {
  tasks: Task[];
  progress: Map<number, TaskProgress>;
  activeTaskId: number | null;
  /** During a focus block the running task can't change. */
  locked: boolean;
  onPick: (id: number) => void;
  onEdit: (task: Task) => void;
  onAdd: () => void;
  onSessions: () => void;
}

/** The board's home section: this week's tasks, their progress, and picking what to focus on. */
export function MenuSection({ tasks, progress, activeTaskId, locked, onPick, onEdit, onAdd, onSessions }: MenuProps) {
  const totalDone = tasks.reduce((sum, t) => sum + (progress.get(t.id)?.minutes ?? 0), 0);
  const totalTarget = tasks.reduce((sum, t) => sum + t.weeklyTargetMinutes, 0);

  return (
    <>
      <p className="status">
        {weekLabel(new Date())} · {hours(totalDone)}
        {totalTarget > 0 && ` / ${hours(totalTarget)}`} h
      </p>

      {/* Native radios (visually hidden) keep arrow-key selection and screen-reader semantics. */}
      <ul className={locked ? "menu-items locked" : "menu-items"}>
        {tasks.map((task) => {
          const done = progress.get(task.id);
          const minutes = done?.minutes ?? 0;
          const blocks = done?.pomodoros ?? 0;
          const target = task.weeklyTargetMinutes;
          const active = activeTaskId === task.id;
          // The radio carries the whole row as its name: VoiceOver won't join the row's spans on focus.
          // The unit agrees with the last number spoken: the target when there is one, else the hours done.
          const lastHours = hours(target > 0 ? target : minutes);
          const spoken = `${task.name}, ${hours(minutes)}${target > 0 ? ` of ${hours(target)}` : ""} ${lastHours === 1 ? "hour" : "hours"}, ${blocks} focus ${blocks === 1 ? "block" : "blocks"}`;
          return (
            <li key={task.id} className={active ? "active" : undefined}>
              <label className="item">
                <input
                  type="radio"
                  name="task"
                  className="visually-hidden"
                  aria-label={spoken}
                  checked={active}
                  disabled={locked}
                  onChange={() => onPick(task.id)}
                />
                <span className="dot" style={{ background: task.color }} />
                <span className="name" aria-hidden="true">
                  {task.name}
                </span>
                <span className="leader" aria-hidden="true" />
                <span className="hours" aria-hidden="true">
                  {hours(minutes)}
                  {target > 0 && ` / ${hours(target)}`} h
                </span>
                <span className="count" aria-hidden="true">
                  {blocks}
                  <SpookFace />
                </span>
              </label>
              <button type="button" className="edit" aria-label={`Edit ${task.name}`} onClick={() => onEdit(task)}>
                <svg
                  width="16"
                  height="16"
                  viewBox="0 0 24 24"
                  fill="none"
                  stroke="currentColor"
                  strokeWidth="2"
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  aria-hidden="true"
                >
                  <path d="M4 20h4L19 9l-4-4L4 16v4Z" />
                  <path d="m13.5 6.5 4 4" />
                </svg>
              </button>
              {target > 0 && (
                <div className="chalk-bar" aria-hidden="true">
                  <div style={{ width: `${Math.min(minutes / target, 1) * 100}%`, background: task.color }} />
                </div>
              )}
            </li>
          );
        })}
      </ul>

      <footer>
        <button type="button" className="chalk-button" onClick={onAdd}>
          <svg
            width="16"
            height="16"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="2.4"
            strokeLinecap="round"
            aria-hidden="true"
          >
            <path d="M12 5v14M5 12h14" />
          </svg>
          Add item
        </button>
        <button type="button" className="chalk-button" onClick={onSessions}>
          <svg
            width="16"
            height="16"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="2.2"
            strokeLinecap="round"
            aria-hidden="true"
          >
            <path d="M8 6h12M8 12h12M8 18h12M4 6h.01M4 12h.01M4 18h.01" />
          </svg>
          Sessions
        </button>
      </footer>
    </>
  );
}
