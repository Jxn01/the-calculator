import assert from "node:assert/strict";
import { test } from "node:test";
import { LONGEST, hourly } from "../src/hour.ts";
import { DEPTH, MM } from "../src/picture/layout.ts";
import { brow, light } from "../src/picture/light.ts";

test("the page has the light of the picture at every hour", () => {
  for (let quarter = 0; quarter < 96; quarter++) {
    const hour = quarter / 4, { desk, shadow } = hourly(hour), { lamp } = light(hour);
    desk.forEach((value, i) => assert.ok(Math.abs(value - brow(hour)[i]!) <= 2, `the desk at ${hour}: ${desk} and not ${brow(hour)}`));
    const [x, y] = [-lamp[0], lamp[1]].map((way) => way / lamp[2] * DEPTH.top / MM) as [number, number];
    // Seen from above the middle: the body hides a little of it, and the lamp of the night stands near enough to throw it further out.
    const night = hour < 6.12 || hour > 19.82, seen = [Math.sign(x) * Math.max(0, (night ? 1.07 : 0.95) * Math.abs(x) - 9), y + (night ? 2 : -3.5)], long = Math.min(1, LONGEST / Math.hypot(...seen));
    shadow.forEach((value, i) => assert.ok(Math.abs(value - seen[i]! * long) <= 4, `the shadow at ${hour}: ${shadow} and not ${seen.map((v) => v * long)}`));
  }
});
