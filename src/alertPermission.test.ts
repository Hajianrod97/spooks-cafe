import { describe, expect, it } from "vitest";
import { alertNote } from "./alertPermission";

describe("alertNote", () => {
  it("asks while a timer runs and the permission is undecided", () => {
    expect(alertNote("prompt", "focus", false, false)).toBe("ask");
  });

  it("stays quiet while idle, whatever the permission", () => {
    expect(alertNote("prompt", "idle", false, false)).toBeNull();
    expect(alertNote("denied", "idle", false, false)).toBeNull();
  });

  it("stops asking once the user said not now", () => {
    expect(alertNote("prompt", "focus", true, false)).toBeNull();
  });

  it("says alerts are off after a refusal, even if the question was dismissed", () => {
    expect(alertNote("denied", "focus", false, false)).toBe("off");
    expect(alertNote("denied", "shortBreak", true, false)).toBe("off");
  });

  it("says alerts are off after the dialog was declined, though Android still calls it a prompt", () => {
    expect(alertNote("prompt", "focus", false, true)).toBe("off");
  });

  it("forgets a decline once the permission is granted in Android's settings", () => {
    expect(alertNote("granted", "focus", false, true)).toBeNull();
  });

  it("stays quiet while idle even after a decline", () => {
    expect(alertNote("prompt", "idle", false, true)).toBeNull();
  });

  it("says nothing when granted or not yet known", () => {
    expect(alertNote("granted", "focus", false, false)).toBeNull();
    expect(alertNote(null, "focus", false, false)).toBeNull();
  });
});
