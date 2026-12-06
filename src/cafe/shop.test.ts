import { describe, expect, it } from "vitest";
import { SCENES } from "./scenes";
import { CATALOGUE, hatArt } from "./shop";
import { COUNTER_POSES } from "./Spook";

describe("hatArt", () => {
  // Hat overlays are drawn by design/spook/build.mjs, one per hat, scene and pose. A hat that's
  // sold but missing a drawing would show Spook bare, with no error.
  it("has a drawing for every hat in every scene and pose", () => {
    const hats = CATALOGUE.filter((item) => item.kind === "hat");
    expect(hats.length, "the catalogue should list at least one hat").toBeGreaterThan(0);

    const poses = Object.keys(COUNTER_POSES) as (keyof typeof COUNTER_POSES)[];
    const missing: string[] = [];
    for (const hat of hats) {
      for (const { name } of SCENES) {
        for (const pose of poses) {
          if (!hatArt(hat.id, name, pose)) missing.push(`${hat.id} / ${name} / ${pose}`);
        }
      }
    }
    expect(missing).toEqual([]);
  });

  it("returns nothing for a hat that doesn't exist", () => {
    expect(hatArt("no-such-hat", "counter", "idle")).toBeUndefined();
  });
});
