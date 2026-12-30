import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { cpuUsage } from "node:process";
import { test } from "node:test";
import { GROUND, Key } from "../src/picture/dome.ts";
import { KEYS } from "../src/picture/layout.ts";
import { FEEL } from "../src/picture/motion.ts";
import type { Line } from "../src/picture/paper.ts";
import { LEANS } from "../src/picture/measures.ts";
import { ahead } from "../src/sound/ahead.ts";
import { Keys, type KeyTakes } from "../src/sound/keys.ts";
import { Printer, type PrinterTakes } from "../src/sound/printer.ts";
import { RATE, told, type Takes } from "../src/sound/takes.ts";

const ms = RATE / 1000, SMALL = [5.3, 8.3] as const, WIDE = [11.65, 8.3] as const;
const key = ([w, h]: readonly [number, number] = SMALL): Key => new Key(w, h, LEANS.slope, LEANS.side);
/** Chance that is the same each time, so that a test does not fail on some days only. */
function dice(seed = 1): () => number { let s = seed; return () => { s = (s * 16807) % 2147483647; return s / 2147483647; }; }
const file = (name: string): Uint8Array => readFileSync(new URL(`../sound/${name}`, import.meta.url));
const keysOf = (name: string): KeyTakes & { loud: number } => told<KeyTakes>(file(name)), printerOf = (): PrinterTakes & { loud: number } => told<PrinterTakes>(file("printer.mp3"));
/** In place of a recording: silence with a 1 wherever the file says that something is loudest. */
function clicks<T>(about: T & { loud: number }, peaks: readonly number[]): Takes<T> {
  const data = new Float32Array(Math.max(...peaks) + RATE);
  for (const at of peaks) data[at] = 1;
  return { data, about };
}
const peaksIn = (a: Float32Array, over = 0.1): number[] => [...a].flatMap((v, i) => (v > over ? [i / ms] : []));

test("what is heard is what the key then does", () => {
  for (const [size, x, y] of [[SMALL, 0, 0], [SMALL, 2, -3], [WIDE, -9, 3]] as const) {
    const k = key(size);
    k.press(x, y, FEEL);
    const down = ahead(k), real: { what: string; at: number; speed: number }[] = [];
    let t = 0;
    k.heard = ({ what, speed }) => { real.push({ what, at: t + k.gone, speed }); };
    for (; t < 35; t++) k.run(1);
    k.lift(0);
    const rest = ahead(k);
    for (; t < 300; t++) k.run(1);
    const hardest = (what: string, from: number): { at: number; speed: number } => real.filter((s) => s.what === what && s.at > from).reduce((a, b) => (b.speed > a.speed ? b : a));
    const ground = hardest("ground", 0), top = hardest("top", 90);
    for (const [plan, late] of [[down, 0], [rest, 35]] as const) assert.ok(Math.abs(plan.ground!.at + late - ground.at) < 0.4, `${plan.ground!.at + late} and ${ground.at} ms`);
    assert.equal(down.top, null, "a finger that stays keeps it down");
    assert.ok(Math.abs(rest.top!.at + 35 - top.at) < 0.4);
    assert.equal(k.z, 0, "and looking ahead has not moved the key");
  }
});

test("beside its middle a key lands corner by corner: the hardest is heard, and that it has landed is told from the first on", () => {
  const k = key(WIDE), real: { at: number; speed: number }[] = [];
  k.press(3.5, 0, FEEL);
  const { at, speed } = ahead(k).ground!, copy = k.copy();
  let t = 0;
  copy.heard = ({ what, speed }) => { if (what === "ground") real.push({ at: t + copy.gone, speed }); };
  for (; t < 150; t++) copy.run(1);
  const first = real[0]!.at;
  assert.ok(first < at - 10, `${first} and ${at}`);
  assert.equal(speed, Math.max(...real.map((s) => s.speed)));
  // Looked at a while ago or just now: the same.
  for (let now = 40; now < 90; now += 2.5) for (const ago of [0, 7.3, 25]) {
    const seen = k.copy(); seen.run(now - ago);
    assert.equal(ahead(seen, ago).landed, now > first, `${now} ms, looked at ${ago} ms ago, lands after ${first}`);
  }
});

