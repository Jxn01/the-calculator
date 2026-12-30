import assert from "node:assert/strict";
import { test } from "node:test";
import { hourly } from "../src/hour.ts";
import { KEYS, frame } from "../src/picture/layout.ts";
import { COMMA, HELD, HOURS, PAD, type Name, ROLL, SHOTS, cellOf, choose, fills, named, nearest, rollOf } from "../src/shots.ts";

test("a photograph is in the light of the hour, and its shadow lies nearly where it should", () => {
  for (let hour = 0; hour < 24; hour += 0.05) {
    const now = hourly(hour), then = hourly(nearest(hour));
    assert.equal(then.lamp, now.lamp, `${hour}`);
    // While the sun comes over the sill, and while it goes, its shadows race for some minutes.
    if (hour > 6.05 && hour < 6.3 || hour > 19.75 && hour < 19.9) continue;
    const far = Math.hypot(then.shadow[0]! - now.shadow[0]!, then.shadow[1]! - now.shadow[1]!);
    assert.ok(far < 26, `at ${hour.toFixed(2)} the shadow would jump by ${far.toFixed(0)}`);
  }
});

test("every window has the smallest photograph that fills it and is sharp in it", () => {
  const sizes: [string, [number, number, number][]][] = [
    ["phone", [[390, 844, 3], [390, 664, 3], [320, 568, 2], [344, 882, 2.5], [430, 932, 3], [412, 915, 2.6]]],
    ["wide", [[1280, 720, 1], [1920, 1022, 1], [1366, 650, 1], [844, 390, 3], [932, 430, 3], [1020, 1000, 1], [2560, 1300, 1]]],
    ["tall", [[768, 1024, 2], [1024, 1366, 2], [1000, 1010, 1], [1200, 1600, 1]]],
    ["large", [[3840, 2045, 1], [1920, 1022, 2], [3440, 1300, 1.5], [1180, 820, 2]]],
  ];
  for (const [name, windows] of sizes) for (const size of windows) for (const bottom of [0, 34]) {
    const place = frame(size[0], size[1], bottom);
    assert.equal(choose(place, size), name, `${size}`);
    assert.ok(fills(name as "wide", place, size, 1.2), `${size}`);
  }
});

test("a window larger than any photograph gets the largest", () => {
  assert.equal(choose(frame(5120, 1300), [5120, 1300, 1]), "large");
  assert.equal(choose(frame(300, 1200), [300, 1200, 2]), "tall");
});

test("the photograph of the held keys has room for every one of them, for the comma, and for the light on the tape", () => {
  for (const name of KEYS) {
    const { x, y, width, height } = cellOf(name);
    assert.ok(x >= PAD.x && y >= PAD.y && x + width <= PAD.x + PAD.width && y + height <= PAD.y + PAD.height, name);
  }
  const { width, height } = cellOf(".");
  assert.ok(COMMA.x >= PAD.x + PAD.width && COMMA.x + width <= HELD.x + HELD.width);
  for (const name of Object.keys(SHOTS) as Name[]) {
    const roll = rollOf(name);
    assert.ok(ROLL.x + roll.width / ROLL.times <= HELD.x + HELD.width && ROLL.y >= COMMA.held + height && ROLL.y + roll.height / ROLL.times <= HELD.y + HELD.height, `the light on the tape, ${name}`);
  }
  assert.ok(COMMA.up >= HELD.y && COMMA.up + height <= COMMA.held && COMMA.held + height <= HELD.y + HELD.height);
});

test("no two photographs have the same name", () => {
  const names = HOURS.flatMap((hour) => (Object.keys(SHOTS) as Name[]).flatMap((shot) => [named(shot, hour, false), named(shot, hour, true)]));
  assert.equal(new Set(names).size, names.length);
});
