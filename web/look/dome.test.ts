import assert from "node:assert/strict";
import { cpuUsage } from "node:process";
import { test } from "node:test";
import { type Blow, GROUND, Key, STEP, bent, rubber } from "../src/picture/dome.ts";
import { FEEL } from "../src/picture/motion.ts";

const SMALL = [10.6, 16.6] as const, WIDE = [23.3, 16.6] as const, TALL = [10.6, 35.5] as const, SIDE = 0.67, SLOPE = 0.061;
const made = ([w, h]: readonly [number, number]): Key => new Key(w / 2, h / 2, SLOPE, SIDE);
interface Seen { z: number[]; blows: Blow[] }
/** Lets a key go on for so many milliseconds and writes down where it was after each tenth of one. */
function run(k: Key, ms: number, seen: Seen = { z: [], blows: [] }): Seen {
  k.heard = (b) => { seen.blows.push(b); };
  for (let i = 0; i < ms * 10; i++) { k.run(0.1); seen.z.push(k.z); }
  return seen;
}
const tap = (k: Key, ms: number, time = 54, x = 0, y = 0): Seen => { k.press(x, y, time); k.lift(ms); return run(k, 500); };
const motion = (k: Key): number => k.mass * k.vz ** 2 / 2 + k.turnX * k.vp ** 2 / 2 + k.turnY * k.vq ** 2 / 2;
const hard = (s: Seen, what: string): number => Math.max(0, ...s.blows.filter((b) => b.what === what).map((b) => b.speed));

test("the rubber gives way after a third, and gives back less than it took, as measured keys do", () => {
  // A probe goes slowly down and up again. A keyboard's rubber dome, measured in the same way: the hump at 0.38 of the travel, half of the force gone
  // after it, and 62 % of the work given back. The key here starts with its dome a little pressed, so its hump comes a little earlier.
  const down: number[] = [], back: number[] = [];
  let s = 0;
  for (let i = 0; i <= 2900; i++) { s = bent(s, 0.001); down.push(rubber(i / 1000, s)); }
  for (let i = 2900; i >= 0; i--) { s = bent(s, -0.001); back.push(rubber(i / 1000, s)); }
  const hump = down.indexOf(Math.max(...down)), dip = Math.min(...down.slice(hump));
  assert.ok(hump > 740 && hump < 1050, `${hump}`);
  assert.ok(down[hump]! > 0.55 && down[hump]! < 0.65);
  assert.ok(1 - dip / down[hump]! > 0.4 && 1 - dip / down[hump]! < 0.6, "it snaps as keypads are made to");
  const work = (a: number[]): number => a.reduce((p, q) => p + q, 0) / 1000;
  assert.ok(work(back) / work(down) > 0.55 && work(back) / work(down) < 0.7, `${work(back) / work(down)}`);
});

test("a tap feels as it was chosen: 67 ms down, 81 ms up", () => {
  const { z } = tap(made(SMALL), 35, FEEL), deepest = z.indexOf(Math.max(...z)), at = (d: number): number => z.findIndex((v) => v > d) / 10, back = (d: number): number => z.findIndex((v, i) => i > deepest && v < d) / 10;
  const is = [at(1.05), at(GROUND - 0.02), back(GROUND - 0.1), back(GROUND / 2), back(0.02)], should = [37, 67, 88, 126, 147];
  is.forEach((v, i) => { assert.ok(Math.abs(v - should[i]!) < 2, `gives way, ground, leaves, half, top: ${is} and not ${should} ms`); });
  // What a screen with 60 pictures a second shows of it, in millimetres, if the first comes 8 ms after the touch.
  [0.17, 0.69, 1.27, 2.35, 2.9, 2.74, 2.25, 1.55, 0.29, 0].forEach((v, i) => { const now = z[Math.round(80 + i * 1000 / 6)]!; assert.ok(Math.abs(now - v) < 0.08, `${now} and not ${v} mm in picture ${i + 1}`); });
});

