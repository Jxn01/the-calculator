import assert from "node:assert/strict";
import { test } from "node:test";
import { ANSWER, DEPTH, ENTRY, KEYS, MM, TAPE, cellsOf, keyRect, solid, tapeLength, type KeyName } from "../src/picture/layout.ts";
import { ROWS, STEP } from "../src/picture/letters.ts";
import { ARROWS, INSIDE, KEY_TOP, LEANS, LINE, SHEET_LINES, SHEET_WIDTH, TAPE_SIDE } from "../src/picture/measures.ts";
import { Motion, landing, type Scene } from "../src/picture/motion.ts";
import { TAPE_LINES, bend, highest, type Line } from "../src/picture/paper.ts";
import { pull, resting, spring } from "../src/picture/springs.ts";

const REST: Scene = { entry: "", answer: "0", dim: false, mark: ".", down: new Map(), tape: [], covered: 0, hour: 10, lean: [0, 0] };
const id = (name: KeyName): number => { const { column, row } = cellsOf(name); return row * 5 + column; };
const held = (name: KeyName, on: [number, number] = [0, 0]): Scene["down"] => new Map([[name, on]]);
const rested = (options = {}): Motion => { const m = new Motion({ stub: true, calm: false, ...options }); m.air = false; m.show(REST, 0); for (let t = 4; m.step(t); t += 4); return m; };

test("a spring ends where it is pulled to, and time in one piece or in many gives the same", () => {
  for (const loss of [0.3, 0.8, 1]) {
    const a = spring(), b = spring();
    a.to = b.to = 1;
    pull(a, { pace: 50, loss }, 0.048);
    for (let i = 0; i < 48; i++) pull(b, { pace: 50, loss }, 0.001);
    assert.ok(Math.abs(a.at - b.at) < 1e-9 && Math.abs(a.speed - b.speed) < 1e-6);
    for (let i = 0; i < 1000 && !resting(a); i++) pull(a, { pace: 50, loss }, 0.004);
    assert.equal(a.at, 1);
    assert.equal(a.speed, 0);
  }
});

/** The way of a key, picture by picture, while it is tapped at these times for so many milliseconds. The first picture comes so long after the first tap. */
function way(rate: number, taps: readonly number[], hold: number, wait = 8, name: KeyName = "7", on: [number, number] = [0, 0]): number[] {
  const m = rested(), k = id(name) * 3, seen: number[] = [], events = taps.flatMap((t) => [[t, true], [t + hold, false]] as const).sort((x, y) => x[0] - y[0]);
  for (let t = wait, i = 0; t < events.at(-1)![0] + 500; t += 1000 / rate) {
    for (; i < events.length && events[i]![0] <= t; i++) m.show({ ...REST, down: events[i]![1] ? held(name, on) : new Map() }, 5000 + events[i]![0]);
    m.step(5000 + t);
    seen.push(m.keys[k]!);
  }
  return seen;
}
const between = (v: number): boolean => v > 0.01 && v < 0.99, steps = (z: number[]): number => Math.max(...z.map((v, i) => Math.abs(v - (z[i - 1] ?? 0))));

for (const rate of [60, 120]) test(`a short tap at ${rate} pictures a second: every one shows the key somewhere else on its way`, () => {
  for (const wait of [1, 4, 8, 12, 16]) {
    const z = way(rate, [0], 35, wait), low = z.findIndex((v) => v > 0.99), up = z.findIndex((v, i) => i > low && v < 0.01), much = rate / 60;
    assert.ok(z[0]! > 0.01, `${z[0]} in the first`);
    assert.ok(low / rate * 1000 + wait > 45 && low / rate * 1000 + wait < 90, `on the ground after ${low / rate * 1000 + wait} ms`);
    assert.ok(z.slice(0, low).filter(between).length >= 3 * much, `down: ${z.slice(0, low + 1).map((v) => v.toFixed(2))}`);
    assert.ok(z.slice(low, up).filter(between).length >= 4 * much, `up: ${z.slice(low, up + 1).map((v) => v.toFixed(2))}`);
    assert.ok(steps(z) < 0.45 / Math.min(1.6, much), `the largest step is ${steps(z)}`);
    assert.equal(z.at(-1), 0);
  }
});

test("a key that is held goes down, stays, and nothing is drawn meanwhile", () => {
  const m = rested(), k = id("7") * 3;
  m.show({ ...REST, down: held("7") }, 5000);
  for (let t = 8; t < 300; t += 1000 / 60) { m.step(5000 + t); assert.ok(t < 100 || Math.abs(m.keys[k]! - 1) < 0.03); }
  assert.equal(m.step(5400), false);
  m.show(REST, 5500);
  for (let t = 8; t < 500; t += 1000 / 60) m.step(5500 + t);
  assert.equal(m.keys[k], 0);
  assert.equal(m.step(6100), false, "then it rests");
});

