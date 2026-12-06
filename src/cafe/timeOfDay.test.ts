import { describe, expect, it } from "vitest";
import { timeOfDay } from "./timeOfDay";

// Built from local parts, so the result doesn't depend on the machine's timezone.
const at = (hour: number, minute = 0) => new Date(2026, 11, 5, hour, minute);

const DEFAULTS = { morningStart: 6, afternoonStart: 12, eveningStart: 17, nightStart: 20 };

describe("timeOfDay", () => {
  it.each([
    [0, "night"], // the small hours belong to the night before
    [5, "night"],
    [6, "morning"],
    [11, "morning"],
    [12, "afternoon"],
    [16, "afternoon"],
    [17, "evening"],
    [19, "evening"],
    [20, "night"],
    [23, "night"],
  ] as const)("hour %i is %s with the default hours", (hour, expected) => {
    expect(timeOfDay(at(hour), DEFAULTS)).toBe(expected);
  });

  it("switches on the hour, not before", () => {
    expect(timeOfDay(at(5, 59), DEFAULTS)).toBe("night");
    expect(timeOfDay(at(6, 0), DEFAULTS)).toBe("morning");
  });

  it("follows the hours set in settings", () => {
    const late = { morningStart: 8, afternoonStart: 13, eveningStart: 18, nightStart: 22 };
    expect(timeOfDay(at(7), late)).toBe("night");
    expect(timeOfDay(at(8), late)).toBe("morning");
    expect(timeOfDay(at(21), late)).toBe("evening");
    expect(timeOfDay(at(22), late)).toBe("night");
  });
});