test("a finger presses first, slower and slower until the dome gives way, then the key falls", () => {
  for (const [time, least, most] of [[50, 55, 68], [54, 60, 72], [58, 64, 78]] as const) {
    const k = made(SMALL), { z, blows } = tap(k, 300, time), at = (d: number): number => z.findIndex((v) => v > d) / 10, hump = at(1.05), ground = at(GROUND - 0.02);
    assert.ok(ground > least && ground < most, `${ground} ms`);
    assert.ok(hump > 0.48 * ground && hump < 0.65 * ground, `${hump} of ${ground} ms for the first third of the way`);
    assert.ok(z[50]! > 0.02, "it is on its way at once");
    assert.ok(hard({ z, blows }, "ground") > 0.02, "and a blow is heard");
  }
});

test("a key that is held stays on the ground", () => {
  for (const size of [SMALL, WIDE, TALL]) for (const x of [-0.9, 0, 0.1, 0.5]) for (const y of [-0.9, 0, 0.6]) for (const time of [50, 54, 58]) {
    const k = made(size);
    k.press(x * size[0] / 2, y * size[1] / 2, time);
    const { z } = run(k, 400), deep = k.z + Math.abs(k.p) * size[0] / 2 + Math.abs(k.q) * size[1] / 2;
    assert.ok(Math.abs(deep - GROUND) < 0.06, `${deep}`);
    assert.ok(k.still, `and rests under the finger, at ${x}, ${y}`);
    assert.ok(Math.abs(z.at(-1)! - z.at(-1500)!) < 0.02);
  }
});

test("let go, the dome holds it for a moment and throws it, and it shivers against its upper stop", () => {
  const k = made(SMALL);
  k.press(0, 0, 54); run(k, 200); k.lift(0);
  const { z, blows } = run(k, 300), leaves = z.findIndex((v) => v < GROUND - 0.1) / 10, up = z.findIndex((v) => v < 0.02) / 10;
  assert.ok(leaves > 10 && leaves < 40, `${leaves} ms`); assert.ok(up > 70 && up < 110, `${up} ms`);
  assert.ok(blows.some((b) => b.what === "top" && b.speed > 0.015));
  const again = Math.max(...z.slice(up * 10 + 5));
  assert.ok(again > 0.002 && again < 0.25, `${again} mm`);
  assert.deepEqual([k.z, k.p, k.q, k.still], [0, 0, 0, true]);
});

test("however short the tap, the stroke is a whole one", () => {
  for (const size of [SMALL, WIDE, TALL]) for (const ms of [0, 10, 35, 60]) for (const time of [50, 54, 58]) {
    const k = made(size), { z } = tap(k, ms, time), deepest = z.indexOf(Math.max(...z));
    assert.ok(z[deepest]! > GROUND - 0.02, `${z[deepest]} mm`);
    for (let i = 1; i < z.length; i++) assert.ok(i < deepest ? z[i]! > z[i - 1]! - 0.02 : z[i]! < z[i - 1]! + 0.02, "and never turns round on the way");
  }
});

test("a finger takes up a key wherever it is on its way up, with the speed it has", () => {
  for (let wait = 100; wait < 180; wait += 7) {
    const k = made(SMALL);
    k.press(0, 0, 54); k.lift(35); run(k, wait);
    const before = k.z;
    k.press(1, 2, 54, 0.4); k.lift(35);
    const { z } = run(k, 300), ground = z.length - 1 - [...z].reverse().findIndex((v) => v > GROUND - 0.5), low = Math.min(...z.slice(0, ground));
    assert.ok(Math.abs(z[0]! - before) < 0.03, "no jump");
    assert.ok(low <= GROUND / 2 + 0.02, `it has risen half the way: ${low}`);
    assert.ok(Math.max(...z.slice(z.indexOf(low))) > GROUND - 0.5);
    assert.ok(k.still && k.z === 0);
  }
});

test("a held key that is let go and pressed again at once comes up and goes down again", () => {
  const k = made(WIDE);
  k.press(-9, 0, 54); run(k, 400);
  assert.ok(k.still && k.p < 0);
  k.lift(0); k.press(9, 0, 54);
  const { z } = run(k, 400);
  assert.ok(Math.min(...z) < GROUND * 0.52, `${Math.min(...z)}`);
  assert.ok(k.still && k.p > 0, "under the other end now");
});