for (const [each, name] of [[125, "7"], [100, "7"], [100, "0"], [83, "7"]] as const) test(`a tap on ${name} every ${each} ms: each is a stroke of its own`, () => {
  const taps = Array.from({ length: 12 }, (_, i) => i * each), z = way(240, taps, 40, 2, name, [0.2, -0.3]);
  let strokes = 0, low = 1, up = true;
  for (const v of z) { if (up && v > 0.75) { assert.ok(!strokes || low < (strokes > 1 ? 0.2 : 0.55), `before stroke ${strokes + 1} it has come up to ${low}`); strokes++; up = false; low = 1; } low = Math.min(low, v); if (!up && v < 0.55) up = true; }
  assert.equal(strokes, 12);
  const most = steps(way(60, taps, 40, 5, name));
  assert.ok(most < 0.7, `the largest step at 60 pictures a second is ${most}`);
});

test("two fingers in turn on neighbouring keys: both make all their strokes", () => {
  const m = rested(), strokes = [0, 0], up = [true, true];
  for (let i = 0; i < 20 * 24; i++) {
    const t = i * 1000 / 240, n = Math.floor(t / 80), on = t % 80 < 45 && n < 20;
    m.show({ ...REST, down: on ? held(n % 2 ? "8" : "7") : new Map() }, 5000 + t);
    m.step(5000 + t);
    for (const j of [0, 1]) { const v = m.keys[id(j ? "8" : "7") * 3]!; if (up[j] && v > 0.95) { strokes[j]!++; up[j] = false; } if (v < 0.5) up[j] = true; }
  }
  assert.deepEqual(strokes, [10, 10]);
});

test("it is the same movement at 60 and at 240 frames a second", () => {
  const a = rested(), b = rested(), k = id("0") * 3;
  for (const m of [a, b]) m.show({ ...REST, down: held("0", [0.8, 0.2]) }, 5000);
  for (let i = 1; i <= 100; i++) {
    const t = 5000 + i * 1000 / 240;
    if (i === 20) for (const m of [a, b]) m.show(REST, 5000 + 20 * 1000 / 240);
    a.step(t);
    if (i % 4 === 0) { b.step(t); for (const n of [0, 1, 2]) assert.ok(Math.abs(a.keys[k + n]! - b.keys[k + n]!) < (n ? 0.004 : 0.04), `${i}: ${a.keys[k + n]} ${b.keys[k + n]}`); }
  }
});

test("the shortest tap still takes a key all the way down", () => {
  const m = rested(), k = id("5") * 3;
  m.show({ ...REST, down: held("5") }, 5000);
  m.show(REST, 5002);
  let most = 0;
  for (let t = 4; t < 300; t += 4) { m.step(5000 + t); most = Math.max(most, m.keys[k]!); }
  assert.ok(most > 0.98, `${most}`);
  assert.equal(m.keys[k], 0);
});

test("a key leans towards the finger, no more than its guide lets it, and no side goes deeper than it may", () => {
  for (const name of KEYS) for (const on of [[1, 0], [-1, 0], [0, 1], [0, -1], [0.4, -3]] as [number, number][]) {
    const m = rested(), k = id(name) * 3, { width, height } = keyRect(name);
    m.show({ ...REST, down: held(name, on) }, 5000);
    for (let t = 0; t < 300; t += 4) m.step(5000 + t);
    const [x, y] = [m.keys[k + 1]!, m.keys[k + 2]!];
    // The height of the top falls with the slope times the way from the middle.
    assert.equal(Math.sign(x), Math.sign(on[0])); assert.equal(Math.sign(y), Math.sign(on[1]));
    assert.ok(Math.abs(x) <= LEANS.slope + 1e-6 && Math.abs(y) <= LEANS.slope + 1e-6);
    assert.ok(Math.abs(x) * width / 2 * MM <= LEANS.side + 1e-3 && Math.abs(y) * height / 2 * MM <= LEANS.side + 1e-3);
  }
});

test("a finger presses on the top of a key, also where it comes down on one of its walls", () => {
  for (const name of KEYS) {
    const { w, h } = solid(keyRect(name)), [tw, th] = [w - KEY_TOP.less[0], h - KEY_TOP.less[1]];
    for (const on of [[1, 1], [-1, -1], [0, -1], [3, -5]] as [number, number][]) {
      const [x, y] = landing(on, w, h);
      assert.ok(Math.abs(x) < 0.97 * tw && Math.abs(y - KEY_TOP.back) < 0.97 * th, `${name} ${on}: ${x}, ${y}`);
    }
    assert.deepEqual(landing([0, 0], w, h), [0, 0]);
    assert.ok(landing([0, -1], w, h)[1] < -0.7 * h && landing([0.5, 0], w, h)[0] > 0.4 * w, "and where one sees it come down");
  }
});

