import assert from "node:assert/strict";
import { test } from "node:test";
import { casts } from "../src/casts.ts";

/**
 * The colour of the case in the shadow of the paper, read from the whole picture with the paper at rest: in the middle of the shadow, and at 9.6 and 15.6, when it is
 * narrow, where it is darkest. That of the lamp is narrower than its soft edge. With a card, tools/e2e.mjs compares it with the picture itself.
 */
const PICTURE: Record<number, readonly [number, number, number]> = {
  6.5: [128, 126, 122], 7.5: [120, 113, 105], 8.2: [127, 120, 114], 9.6: [144, 136, 129], 15.6: [133, 124, 112], 17: [130, 122, 112], 18: [128, 120, 113], 19.2: [132, 126, 121],
};

test("on a photograph the shadow of the paper on the case is as grey as in the picture", () => {
  for (const [hour, wanted] of Object.entries(PICTURE)) {
    const { body } = casts(Number(hour));
    // The case is worn and dirty in one place more than in another, so its light differs; what must not differ is the tint.
    assert.ok(Math.abs(body[1]! - wanted[1]!) <= 15, `at ${hour}: ${body} and not ${wanted}`);
    for (const i of [0, 2]) assert.ok(Math.abs(body[i]! - body[1]! - wanted[i]! + wanted[1]!) <= 4, `at ${hour} of another tint: ${body} and not ${wanted}`);
  }
  for (let quarter = 0; quarter < 96; quarter++) {
    const [red, , blue] = casts(quarter / 4).body;
    assert.ok(blue! <= red! + 4, `violet at ${quarter / 4}: ${casts(quarter / 4).body}`);
  }
});
