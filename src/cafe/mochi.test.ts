import { describe, expect, it } from "vitest";
import { mochiArt } from "./mochi";
import { SCENES } from "./scenes";
import { COUNTER_POSES } from "./Spook";
import curledSvg from "../assets/spook/mochi-curled.svg?raw";
import pettedSvg from "../assets/spook/mochi-petted.svg?raw";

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

  // The sizes are typed here and drawn by design/spook/build.mjs; a mismatch squashes the cat.
  it.each([
    ["curled", asleep, curledSvg],
    ["petted", petted, pettedSvg],
  ])("sizes the %s drawing as it was drawn", (_, art, svg) => {
    expect(svg).toContain(`viewBox="0 0 ${art.width} ${art.height}"`);
  });
});