test("two keys go down together and come back alone", () => {
  const m = rested();
  m.show({ ...REST, down: new Map([["1", [0, 0]], ["=", [0, 0]]]) }, 5000);
  for (let t = 0; t < 60; t += 4) m.step(5000 + t);
  m.show({ ...REST, down: held("=") }, 5060);
  for (let t = 60; t < 400; t += 4) m.step(5000 + t);
  assert.equal(m.keys[id("1") * 3], 0);
  assert.ok(Math.abs(m.keys[id("=") * 3]! - 1) < 0.03);
});

const level = (m: Motion, x: number, y: number): number => m.sheet[(y * SHEET_WIDTH + x) * 2]!, change = (m: Motion, x: number, y: number): number => m.sheet[(y * SHEET_WIDTH + x) * 2 + 1]!;
const cell = (m: Motion, i: number): number[] => Array.from({ length: 8 }, (_, k) => level(m, i, 16 + k));

test("a line stands under the letter the caret is before, under all that are selected, and goes when nobody asks for it", () => {
  const m = rested(), under = (): number[] => Array.from({ length: ENTRY.letters * STEP }, (_, i) => SHEET_WIDTH - i - 1).reverse().filter((x) => level(m, x, LINE) > 200);
  let now = 5000;
  const at = (caret?: Scene["caret"], entry = "12+345"): number[] => { m.show({ ...REST, entry, ...(caret === undefined ? {} : { caret }) }, now); for (let t = 0; t < 600; t += 16) m.step(now += 16); return under(); };
  const cell = (n: number, of: number, k = 1): number[] => Array.from({ length: k * STEP - 1 }, (_, i) => SHEET_WIDTH + 1 - (of - n) * STEP + i);
  assert.deepEqual(at(), []);
  assert.deepEqual(at([2, 2]), cell(2, 6), "under the plus");
  assert.deepEqual(at([5, 5]), cell(5, 6), "under the last");
  assert.deepEqual(at([1, 3]), cell(1, 6, 3), "a selection is one line, without gaps");
  assert.deepEqual(at([0, 21], "1234567890123456789012"), cell(0, 22, 22));
  assert.deepEqual(at([6, 9]), [], "nothing beside the entry");
  assert.deepEqual(at(null), []);
  assert.equal(m.step(now + 16), false, "and it does not blink");
});

test("the arrows stand beside the segments and take no part in them", () => {
  const m = rested(), lit = (k: number): number[] => Array.from({ length: ANSWER.cells }, (_, i) => i).filter((i) => level(m, ARROWS + i, 16 + k) > 250);
  m.show({ ...REST, answer: "◂262154439▸" }, 5000);
  for (let t = 4; m.step(5000 + t); t += 4);
  assert.deepEqual([lit(0), lit(1)], [[10], [0]], "to the right in the last cell, to the left in the first");
  assert.equal(level(m, 0, 16) + level(m, 10, 16), 0);
  m.show({ ...REST, answer: "262" }, 9000);
  for (let t = 4; m.step(9000 + t); t += 4);
  assert.deepEqual([lit(0), lit(1)], [[], []]);
  // Drawn along so far that nothing stands before the point: it goes to the arrow, and both are seen.
  m.show({ ...REST, answer: "◂.1428571428…" }, 13000);
  for (let t = 4; m.step(13000 + t); t += 4);
  assert.deepEqual([lit(0), lit(1)], [[], [0]], "the arrow that says that something stands before the point");
  assert.deepEqual(cell(m, 0), [0, 0, 0, 0, 0, 0, 0, 255], "and the point beside it");
  assert.deepEqual(cell(m, 1), [0, 255, 255, 0, 0, 0, 0, 0]);
});

test("segments fade: on in 40 ms, off in 90, to be read in the first frame", () => {
  const m = rested();
  assert.deepEqual(cell(m, 10), [255, 255, 255, 255, 255, 255, 0, 0]);
  m.show({ ...REST, answer: "4" }, 5000);  // from abcdef to bcfg
  m.step(5004);
  assert.ok(level(m, 10, 22) > 120, "the new one");
  assert.ok(level(m, 10, 16) < 200 && level(m, 10, 16) > 100, "the ghost");
  assert.ok(change(m, 10, 22) > 0 && change(m, 10, 17) === 0, "only what changes is marked");
  for (let t = 8; t <= 40; t += 4) m.step(5000 + t);
  assert.ok(level(m, 10, 22) > 235);
  for (let t = 44; t <= 90; t += 4) m.step(5000 + t);
  assert.ok(level(m, 10, 16) < 20, `${level(m, 10, 16)}`);
  for (let t = 94; m.step(5000 + t); t += 4) assert.ok(t < 600);
  assert.deepEqual(cell(m, 10), [0, 255, 255, 0, 0, 255, 255, 0]);
  assert.ok(m.sheet.every((v, i) => i % 2 === 0 || v === 0), "nothing is marked as changed at rest");
});

