import { describe, expect, it } from "vitest";
import { mochiArt } from "./mochi";
import { SCENES } from "./scenes";
import { COUNTER_POSES } from "./Spook";

describe("mochiArt", () => {
  const asleep = mochiArt("counter", "idle");
  const petted = mochiArt("outside", "break");

  it("shows two different drawings", () => {
    expect(petted).not.toBe(asleep);
  });

  it("is awake only outside on a break, and asleep in every other scene and pose", () => {
    // Both lists come from the code itself, so a new scene or pose is covered without editing this.
    const poses = Object.keys(COUNTER_POSES) as (keyof typeof COUNTER_POSES)[];
    for (const { name } of SCENES) {
      for (const pose of poses) {
        const expected = name === "outside" && pose === "break" ? petted : asleep;
        expect(mochiArt(name, pose), `${name} / ${pose}`).toBe(expected);
      }
    }
  });
});
