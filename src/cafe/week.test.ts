import { describe, expect, it } from "vitest";
import { hours } from "./week";

describe("hours", () => {
  it.each([
    [0, 0], // an empty week
    [25, 0.4], // rounds down
    [90, 1.5],
    [480, 8],
  ])("rounds %i minutes to at most one decimal: %f", (minutes, expected) => {
    expect(hours(minutes)).toBe(expected);
  });

  // The Menu radio's spoken label picks "hour" or "hours" with `=== 1`, so a whole hour must be
  // the number 1, not the string "1.0" that toFixed returns.
  it.each([60, 59])("returns a number, so %i minutes is exactly 1", (minutes) => {
    expect(hours(minutes)).toBe(1);
  });
});