test("for people who want less motion digits, paper and camera are simply where they belong", () => {
  const m = rested({ calm: true });
  m.show({ ...REST, answer: "4", tape: ["1+3", "4"], lean: [1, 1], hour: 20 }, 5000);
  m.step(5004);
  assert.deepEqual(cell(m, 10), [0, 255, 255, 0, 0, 255, 255, 0]);
  assert.ok(change(m, 10, 16) > 200, "and what was there before is known to be gone");
  assert.equal(m.paper.lines.length, 2);
  assert.equal(m.paper.feed, 0);
  assert.deepEqual([m.lean, m.hour], [[0, 0], 20]);
});

test("without light the digits are gone after a second, and back at once", () => {
  const m = rested();
  m.show({ ...REST, covered: 1 }, 5000);
  const at = (t: number): number => { m.step(5000 + t); return m.ink; };
  for (let t = 4; t < 300; t += 4) at(t);
  assert.ok(at(300) > 0.2 && at(300) < 0.95, `${at(300)}`);
  for (let t = 304; t < 1000; t += 4) at(t);
  assert.ok(at(1000) < 0.02);
  for (let t = 1004; m.step(5000 + t); t += 4) assert.ok(t < 5000);
  m.show(REST, 12000);
  for (let t = 0; t <= 60; t += 4) m.step(12000 + t);
  assert.ok(m.ink > 0.95);
});

test("the light goes the shorter way round the clock, in two seconds", () => {
  const m = rested();
  m.show({ ...REST, hour: 23 }, 5000);
  for (let t = 4; t <= 2010; t += 4) m.step(5000 + t);
  assert.equal(m.hour, 23);
  m.show({ ...REST, hour: 1 }, 9000);
  let seen = 0;
  for (let t = 4; t <= 2010; t += 4) { m.step(9000 + t); if (m.hour > 1.001 && m.hour < 22.99) seen++; }
  assert.equal(seen, 0);
  assert.equal(m.hour, 1);
});

const LONG = Array.from({ length: 12 }, (_, i) => `${i}1234567890123456789012`);
function printed(lines: string[], before: string[] = []): { m: Motion; took: number; most: number } {
  const m = new Motion({ stub: true, calm: false });
  m.show({ ...REST, tape: before }, 0);
  for (let t = 4; m.step(t); t += 4);
  let was = m.paper.long, number = m.paper.number, took = 0, most = 0;
  m.show({ ...REST, tape: [...before, ...lines] }, 5000);
  for (let t = 4; m.step(5000 + t); t += 4) {
    assert.ok(m.paper.long >= was - 1e-9, "paper never goes back");
    assert.ok(m.paper.number - number <= 1, "one line after the other");
    assert.ok(m.paper.long - was < 2.5, `a jump of ${m.paper.long - was} mm`);
    was = m.paper.long; number = m.paper.number;
    if (m.paper.feed === 0 && m.paper.number === before.length + lines.length) took ||= t;
    const top = highest(m.paper.heights, m.paper.long) - TAPE_SIDE;
    m.paper.heights.forEach((h, i) => assert.ok(h >= 0.25 - 1e-6 || i < 3, `${h}`));
    most = Math.max(most, top);
    assert.ok(t < 60000, "it settles");
  }
  return { m, took, most };
}

