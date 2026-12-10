import { describe, expect, it } from "vitest";
import { alertNote } from "./alertPermission";

describe("alertNote", () => {
  it("asks while a timer runs and the permission is undecided", () => {
    expect(alertNote("prompt", "focus", false)).toBe("ask");
  });

  it("stays quiet while idle, whatever the permission", () => {
    expect(alertNote("prompt", "idle", false)).toBeNull();
    expect(alertNote("denied", "idle", false)).toBeNull();
  });

  it("stops asking once the user said not now", () => {
    expect(alertNote("prompt", "focus", true)).toBeNull();
  });

  it("says alerts are off after a refusal, even if the question was dismissed", () => {
    expect(alertNote("denied", "focus", false)).toBe("off");
    expect(alertNote("denied", "shortBreak", true)).toBe("off");
  });

  it("says nothing when granted or not yet known", () => {
    expect(alertNote("granted", "focus", false)).toBeNull();
    expect(alertNote(null, "focus", false)).toBeNull();
  });
});