test("under a finger that has just come a key trembles against its case, but that is no return", () => {
  for (const size of [SMALL, WIDE]) for (const [x, y] of [[0, 0], [0.5, -0.9], [-0.8, 0.8]] as const) {
    const k = key(size);
    k.press(x * size[0], y * size[1], FEEL);
    for (let t = 0; t < 120; t++) { assert.equal(ahead(k).top, null, `at ${x}, ${y} after ${t} ms`); k.run(1); }
    k.lift(0);
    assert.ok(ahead(k).top);
  }
});

test("a key that was last looked at a while ago is heard from now on, and what has happened is not heard again", () => {
  const k = key(); k.press(0, 0, FEEL); k.lift(35);
  const now = ahead(k), late = ahead(k, 12.4);
  assert.ok(Math.abs(now.ground!.at - late.ground!.at - 12.4) < 0.1, `${now.ground!.at} and ${late.ground!.at}`);
  const held = key(); held.press(0, 0, FEEL); held.run(150);
  assert.ok(Math.abs(held.z - GROUND) < 0.2);
  held.lift(0);
  const back = ahead(held);
  assert.ok(back.ground === null && back.top !== null);
});

test("each file says where in it everything is, and its source is named", () => {
  const sources = readFileSync(new URL("../sound/SOURCES.txt", import.meta.url), "utf8"), files = readdirSync(new URL("../sound/", import.meta.url));
  for (const name of files) if (name !== "SOURCES.txt") assert.ok(sources.includes(name) && name.endsWith(".mp3"), name);
  {
    const name = "keys-b.mp3", { keys, loud } = keysOf(name);
    assert.ok(keys.length >= 20 && Number.isFinite(loud));
    let last = 0;
    for (const take of keys) for (const part of [take.slice(0, 3), take.slice(3)] as [number, number, number][]) {
      const [from, peak, to] = part;
      assert.ok(from > last && peak > from && peak - from < 17 * ms && to - peak > 15 * ms && to - peak < 70 * ms, `${name}: ${part}`);
      last = to;
    }
  }
  const { starts, lines, ends, feeds, stops } = printerOf();
  assert.ok(starts.length > 1 && lines.length > 3 && ends.length > 1 && feeds.length > 1 && stops.length > 0);
  for (const marks of [...starts, ...lines, ...ends, ...feeds, ...stops]) assert.ok(marks.every((v, i) => !i || v > marks[i - 1]!), `${marks}`);
});

test("a key has takes of its own, and never the same one twice in a row", () => {
  const about = keysOf("keys-b.mp3"), keys = new Keys(clicks(about, about.keys.map((k) => k[1])), dice());
  const seen = new Set<number>();
  for (const name of KEYS) {
    const own = keys.own(name), heard = new Set<number>();
    let last = -1;
    for (let i = 0; i < 40; i++) { const { which } = keys.take(name, 0.07); assert.ok(own.includes(which) && which !== last); last = which; heard.add(which); seen.add(which); }
    assert.equal(heard.size, own.length, "and all of them are heard");
  }
  assert.ok(seen.size > 0.9 * about.keys.length, `${seen.size} of ${about.keys.length} are in use`);
  const middle = (name: typeof KEYS[number]): number => keys.own(name).reduce((a, b) => a + b) / 5;
  assert.ok(middle("0") < middle("7") && middle("7") !== middle("8"));
  let soft = 0, hard = 0;
  for (let i = 0; i < 200; i++) { soft += keys.take("5", 0.03).which; hard += keys.take("5", 0.16).which; }
  assert.ok(hard > soft + 200, "a hard press is a brighter one");
});