test("a line has the rhythm of the recorded printer, and a long job hurries", () => {
  const job = (lines: string[], before?: string[]): { line: Line; at: number }[] => {
    const m = new Motion({ stub: true, calm: false }), heard: { line: Line; at: number }[] = [];
    m.show({ ...REST, tape: before ?? [] }, 0); while (m.step(4));
    let now = 5000;
    m.listener = { key() { assert.ok(false, "no key was pressed"); }, line(line, ago) { assert.ok(ago >= 0 && ago < 20); heard.push({ line, at: now - ago }); } };
    m.show({ ...REST, tape: [...before ?? [], ...lines] }, now);
    do now += 16; while (m.step(now));
    return heard;
  };
  const gaps = (l: Line): number[] => l.letters.slice(1).map((t, i) => t - l.letters[i]!), two = job(["128×7", "896"], ["1", "1"]), [one, next] = two as [typeof two[0], typeof two[0]];
  assert.equal(two.length, 2);
  assert.deepEqual([one.line.starts, one.line.feeds.length, one.line.letters.length, next.line.starts, next.line.letters.length], [true, 0, 5, false, 3]);
  assert.ok(one.line.letters[0]! > 230 && one.line.letters[0]! < 300, "the key lands, the motor starts");
  for (const g of [...gaps(one.line), ...gaps(next.line)]) assert.ok(g >= 38 && g <= 90, `${g} ms from letter to letter`);
  assert.ok(Math.abs(one.line.back - one.line.letters.at(-1)! - 93) < 3);
  assert.ok(Math.abs(next.at + next.line.letters[0]! - one.at - one.line.back - 143) < 3, "the next line goes on without a stop");
  assert.ok(Math.abs(gaps(one.line)[1]! - gaps(next.line)[1]!) > 5, "other digits, another rhythm");
  assert.deepEqual(gaps(job(["128×7"], ["1", "1"])[0]!.line), gaps(one.line), "the same digits, the same one");
  // This is how it was listened to and found right: in whole milliseconds, each letter and then the carriage.
  assert.deepEqual(two.map(({ line }) => [...line.letters, line.back].map(Math.round)), [[267, 309, 362, 414, 488, 581], [103, 145, 227, 320]]);
  assert.equal(job(["1"])[0]!.line.feeds.length, 1, "the very first line needs its paper brought to the head");
  // At its end the paper moves on alone, as it does on that printer when a key is held for it, and nothing before it is any different for that.
  for (const [before, lines] of [[[], ["128×7", "896"]], [["1", "1"], ["128×7", "896"]], [["1", "1"], LONG]]) {
    const alone = job(lines!, before), whole = job([...lines!, ""], before), last = whole.pop()!, blow = alone.at(-1)!.at + alone.at(-1)!.line.back;
    assert.deepEqual(whole, alone);
    assert.deepEqual([last.line.starts, last.line.feeds, last.line.letters], [false, [], []]);
    assert.ok(Math.abs(last.at + last.line.back - blow - 162) < 1.5, `${last.at + last.line.back - blow} ms after the carriage`);
  }
  assert.deepEqual([job(["128×7", ""], ["1", "1"])[0]!.line, job(["", "128×7"], ["1", "1"]).map((l) => l.line.back)[0]], [one.line, 267], "and where nothing was printed before it, the motor has to start");
  const many = job(LONG), slow = (l: Line): number => gaps(l).reduce((a, b) => a + b) / gaps(l).length;
  assert.equal(many.length, LONG.length);
  assert.ok(slow(many[2]!.line) < 0.7 * slow(many.at(-1)!.line), "and gets calm towards its end");
});

test("a tape that has reached its length still prints what is new, when it is told how much there ever was", () => {
  const full = Array.from({ length: TAPE_LINES }, () => "1"), m = new Motion({ stub: true, calm: false }), show = (tape: string[], count: number | undefined, now: number): number => {
    m.show({ ...REST, tape, ...(count === undefined ? {} : { printed: count }) }, now);
    let lines = 0;
    m.listener = { key() { /* none */ }, line() { lines++; } };
    for (let t = 4; m.step(now + t); t += 4);
    m.listener = null;
    return lines;
  };
  show(full, 75, 0);
  const { run, number } = m.paper;
  show(full, 77, 5000);
  assert.equal(m.paper.number - number, 2, "two more, though they look like all the others");
  assert.ok(Math.abs(m.paper.run - run - 2 * TAPE.line * MM) < 1e-3);
  show(full, 77, 40000);
  assert.equal(m.paper.number - number, 2, "and nothing for the same number again");
  show([...full.slice(1), "2"], 78, 60000);
  assert.deepEqual([m.paper.number - number, m.paper.lines.at(-1), m.paper.lines.length], [3, "2", TAPE_LINES]);
  show(["7"], 1, 90000);
  assert.deepEqual([m.paper.number, m.paper.lines], [1, ["7"]], "fewer than before: another tape, which is simply there");
  show(["7", "7"], undefined, 95000);
  assert.deepEqual(m.paper.lines, ["7", "7"], "and without a number the rows are compared");
});

test("another tape of as many lines shows its own", () => {
  const dots = (m: Motion): string => m.sheet.filter((_, i) => i % 2 === 0 && i >= SHEET_LINES * ROWS * SHEET_WIDTH * 2).join();
  for (const calm of [false, true]) {
    const m = new Motion({ stub: true, calm });
    m.show({ ...REST, tape: ["1+1", "2"] }, 0); while (m.step(4));
    const one = dots(m);
    m.show(REST, 5000); m.show({ ...REST, tape: ["7×7", "49"] }, 5000);
    for (let t = 4; m.step(5000 + t); t += 4);
    assert.ok(dots(m) !== one, calm ? "also when it is there at once" : "printed anew");
  }
});

