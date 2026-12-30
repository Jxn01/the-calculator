import assert from "node:assert/strict";
import { test } from "node:test";
import { cost, slower } from "./cost.ts";

/** A computer that needs so many times as long for everything. The clock moves only when something works. */
function computer(times: number | (() => number)) {
  let now = 0;
  const takes = (ms: number) => () => { now += ms * (typeof times === "number" ? times : times()); };
  return { clock: () => now, takes, yard: (ms: number) => takes(ms) };
}

test("work costs the same on a slow computer as on a quick one, and more when there is more of it", () => {
  for (const times of [1, 1.7, 4.5, 30]) {
    const { clock, takes, yard } = computer(times);
    assert.ok(Math.abs(cost(takes(2), 3, { clock, yardstick: yard(5), there: 5 }) - 2) < 1e-9, `${times}`);
    assert.ok(Math.abs(cost(takes(6), 3, { clock, yardstick: yard(5), there: 5 }) - 6) < 1e-9, `${times}`);
  }
});

test("a quicker computer makes no limit stricter, and nothing cheaper than it is there", () => {
  const { clock, takes, yard } = computer(0.25);
  assert.equal(slower({ clock, yardstick: yard(5), there: 5 }), 1);
  assert.equal(cost(takes(2), 3, { clock, yardstick: yard(5), there: 5 }), 0.5);
});

test("the cheapest try counts, so one that was disturbed does not", () => {
  let tries = 0;
  const { clock, takes, yard } = computer(1);
  assert.equal(cost(() => { takes(tries++ === 1 ? 2 : 50)(); }, 3, { clock, yardstick: yard(5), there: 5 }), 2);
  assert.equal(tries, 3);
});

test("this computer can be measured", () => {
  const now = slower();
  assert.ok(now >= 1 && now < 1000, `${now}`);
});