test("a long key that is hit at its end rocks: that end lands first", () => {
  for (const [size, x, y] of [[WIDE, 9, 0], [WIDE, -9, 0], [TALL, 0, 14], [TALL, 0, -14]] as const) {
    const k = made(size), { blows } = tap(k, 90, 54, x, y), ground = blows.filter((b) => b.what === "ground");
    assert.ok(ground[0]!.x * x + ground[0]!.y * y > 0, "the end under the finger");
    const other = ground.find((b) => b.x * x + b.y * y < 0);
    if (other) assert.ok(other.at - ground[0]!.at > 0.3, `${other.at - ground[0]!.at} ms later`);
  }
  const middle = made(WIDE); middle.press(0, 0, 54);
  let most = 0;
  for (let i = 0; i < 1000; i++) { middle.run(0.1); most = Math.max(most, Math.abs(middle.p)); }
  assert.ok(most < 1e-9, "in the middle it does not");
});

test("it leans no more than its guide lets it", () => {
  for (const size of [SMALL, WIDE, TALL]) for (let i = 0; i < 40; i++) {
    const k = made(size), a = i * 2.4;
    k.press(Math.cos(a) * size[0] / 2, Math.sin(a) * size[1] / 2, 20 + 2 * i); k.lift(30 + i);
    for (let t = 0; t < 2500; t++) {
      k.run(0.1);
      assert.ok(Math.abs(k.p) <= SLOPE + 1e-9 && Math.abs(k.q) <= SLOPE + 1e-9 && Math.abs(k.p) * size[0] / 2 + Math.abs(k.q) * size[1] / 2 <= SIDE + 1e-9);
      assert.ok(k.z > -0.1 && k.z < GROUND + 0.15, `${k.z}`);
    }
  }
});

test("energy never grows, and it always comes to rest", () => {
  // The steps are not infinitely small: they err by less than a hundredth.
  for (const size of [SMALL, WIDE, TALL]) for (let i = 0; i < 60; i++) {
    const k = made(size), r = (n: number): number => Math.sin(i * 12.9898 + n * 78.233);
    k.vz += r(1) * 0.8; k.vp += r(2) * 0.1; k.vq += r(3) * 0.06; k.still = false;
    const first = motion(k);
    let most = 0, ms = 0;
    for (; !k.still && ms < 1000; ms += STEP) { k.run(STEP); most = Math.max(most, motion(k)); }
    assert.ok(most <= first * 1.01, `${most / first} times what it was given`);
    assert.ok(ms < 400, `${ms} ms`);
    assert.equal(k.z, 0);
  }
  // What the dome has stored while the key was held is all that the key can get back.
  const k = made(SMALL);
  k.press(0, 0, 50); run(k, 200); k.lift(0);
  let most = 0;
  for (let i = 0; i < 2000; i++) { k.run(0.05); most = Math.max(most, motion(k)); }
  assert.ok(most < 0.45, `${most} millijoules`);
});

test("time in many pieces or in few is the same movement", () => {
  const a = made(WIDE), b = made(WIDE);
  for (const k of [a, b]) { k.press(6, 3, 54); k.lift(55); }
  for (let i = 0; i < 240; i++) { a.run(1000 / 240); if (i % 4 === 3) { b.run(1000 / 60); assert.ok(Math.abs(a.z - b.z) < 0.02 && Math.abs(a.p - b.p) < 0.002, `${a.z} ${b.z}`); } }
});

test("a key costs little", () => {
  const k = made(SMALL);
  // The best of four, in time of the processor and not of the clock, so that a busy machine does not count.
  const each = Math.min(...[1, 2, 3, 4].map(() => {
    const start = cpuUsage();
    for (let i = 0; i < 50; i++) { k.press(1, 2, 54); k.lift(60); k.run(300); }
    const { user, system } = cpuUsage(start);
    return (user + system) / 1000 / 50;
  }));
  assert.ok(each < 1.5, `${each} ms for a whole stroke`);
});