test("more rows at once than the tape holds: the last of them are printed", () => {
  const m = new Motion({ stub: true, calm: false }), rows = Array.from({ length: TAPE_LINES }, (_, i) => `${i}`);
  m.show({ ...REST, tape: ["1"], printed: 1 }, 0);
  while (m.step(4));
  m.show({ ...REST, tape: rows, printed: 100 }, 5000);
  for (let t = 4; m.step(5000 + t); t += 16);
  assert.deepEqual(m.paper.lines, rows);
});

test("the tape prints line by line and then lies as it should", () => {
  const two = printed(["128×7", "896"]), many = printed(LONG);
  assert.ok(two.took > 900 && two.took < 1700, `${two.took} ms for two lines`);
  assert.ok(many.took < 17000, `${many.took} ms for twelve long ones`);
  assert.ok(Math.abs(two.m.paper.long - tapeLength(2) * MM) < 1e-6);
  assert.deepEqual(two.m.paper.heights, bend(two.m.paper.long));
  assert.deepEqual(two.m.paper.lines, ["128×7", "896"]);
  assert.ok(two.most < DEPTH.top + 12 && many.most < DEPTH.top + 12);
});

test("with less motion the tape is there at once, and is heard all the same", () => {
  const m = new Motion({ stub: true, calm: true }), heard: number[] = [];
  m.show(REST, 0);
  m.listener = { key() { /* none */ }, line(line, ago) { heard.push(line.letters[0]! - ago); } };
  m.show({ ...REST, tape: ["1+1", "2"] }, 100);
  assert.equal(m.paper.lines.length, 2);
  assert.ok(heard.length === 2 && heard[1]! > heard[0]! + 300, "one line after the other");
  // A tape at its full length goes on as well: the newest line is its last.
  const full = Array.from({ length: TAPE_LINES }, () => "1"), newest = (SHEET_LINES + TAPE_LINES - 1) * ROWS, dots = (): number => { let n = 0; for (let y = newest; y < newest + ROWS; y++) for (let x = SHEET_WIDTH - 12; x < SHEET_WIDTH; x++) n += level(m, x, y); return n; };
  m.show({ ...REST, tape: full }, 200); m.step(204);
  const one = dots();
  m.show({ ...REST, tape: [...full.slice(1), "88"] }, 300); m.step(304);
  assert.ok(one > 0 && dots() > one);
});

/** So much further out than its place a sign can be struck, in units: every blow is a little off, and its ink runs. */
const OFF = 1.3;
/** Prints a job and looks at every dot of the tape at every moment. A dot may change only where there is no paper that anybody could see. Gives how far out each row came. */
function watched(before: string[], jobs: string[][]): { wrong: string[]; out: Map<number, number> } {
  const m = new Motion({ stub: true, calm: false }), wrong: string[] = [], out = new Map<number, number>(), was = new Map<number, string>();
  let tape = before, now = 5000;
  m.show({ ...REST, tape }, 0);
  for (let t = 4; m.step(t); t += 4);
  const look = (check: boolean): void => {
    const { lines, number, feed } = m.paper;
    lines.forEach((_, i) => {
      const back = lines.length - 1 - i, line = number - back;
      for (let y = 0; y < ROWS; y++) {
        // Where the far edge of this row of dots is, behind the back of the body: below 0 it is outside.
        const at = -TAPE.first - (back + 1 - feed) * TAPE.line + y * TAPE.dot, dots = Array.from({ length: SHEET_WIDTH }, (_, x) => level(m, x, (SHEET_LINES + i) * ROWS + y)).join();
        const key = line * ROWS + y, seen = was.get(key) ?? "";
        if (check && at - OFF < INSIDE / MM && dots !== seen && (seen || /[1-9]/.test(dots))) wrong.push(`row ${line}, dots ${y}: ${at.toFixed(1)} from the back`);
        was.set(key, dots);
        if (/[1-9]/.test(dots)) out.set(line, at);
      }
    });
  };
  look(false);
  for (const job of jobs) {
    tape = [...tape, ...job].slice(-TAPE_LINES);
    m.show({ ...REST, tape }, now);
    look(true);
    for (let more = true; more;) { now += 4; more = m.step(now); look(true); }
    now += 1000;
  }
  return { wrong, out };
}