test("a press is the recording: at its moment, louder when it is harder, a little slower for a large key", () => {
  const about = keysOf("keys-b.mp3"), { data } = clicks(about, about.keys.flatMap((k) => [k[1], k[4]]));
  data.forEach((_, i) => { data[i] = Math.sin(i * 0.3) * 0.5; });
  const keys = new Keys({ data, about }, dice()), size = (a: Float32Array): number => Math.sqrt(a.reduce((s, v) => s + v * v, 0) / a.length);
  for (const part of [0, 1] as const) {
    const one = keys.clip({ which: 3, pace: 1 }, part, [0.07, 0.05][part]!), [from, peak, to] = about.keys[3]!.slice(part * 3) as [number, number, number], gain = 10 ** ((2 - about.loud) / 20);
    assert.equal(one.lead, peak - from); assert.equal(one.data.length, to - from);
    assert.ok(one.data.every((v, i) => Math.abs(v - gain * data[from + i]!) < 1e-6));
    const slow = keys.clip({ which: 3, pace: 0.9 }, part, [0.07, 0.05][part]!);
    assert.ok(slow.data.every((v, i) => Math.abs(v - gain * 0.5 * Math.sin((from + i * 0.9) * 0.3)) < 0.01 * gain), "and between two samples it is the curve through them");
    assert.ok(size(keys.clip({ which: 3, pace: 1 }, part, 0.2).data) > 1.3 * size(one.data));
  }
  const pace = (name: typeof KEYS[number]): number => keys.take(name, 0.07).pace;
  assert.ok(pace("0") < 0.93 && pace("0") > 0.85 && Math.abs(pace("7") - 1) < 0.013);
});

test("a printed line is heard as it is printed", () => {
  const about = printerOf(), blows = [...about.lines.flatMap((l) => l.filter((_, i) => i % 2)), ...about.ends.map((e) => e[1]!), ...about.feeds.map((f) => f[1]!)];
  const printer = new Printer(clicks(about, blows), dice()), want = (l: Line): number[] => [...l.feeds, ...l.letters, l.back];
  const first: Line = { starts: true, feeds: [267], letters: [429, 497, 540, 621], back: 714 }, next: Line = { starts: false, feeds: [], letters: [103, 180, 226], back: 319 };
  for (const line of [first, next]) {
    const { data, from } = printer.line(line), at = peaksIn(data).map((t) => t + from);
    assert.equal(at.length, want(line).length);
    want(line).forEach((t, i) => assert.ok(Math.abs(at[i]! - t) < 0.05, `${at[i]} and ${t}`));
    assert.ok(data.every(Number.isFinite) && data.length / ms + from > line.back + 200, "and the motor runs down");
  }
  assert.ok(printer.line(first).from > 60, "nothing before the key has landed");
  assert.ok(Math.abs(printer.line(next).from) < 25, "but it goes on at once after a line");
});

test("a line sounds the same whether the paper moves on after it or not, and that move is the printer's own", () => {
  const about = printerOf(), blows = [...about.ends.map((e) => e[1]!), ...about.feeds.map((f) => f[1]!)], recording = { data: Float32Array.from({ length: 8 * RATE }, (_, i) => Math.sin(i * 0.3) * Math.sin(i * 0.0007)), about };
  const lines: Line[] = [{ starts: true, feeds: [], letters: [267, 309, 362], back: 455 }, { starts: false, feeds: [], letters: [103, 158], back: 251 }], on: Line = { starts: false, feeds: [], letters: [], back: 122 };
  const alone = new Printer(recording, dice()), whole = new Printer(recording, dice());
  for (const line of lines) assert.deepEqual(whole.line(line), alone.line(line));
  // One blow at its time, and the motor goes on under the carriage before it and runs down after it, as long as the recorded one does.
  const { data, from } = new Printer(clicks(about, blows), dice()).line(on), at = peaksIn(data).map((t) => t + from), [stop, end] = about.stops[0] as [number, number];
  assert.equal(at.length, 1);
  assert.ok(Math.abs(at[0]! - on.back) < 0.05 && Math.abs(from) < 25, `${at[0]}, from ${from}`);
  const [, blow, to] = about.feeds[0]!, goes = whole.line(on).data;
  assert.ok(Math.abs(data.length / ms + from - (on.back + (to! - blow! + end - stop) / ms)) < 1 && end - stop > 120 * ms);
  assert.ok(goes.every(Number.isFinite));
});

