import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import type { Task, TaskProgress } from "../types";
import { MenuSection } from "./MenuSection";

const task = (id: number, name: string, weeklyTargetMinutes: number): Task => ({
  id,
  name,
  color: "#88aa99",
  weeklyTargetMinutes,
  totalTargetMinutes: null,
  focusMinutes: null,
  shortBreakMinutes: null,
  longBreakMinutes: null,
  archived: false,
});

const tasks = [task(1, "LeetCode", 480), task(2, "Debugging", 120), task(3, "Reading", 0)];
const progress = new Map<number, TaskProgress>([
  [1, { taskId: 1, minutes: 90, pomodoros: 3, allTimeMinutes: 0 }],
  [2, { taskId: 2, minutes: 25, pomodoros: 1, allTimeMinutes: 0 }],
  [3, { taskId: 3, minutes: 120, pomodoros: 0, allTimeMinutes: 0 }],
]);

const html = renderToStaticMarkup(
  <MenuSection
    tasks={tasks}
    progress={progress}
    activeTaskId={null}
    locked={false}
    onPick={() => {}}
    onEdit={() => {}}
    onAdd={() => {}}
    onSessions={() => {}}
  />,
);

// VoiceOver doesn't join a row's separate spans into one name when the radio gets focus, so the
// radio carries the whole row as its own name.
const radioNames = [...html.matchAll(/<input[^>]*type="radio"[^>]*>/g)].map(
  (m) => m[0].match(/aria-label="([^"]*)"/)?.[1],
);

describe("MenuSection task radios", () => {
  it("name the task, hours against the target, and the block count", () => {
    expect(radioNames[0]).toBe("LeetCode, 1.5 of 8 hours, 3 focus blocks");
  });

  it("say 'focus block' for exactly one", () => {
    expect(radioNames[1]).toBe("Debugging, 0.4 of 2 hours, 1 focus block");
  });

  it("leave out the target when the task has none", () => {
    expect(radioNames[2]).toBe("Reading, 2 hours, 0 focus blocks");
  });

  it("don't leave an aria-label on a span, which has no role to name", () => {
    expect(html).not.toMatch(/<span[^>]*aria-label=/);
  });
});

// The unit follows the last number spoken: the target when there is one, else the hours done.
const namesFor = (rows: [name: string, targetMinutes: number, doneMinutes: number, blocks: number][]) => {
  const markup = renderToStaticMarkup(
    <MenuSection
      tasks={rows.map(([name, target], i) => task(i + 1, name, target))}
      progress={
        new Map(
          rows.map(([, , minutes, pomodoros], i) => [i + 1, { taskId: i + 1, minutes, pomodoros, allTimeMinutes: 0 }]),
        )
      }
      activeTaskId={null}
      locked={false}
      onPick={() => {}}
      onEdit={() => {}}
      onAdd={() => {}}
      onSessions={() => {}}
    />,
  );
  return [...markup.matchAll(/<input[^>]*type="radio"[^>]*>/g)].map((m) => m[0].match(/aria-label="([^"]*)"/)?.[1]);
};

describe("MenuSection task radios at exactly one hour", () => {
  it("say 'hour' when the last number is exactly 1", () => {
    expect(
      namesFor([
        ["Solo", 0, 60, 2],
        ["Hour", 60, 60, 2],
        ["Short", 60, 25, 1],
      ]),
    ).toEqual([
      "Solo, 1 hour, 2 focus blocks",
      "Hour, 1 of 1 hour, 2 focus blocks",
      "Short, 0.4 of 1 hour, 1 focus block",
    ]);
  });

  it("keep 'hours' when only the hours done is 1", () => {
    expect(namesFor([["Writing", 120, 60, 2]])).toEqual(["Writing, 1 of 2 hours, 2 focus blocks"]);
  });
});