test("nothing is ever printed where it can be seen: the paper comes out with its line on it", () => {
  const done = Array.from({ length: 9 }, (_, i) => [`${i}+1`, `${i + 1}`, ""]).flat(), exact = Array.from({ length: 7 }, (_, i) => `${i}√163+12345678901234567890`.slice(0, 25));
  for (const before of [[], done]) for (const jobs of [[["5", ""]], [["128×7", "896", ""]], [["e^(π√163)", ...exact, ""]], [["9!!"], ["645,120", ""]], [["9!!"], [""], ["2+2", "4", ""]]]) {
    const { wrong, out } = watched(before, jobs), name = `${jobs.flat().join("|")} after ${before.length} rows`;
    assert.deepEqual(wrong.slice(0, 3), [], `${name}: ${wrong.length} times`);
    // And in the end all of it is out in the open.
    assert.ok(out.size >= jobs.flat().filter(Boolean).length && [...out.values()].every((y) => y < 0), `${name}: ${[...out.values()].slice(-3)}`);
  }
});

test("while a line is printed the paper stands still, and it comes out within a moment", () => {
  const m = rested();
  let moves = 0, still = 0, was = m.paper.run;
  m.show({ ...REST, tape: ["12345", ""] }, 5000);
  for (let t = 1; m.step(5000 + t); t++) {
    const { feed, run } = m.paper;
    // The first line has its paper brought to the head, which is a hair's breadth.
    if (feed === 1 && m.paper.number) { assert.ok(run - was < 0.005, `${run - was} mm within a millisecond`); still++; } else if (feed > 0) moves++;
    was = run;
  }
  assert.ok(still > 500 && moves > 160 && moves < 180, `${still} ms still, ${moves} ms on its way out, twice`);
});

test("a new sum pushes the old one up, a tape that was cut at its old end stays, and the oldest lines go", () => {
  const { m } = printed(["2+2", "4"], ["1+1", "2"]);
  assert.deepEqual(m.paper.lines, ["1+1", "2", "2+2", "4"]);
  m.show({ ...REST, tape: ["2", "2+2", "4", "9"] }, 20000);
  for (let t = 4; m.step(20000 + t); t += 4);
  assert.deepEqual(m.paper.lines.slice(-2), ["4", "9"]);
  assert.equal(m.paper.number, 5);
  const many = Array.from({ length: 90 }, (_, i) => `${i}`), n = printed(many).m;
  assert.equal(n.paper.lines.length, TAPE_LINES);
  assert.equal(n.paper.lines.at(-1), "89");
  assert.ok(TAPE.line > 0);
});

test("time that stands still moves nothing, and a long pause is no jump", () => {
  const m = rested(), k = id("7") * 3;
  m.show({ ...REST, down: held("7") }, 5000);
  m.step(5008);
  const at = m.keys[k];
  for (let i = 0; i < 5; i++) { m.step(5008); assert.equal(m.keys[k], at); }
  m.show({ ...REST, tape: LONG }, 5008);
  m.step(65008);
  assert.ok(m.paper.number <= 2);
});

test("a tap that comes and goes while no picture is drawn is seen afterwards from its beginning", () => {
  for (const taps of [1, 2]) {
    const m = rested(), k = id("7") * 3, seen: number[] = [];
    m.step(5000);
    for (let i = 0; i < taps; i++) { m.show({ ...REST, down: held("7") }, 5050 + i * 120); m.show(REST, 5130 + i * 120); }
    // The card answers nobody for a third of a second.
    for (let t = 5340; t < 6400; t += 16.7) { m.step(t); seen.push(m.keys[k]!); }
    assert.ok(seen[0]! < 0.2, `the first picture after it already has the key ${seen[0]} down`);
    assert.ok(seen.filter((z, i) => z > (seen[i - 1] ?? 0) && z < 0.95).length >= 2, "it is seen going down");
    assert.ok(Math.max(...seen) > 0.97 && seen.at(-1)! < 0.01, "to the ground and back");
    assert.equal(seen.filter((z, i) => z > 0.8 && (seen[i - 1] ?? 0) <= 0.8).length, taps);
  }
  // Where every picture takes so long, time does not stand still.
  const slow = rested(), before = slow.hour;
  slow.show({ ...REST, hour: 12 }, 5000);
  for (let t = 5000; t < 8000; t += 150) slow.step(t);
  assert.ok(slow.hour > before + 1.5, `${slow.hour}`);
});

test("who listens is told of each step in which a key, the digits or the paper move, but not that the view goes with the pointer, nor of the light", () => {
  const all = [["key", { down: held("7") }, true], ["digits", { answer: "88" }, true], ["tape", { tape: ["1+1", "2"] }, true], ["view", { lean: [0.5, 0] }, false], ["light", { hour: 19 }, false]] as [string, Partial<Scene>, boolean][];
  for (const [what, next, work] of all) {
    const m = rested();
    let told = 0, moved = 0;
    m.listener = { key: () => {}, line: () => {}, works: () => { told++; } };
    m.show({ ...REST, ...next }, 5000);
    for (let t = 5000; t < 65000; t += 16) if (m.step(t)) moved++;
    assert.ok(moved > 3 && moved < 3000 && told === (work ? moved : 0), `${what}: ${told} of ${moved}`);
  }
});