test("the motor has no gap, and a long number no loop", () => {
  const about = printerOf(), end = Math.max(...about.feeds.flat(), ...about.ends.flat(), ...about.stops.flat()), at = new Map<number, number>();
  const { data } = clicks(about, [end]);
  // Every sample says where in the recording it is from.
  data.fill(1);
  const printer = new Printer({ data, about }, dice()), gain = 10 ** ((5 - about.loud) / 20);
  const steps = [68.3, 40.01, 86, 86.7, 47.123, 25.4, 25, 71.9, 60, 88.88, 43.3, 55.5], letters = [429.6];
  while (letters.length < 25) letters.push(letters.at(-1)! + steps[letters.length % steps.length]!);
  const line = { starts: true, feeds: [267], letters, back: letters.at(-1)! + 93 };
  for (let i = 0; i < 20; i++) assert.ok(printer.line(line).data.subarray(4 * ms, -4 * ms).every((v) => v / gain > 0.9 && v / gain < 2.1), "one piece goes over into the next");
  for (let i = 0; i < 5; i++) assert.ok(printer.line({ starts: i > 2, feeds: [], letters: [], back: 122 }).data.subarray(32 * ms, -4 * ms).every((v) => v / gain > 0.9 && v / gain < 2.1), "nor where the paper moves alone");
  const blows = about.lines.flatMap((l) => l.filter((_, i) => i % 2));
  assert.ok(blows.length > 50);
  data.fill(0); blows.forEach((b, i) => { data[b] = 1 + i / 100; });
  const takes = [1, 2, 3].flatMap(() => [...printer.line(line).data].flatMap((v) => (v / gain > 0.99 ? [Math.round(v / gain * 100)] : [])));
  assert.ok(takes.length === 75);
  takes.forEach((take, i) => { const before = at.get(take); assert.ok(before === undefined || i - before > 12, `take ${take} again after ${i - (before ?? 0)}`); at.set(take, i); });
});

test("nothing that a key can do makes it fail", () => {
  const about = keysOf("keys-b.mp3"), keys = new Keys(clicks(about, about.keys.map((k) => k[4])), dice());
  for (let i = 0; i < 60; i++) {
    const k = key(i % 2 ? WIDE : SMALL); k.press(i / 12 - 2, 0, FEEL); k.run(i * 5); k.press(1, 1, FEEL, 0.1); k.lift(i);
    const { ground, top } = ahead(k, i / 3), take = keys.take("0", ground?.speed ?? 0);
    for (const [part, blow] of [[0, ground], [1, top]] as const) if (blow) assert.ok(blow.at >= 0 && keys.clip(take, part, blow.speed).data.every(Number.isFinite));
  }
});

test("a sound costs little", () => {
  const about = keysOf("keys-b.mp3"), keys = new Keys(clicks(about, [about.keys.at(-1)![5]])), k = key(); k.press(1, 1, FEEL); k.lift(35);
  const each = Math.min(...[1, 2, 3, 4].map(() => {
    const start = cpuUsage();
    for (let i = 0; i < 50; i++) { const { ground, top } = ahead(k), take = keys.take("7", ground!.speed); keys.clip(take, 0, ground!.speed); keys.clip(take, 1, top!.speed); }
    const { user, system } = cpuUsage(start);
    return (user + system) / 1000 / 50;
  }));
  assert.ok(each < 1, `${each} ms`);
  const lines = printerOf(), printer = new Printer(clicks(lines, [lines.feeds.at(-1)![2]!])), letters = Array.from({ length: 25 }, (_, i) => 267 + i * 70), start = cpuUsage();
  for (let i = 0; i < 100; i++) printer.line({ starts: true, feeds: [], letters, back: 2040 });
  const { user, system } = cpuUsage(start);
  assert.ok((user + system) / 100000 < 3, `${(user + system) / 100000} ms for a line`);
});