test("who listens is told of a finger that slides on a key, until the key is down", () => {
  const m = rested(), told: [number, boolean, number][] = [], at = (x: number): Partial<Scene> => ({ down: new Map([["7", [x, 0]]]) });
  let now = 5000;
  m.listener = { key: (_, _key, came, ago) => { told.push([now - 5000, came, ago]); }, line: () => {} };
  for (; now <= 5200; now += 8) {
    // It stays for a while, slides on, and slides when the key is long down.
    m.show({ ...REST, ...at(now < 5020 ? 0 : (now - 5020) / 400) }, now);
    if (now % 16 === 0) m.step(now);
  }
  assert.deepEqual(told[0]!.slice(0, 2), [0, true]);
  assert.ok(told.length > 3 && told.slice(1).every(([at, came, ago]) => !came && at >= 20 && at < 80 && ago >= 0 && ago <= 16), JSON.stringify(told));
});

test("a key that is let go while no picture is drawn is held no longer than the finger was there", () => {
  const rests = (m: Motion, from: number): number => { let t = from; while (m.step(t) && t < from + 60000) t += 16; return t - from; };
  // Tapped long after the last picture, as in a page that was away; and two keys, one a good while after the other.
  for (const taps of [[["7", 20000]], [["7", 200], ["C", 9000]]] as [KeyName, number][][]) {
    const m = rested(), told: number[] = [];
    m.listener = { key: (_, _key, _came, ago) => { told.push(ago); }, line: (_, ago) => { told.push(ago); } };
    m.show({ ...REST, lean: [0.01, 0] }, 5000); m.step(5000);
    for (const [name, at] of taps) { m.show({ ...REST, down: held(name) }, 5000 + at); m.show(REST, 5060 + at); }
    const took = rests(m, 5000 + taps.at(-1)![1] + 500);
    assert.ok(took < 1500, `at rest only after ${took} ms`);
    assert.ok(told.every((ago) => ago >= 0 && ago < 100), `the sound is told of ${told}`);
  }
  // A line that is printed then begins with the next picture too.
  const lines: number[] = [], paper = rested();
  paper.listener = { key: () => {}, line: (_, ago) => { lines.push(ago); } };
  paper.show({ ...REST, lean: [0.01, 0] }, 5000); paper.step(5000);
  paper.show({ ...REST, tape: ["1+1", "2"] }, 25000);
  assert.ok(lines.length > 0 && lines[0]! >= 0 && lines[0]! < 100, `the printer is told of ${lines}`);
  // On its way down when the pictures stopped, let go much later.
  const m = rested();
  m.show({ ...REST, down: held("7") }, 5000);
  for (let t = 5000; t < 5040; t += 16) assert.ok(m.step(t));
  m.show(REST, 25000);
  const took = rests(m, 25200);
  assert.ok(took < 1500, `at rest only after ${took} ms`);
});

test("a press sets the leaves before the window going; they come to rest where they were", () => {
  const pressed: Scene = { ...REST, down: held("7") };
  const run = (options: { calm?: boolean; air?: boolean }, presses: number): { most: number; ends: number; last: readonly number[] } => {
    const m = new Motion({ stub: true, calm: options.calm ?? false });
    m.air = options.air ?? true;
    m.show(REST, 0);
    let most = 0, ends = 0;
    for (let t = 0; t < 20000; t += 1000 / 240) {
      const beat = Math.floor(t / 120);
      if (beat < presses * 2 && t % 120 < 1000 / 240) m.show(beat % 2 ? REST : pressed, t);
      if (m.step(t)) ends = t;
      most = Math.max(most, ...m.wind.map(Math.abs));
    }
    return { most, ends, last: [...m.wind] };
  };
  const one = run({}, 1), many = run({}, 40);
  assert.ok(one.most > 0.15 && one.most < 0.6, `${one.most}`);
  assert.ok(one.ends > 2000 && one.ends < 6500, `rests after ${one.ends} ms`);
  assert.deepEqual(one.last, [0, 0, 0]);
  assert.ok(many.most < 1.6, `no storm: ${many.most}`);
  assert.deepEqual(many.last, [0, 0, 0]);
  assert.equal(run({ calm: true }, 3).most, 0);
  assert.equal(run({ air: false }, 3).most, 0, "nor where the card is too slow for it");
});
