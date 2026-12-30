import assert from "node:assert/strict";
import { test, type Context } from "node:test";
import { CELLS, DISPLAY, KEYS, LCD, SHEET, SLOT, SOLAR, TAPE, DEPTH, MM, frame, keyRect, places, solid, tapeLength, type KeyName, type Rect } from "../src/picture/layout.ts";
import { LEFT, POINT, RIGHT, print, segments } from "../src/picture/letters.ts";
import { CELL, SIGNS, legends, printed } from "../src/picture/legends.ts";
import { brow, DESK, light } from "../src/picture/light.ts";
import { SHOW, SWAY } from "../src/picture/filter.ts";
import { SHADE } from "../src/picture/leaves.ts";
import { SPREAD, spread } from "../src/picture/noise.ts";
import { PAIRS, RAYS } from "../src/picture/shade.ts";
import { bend, highest } from "../src/picture/paper.ts";
import { isSoftware } from "../src/picture/card.ts";
import { open, type Options, type Picture } from "../src/picture/picture.ts";
import { camera, MERGE, pixelOf, SAMPLE } from "../src/picture/history.ts";
import { chance } from "../src/picture/stage.ts";
import { INSIDE, KEY_TOP, LIP, TAPE_PIECE, TAPE_SIDE } from "../src/picture/measures.ts";
import { capsOf, FLAT, OUT } from "../src/picture/shapes.ts";
import { CASE_SIZE, DESK_SIZE } from "../src/picture/surfaces.ts";
import { oklab, tone } from "../src/picture/tone.ts";
import { BEAT, Card, type Kind, type Made } from "./card.ts";
import { scene, tape } from "./scenes.ts";

const apart = (a: Rect, b: Rect): boolean => a.x + a.width <= b.x || b.x + b.width <= a.x || a.y + a.height <= b.y || b.y + b.height <= a.y;
/** Width, height, and what the device keeps for itself below. */
const WINDOWS = [[3840, 2045, 0], [1920, 1022, 0], [1280, 720, 0], [390, 844, 34], [390, 664, 0], [375, 667, 0], [430, 932, 34], [820, 1180, 20], [1180, 820, 20], [844, 390, 21]] as const;

test("nothing on the calculator overlaps", () => {
  assert.equal(KEYS.length, 17);
  assert.equal(CELLS.length, 20);
  const all = [DISPLAY, SLOT, SOLAR, ...KEYS.map(keyRect)];
  all.forEach((a, i) => {
    assert.ok(a.x >= 0 && a.y >= 0 && a.x + a.width <= SHEET.width && a.y + a.height <= SHEET.height);
    all.slice(i + 1).forEach((b) => assert.ok(apart(a, b)));
  });
});

test("every key has air all around in its opening, however it lies there", () => {
  const caps = capsOf(new Float32Array(60));
  let tight = Infinity, wide = 0;
  CELLS.forEach((name, i) => {
    const r = solid(keyRect(name)), [x, y, , turn] = caps.slice(i * 12, i * 12 + 4) as unknown as [number, number, number, number];
    for (const [off, reach] of [[Math.abs(x - r.x), r.h], [Math.abs(y - r.y), r.w]] as const) { tight = Math.min(tight, DEPTH.gap - DEPTH.keyFoot - off - Math.abs(turn) * reach); wide = Math.max(wide, off); }
  });
  assert.ok(tight > 0.03, `${tight.toFixed(3)} mm are left`);
  assert.ok(wide > 0.1, "no key sits quite in the middle");
  assert.ok(KEY_TOP.less[0] > 0.4 && KEY_TOP.back > 0.2, "the walls of a key are seen from above");
});

test("a finger finds every key where the camera shows it", () => {
  for (const [w, h, bottom] of WINDOWS) {
    const p = places(w, h, 0, bottom), c = camera({ width: w, height: h, bottom }, w * 2, h * 2, [0, 0]);
    for (const [name, r] of Object.entries(p.keys)) {
      const k = solid(keyRect(name as KeyName)), [x, y] = pixelOf(c, [k.x, k.y, DEPTH.top], DEPTH.top);
      assert.ok(Math.hypot(x / 2 - r.x - r.width / 2, h - y / 2 - r.y - r.height / 2) < 1e-6, `${name} at ${w} × ${h}`);
    }
    const [a, b] = [p.keys["7"], p.keys["0"]];
    assert.ok(Math.abs(a.x - b.x) > 0.5 && Math.abs(a.x - b.x) < 0.02 * w, "it lies a little turned");
  }
});

test("the pictures of the surfaces show the whole case, and as much of the desk as a usual window does", () => {
  for (const [i, side] of [SHEET.width, SHEET.height].entries()) assert.ok(CASE_SIZE[i]! / 2 > side / 2 * MM + OUT, "the edge of the case has nothing to show");
  for (const [w, h, bottom] of WINDOWS) { const [x, y, pixel] = camera({ width: w, height: h, bottom }, w, h, [0, 0]).view; assert.ok(Math.abs(x) + w / 2 * pixel < DESK_SIZE[0] && Math.abs(y) + h / 2 * pixel < DESK_SIZE[1], `${w} × ${h}: the desk is seen again beside itself`); }
});

test("in every window the calculator is in sight, with room for its tape", () => {
  for (const [w, h, bottom] of WINDOWS) {
    const p = places(w, h, 0, bottom), all = [p.display, p.solar, ...Object.values(p.keys)];
    const name = `${w} × ${h}`, f = frame(w, h, bottom), end = f.top + SHEET.height * f.unit;
    for (const r of all) assert.ok(r.x >= 0 && r.y >= 0 && r.x + r.width <= w && r.y + r.height <= h - bottom, name);
    assert.ok(f.top > 0 && f.left > 0 && end <= h - bottom - 8, name);
    if (h < 500) continue;  // a phone on its side: keys first
    assert.ok(p.room >= (w < h ? 6 : 5), `${p.room} lines at ${name}`);
    const long = (lines: number): number => places(w, h, lines, bottom).tape.y + TAPE.last * f.unit;
    assert.ok(long(p.room) >= 0 && long(p.room + 1) < 4 * f.unit, `the oldest line in sight at ${name}`);
    if (w < h) {
      assert.ok(p.keys["7"].width > 43, "a finger hits a key");
      assert.ok(h - bottom - end < 0.05 * h, `low at ${name}`);
    } else {
      // The shadow of a body 9 mm high reaches about 6 mm further down than the body itself.
      const above = p.tape.y, below = h - end - 6 / MM * f.unit;
      assert.ok(Math.abs(above - below) < 0.03 * h, `${above} above and ${below} below at ${name}`);
      assert.ok(Math.abs((end - f.top) / h - 0.75) < 1e-6, name);
    }
  }
});

test("nothing moves when the tape prints", () => {
  for (const [w, h, bottom] of WINDOWS) {
    const { tape: stub, ...still } = places(w, h, 0, bottom), high = stub.height / frame(w, h, bottom).unit * MM;
    assert.ok(high > 0.8 && high < 4 && high + SLOT.y * MM >= 3 && high + SLOT.y * MM <= 4.05, `${high} mm of paper behind the body`);
    for (const lines of [1, 5, 60]) {
      const { tape: paper, ...now } = places(w, h, lines, bottom);
      assert.deepEqual(now, still, `${lines} lines at ${w} × ${h}`);
      assert.ok(Math.abs(paper.y + paper.height - frame(w, h, bottom).top) < 0.1);
    }
  }
});

test("segments", () => {
  assert.deepEqual(segments("8", 3), { cells: [0, 0, 127], more: false });
  assert.deepEqual(segments("−1.5", 4), { cells: [0, 64, 6 | POINT, 109], more: false });
  assert.deepEqual(segments("0,5", 2), { cells: [63 | POINT, 109], more: false });
  assert.deepEqual(segments("123", 2), { cells: [6, 91], more: true });
  assert.equal(segments("there isn't one.", 11), null);
  assert.equal(segments("no.", 11)?.cells.at(-1), 92 | POINT);
  const shapes = [..."0123456789"].map((d) => segments(d, 1)!.cells[0]);
  assert.equal(new Set(shapes).size, 10);
});

test("an arrow at either end of the digits has a cell of its own", () => {
  assert.deepEqual(segments("8▸", 3), { cells: [0, 127, RIGHT], more: false });
  assert.deepEqual(segments("◂8", 3), { cells: [0, LEFT, 127], more: false });
  for (const answer of ["9332621544▸", "◂262154439▸", "◂1421356237…"]) assert.equal(segments(answer, 11)?.more, false, answer);
  assert.equal(segments("◂262154439▸", 11)!.cells.filter((bits) => bits === LEFT || bits === RIGHT).length, 2);
  for (const answer of ["▸8", "8◂", "1▸2", "8▸8", "1◂2"]) assert.equal(segments(answer, 11), null, `${answer} is no number`);
});

/** A letter as its eight rows of five dots. */
function look(letter: string): string[] {
  const sheet = new Uint8Array(5 * 8);
  print(letter, sheet, 5, 0);
  return Array.from({ length: 8 }, (_, y) => Array.from(sheet.slice(y * 5, y * 5 + 5), (v) => (v ? "#" : ".")).join(""));
}

test("every sign the engine writes has a shape of its own, and small digits stand high or low", () => {
  const high = [..."⁰¹²³⁴⁵⁶⁷⁸⁹⁻"], low = [..."₀₁₂₃₄₅₆₇₈₉"], all = ["?", ..."0123456789×√", "∛", "∜", "*", ...high, ...low], empty = (rows: string[]): boolean => rows.every((r) => r === ".....");
  assert.equal(new Set(all.map((l) => look(l).join())).size, all.length);
  for (const l of high) assert.ok(empty(look(l).slice(5)) && !empty(look(l)), `${l} is above the line`);
  for (const l of low) assert.ok(empty(look(l).slice(0, 3)) && !empty(look(l).slice(7)), `${l} hangs below it`);
  assert.deepEqual(low.map((l) => look(l).slice(3)), high.slice(0, 10).map((l) => look(l).slice(0, 5)), "both are the same digits");
});

test("dots end at the right edge and are cut on the left", () => {
  const sheet = new Uint8Array(32 * 16);
  print("−−−−−−−1", sheet, 32, 1);
  const row = (y: number): string => Array.from(sheet.slice(y * 32, y * 32 + 32), (v) => (v ? "#" : ".")).join("");
  assert.equal(row(8).slice(-5), "..#..");
  assert.equal(row(14).slice(-5), ".###.");
  assert.equal(row(11).slice(-11, -6), "#####");
  assert.equal(row(3), ".".repeat(32));
});

test("every sign has a body, open air around it, and no crack in its strokes", () => {
  const { data, width } = legends();
  const at = (sign: string, x: number, y: number): number => data[Math.round(y) * width + SIGNS.indexOf(sign) * CELL + Math.round(x)]!;
  for (const sign of SIGNS) {
    let ink = 0;
    for (let y = 0; y < CELL; y++) for (let x = 0; x < CELL; x++) { if (at(sign, x, y) > 127) { ink++; assert.ok(x > 1 && y > 1 && x < CELL - 2 && y < CELL - 2, sign); } }
    assert.ok(ink > 15, sign);
  }
  // Around the bowl of a nought, along the middle of its stroke.
  for (let a = 0; a < 360; a += 3) {
    let best = 0;
    for (let r = 8; r < 32; r += 0.5) best = Math.max(best, at("0", CELL / 2 - 0.5 + Math.cos(a * Math.PI / 180) * r, CELL / 2 - 0.5 + Math.sin(a * Math.PI / 180) * r));
    assert.ok(best > 190, `${a}°: ${best}`);
  }
});

test("the offsets are a permutation in which neighbours are far apart", () => {
  const ranks = spread(), count = SPREAD * SPREAD;
  assert.equal(new Set(ranks).size, count);
  let near = 0;
  for (let i = 0; i < count; i++) near += Math.abs(ranks[i]! - ranks[(i + 1) % count]!);
  assert.ok(near / count > 0.38, `${near / count}, where chance alone gives 0.333`);
});

test("the numbers of a long run stay within 0 and 1 and do not repeat", () => {
  const seen = new Set<number>();
  for (let i = 0; i < 4096; i++) for (const v of chance(i).slice(0, 1)) { assert.ok(v >= 0 && v < 1); seen.add(v); }
  assert.ok(seen.size > 4090);
});

test("the parts at the top line up and have air", () => {
  assert.ok(SLOT.x === DISPLAY.x && SLOT.width === DISPLAY.width && TAPE.x === LCD.x && TAPE.width === LCD.width);
  assert.equal(SOLAR.x + SOLAR.width, DISPLAY.x + DISPLAY.width);
  assert.equal(SOLAR.y - SLOT.y - SLOT.height, 18);
  assert.equal(DISPLAY.y - SOLAR.y - SOLAR.height, 18);
  assert.ok(SLOT.y < 18 && SLOT.y > 12);
  assert.ok((TAPE.letters * 6 - 1) * TAPE.dot < TAPE.width - 25, "a margin beside the letters");
});

test("the paper lies on the lip, stays above the desk and in the box the rays look for it", () => {
  for (let lines = 0; lines <= 40; lines++) {
    const long = tapeLength(lines) * MM, c = bend(long);
    for (let v = -LIP; v <= long; v += 0.5) {
      const at = v / TAPE_PIECE + 1, i = Math.min(Math.floor(at), c.length - 3), u = at - i;
      const z = 0.5 * ((c[i]! - 2 * c[i + 1]! + c[i + 2]!) * u * u + 2 * (c[i + 1]! - c[i]!) * u + c[i]! + c[i + 1]!);
      assert.ok(z > 0.2 && z < highest(c, long) - TAPE_SIDE + 1e-6, `${lines} lines, ${v} mm: ${z}`);
      if (v < 0) assert.ok(z > DEPTH.top + 0.05 && z < DEPTH.top + (lines > 2 ? 0.4 : 1.7), `${lines} lines: ${z} on the lip`);
    }
  }
  assert.ok(SLOT.y * MM > FLAT && SLOT.y * MM > LIP && INSIDE < (SLOT.y + SLOT.height) * MM && SLOT.y + SLOT.height < SOLAR.y - 5, "the slot lies in the flat part of the top");
  assert.equal(tape("e", 3)[2]!.length, TAPE.letters);
});

test("the case reaches as far as is said, and its top is flat from where it is said", () => {
  const { shell, seam, top, foot, edge, base } = DEPTH;
  // How far a place is from the surface, as the shader has it: s beyond the sheet, z above the desk.
  const far = (s: number, z: number): number => {
    const lean = z > seam ? shell.lid : shell.tub, high = z > (top + foot) / 2, r = high ? edge : base;
    const a = (s - shell.seam + lean * (z - seam)) / Math.hypot(1, lean) + r, b = (high ? z - top : foot - z) + r;
    return Math.min(Math.max(a, b), 0) + Math.hypot(Math.max(a, 0), Math.max(b, 0)) - r;
  };
  const outline = (z: number): number => { let [a, b] = [-9, 9]; for (let i = 0; i < 40; i++) { const m = (a + b) / 2; if (far(m, z) < 0) a = m; else b = m; } return a; };
  const widest = Math.max(...Array.from({ length: 851 }, (_, i) => outline(foot + i / 100)));
  assert.ok(Math.abs(widest - OUT) < 1e-3, `${widest}, said ${OUT}`);
  assert.ok(Math.abs(far(-FLAT - 0.01, top)) < 1e-9 && far(-FLAT + 0.1, top) > 1e-3, `flat from ${FLAT}`);
  assert.ok(FLAT < 6 * MM, "what is printed and read on the top lies on its flat part");
  const phone = frame(390, 844);
  assert.ok(phone.left / phone.unit * MM > OUT + 0.5, "desk is seen beside it on a phone");
});

test("at every minute there is light to read by, and it changes slowly", () => {
  let before = 0;
  for (let m = 0; m <= 24 * 60; m++) {
    const l = light(m / 60), seen = l.exposure[1] * l.desk[1] / DESK[1];
    assert.ok(seen > 0.35 && seen < 1.2, `${m / 60}: ${seen}`);
    if (m) assert.ok(Math.abs(seen - before) < 0.05, `${m / 60}: ${before} to ${seen}`);
    before = seen;
  }
});

type Three = [number, number, number];
const hue = (c: Three): number => { const [, a, b] = oklab(c); return Math.atan2(b, a) * 180 / Math.PI; };
const times = (c: Three, k: Three | number): Three => c.map((v, i) => v * (typeof k === "number" ? k : k[i]!)) as Three;

test("the desk keeps its hue however bright it is, and only grows lighter", () => {
  let before = 0;
  for (const k of [0.1, 0.2, 0.4, 0.6, 0.8, 1, 1.4, 2, 3, 5]) {
    const c = tone(times(DESK, k)), [l, a, b] = oklab(c);
    assert.ok(Math.abs(hue(c) - hue(DESK)) < 0.1, `${k} times: ${hue(c)}°`);
    assert.ok(l > before && Math.max(...c) <= 1 && Math.min(...c) >= 0, `${k} times: ${c}`);
    if (k <= 2) assert.ok(Math.hypot(a, b) / l > 0.14, `${k} times: it grows grey`);
    before = l;
  }
});

test("no colour leaves the screen's range or turns", () => {
  for (const c of [[0.66, 0.07, 0.032], [0.375, 0.432, 0.305], [0.79, 0.777, 0.72], [0.02, 0.05, 0.7]] as Three[]) {
    for (let k = 0.1; k < 40; k *= 1.3) {
      const out = tone(times(c, k));
      assert.ok(Math.max(...out) < 1.02 && Math.min(...out) > -0.02, `${c} ${k} times: ${out}`);
      if (Math.max(...out) < 0.99) assert.ok(Math.abs(hue(out) - hue(c)) < 1, `${c} ${k} times: ${hue(out)}°`);
    }
  }
});

test("what is around the picture has the desk's colour at every hour and changes without a step", () => {
  let before = brow(24 - 1 / 60);
  for (let minute = 0; minute < 1440; minute++) {
    const now = brow(minute / 60), [r, g, b] = now;
    assert.ok(r > g * 1.2 && g > b * 1.35 && r <= 255 && b >= 0, `${minute / 60} h: ${now.join()}`);
    now.forEach((v, i) => { assert.ok(Math.abs(v - before[i]!) <= 6, `${minute / 60} h: ${before.join()} to ${now.join()}`); });
    before = now;
  }
});

test("the desk has the same colour at every hour with light", () => {
  for (let m = 0; m < 24 * 60; m += 5) {
    const l = light(m / 60), seen = hue(times(l.desk, l.exposure));
    assert.ok(Math.abs(seen - hue(DESK)) < 4, `${m / 60}: ${seen}°`);
  }
});

test("drawing in software is recognised by name", () => {
  for (const name of ["ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero)), SwiftShader driver)", "llvmpipe (LLVM 20.1, 256 bits)", "ANGLE (Microsoft, Microsoft Basic Render Driver Direct3D11)"]) assert.ok(isSoftware(name), name);
  for (const name of ["ANGLE (NVIDIA Corporation, NVIDIA GeForce RTX 5090/PCIe/SSE2, OpenGL 4.6)", "Apple GPU", "ANGLE (AMD, AMD Radeon Graphics Direct3D11)"]) assert.ok(!isSoftware(name), name);
});

test("without a usable graphics card there is no picture", async () => {
  const canvas = (context: unknown): HTMLCanvasElement => ({ getContext: () => context }) as unknown as HTMLCanvasElement;
  assert.equal(await open(canvas(null)), null);
  assert.equal(await open(canvas({ getExtension: () => ({ UNMASKED_RENDERER_WEBGL: 1 }), getParameter: () => "Google SwiftShader" })), null);
});

/** Opens the picture on a card that is not there. Whoever is told that it failed closes it, as the page does. */
async function shown(card: Card, options: Options = {}): Promise<{ picture: Picture; failed: string[]; hold: (key: boolean) => void }> {
  const failed: string[] = [];
  let picture: Picture | null = null, ended = false;
  const opening = open(card.canvas, { enough: 2, ...options, failed: (error) => { failed.push(String(error)); picture?.stop(); } }).finally(() => { ended = true; });
  await card.run(() => ended);
  picture = await opening;
  const hold = (key: boolean): void => { picture!.show(scene("product", 0, key ? { down: new Map([["7", [0, 0]]] as const) } : {})); };
  picture!.resize(390, 300, 1);
  hold(false);
  return { picture: picture!, failed, hold };
}
const made = (card: Card, name: string): Made => card.made.find((m) => m.name === name)!;
const together = (card: Card): boolean => made(card, "film").from === made(card, "sample").from;

test("who is pressing keys gets the large programs one at a time, and who is not gets two together", async (t: Context) => {
  for (const pressing of [false, true]) {
    const card = new Card(t), { picture, hold } = await shown(card);
    if (pressing) for (let at = 100; at < 20_000; at += 200) { card.at(at, () => { hold(true); }); card.at(at + 100, () => { hold(false); }); }
    await card.run(() => picture.stats().samples > 0);
    const [sample, merge] = ["sample", "merge"].map((name) => made(card, name)) as [Made, Made];
    if (pressing) assert.ok(sample.from > 4000 && merge.from - sample.to > 600, `${sample.from}, ${merge.from}`);
    else assert.ok(together(card) && sample.from < 1500, `${sample.from}, ${merge.from}`);
    picture.stop();
  }
});

test("a key counts from the moment it is pressed or let go, also while the card shows no picture", async (t: Context) => {
  for (const held of [false, true]) {
    const begin = async (): Promise<Awaited<ReturnType<typeof shown>> & { card: Card }> => { const card = new Card(t), all = await shown(card); all.hold(held); return { card, ...all }; };
    const calm = await begin();
    await calm.card.run(() => calm.picture.stats().samples > 0);
    const { from, to } = made(calm.card, "sample"), over = made(calm.card, "merge").from;
    assert.ok(together(calm.card) && over - to < 100);
    // While the driver ends the first large program there is no frame that could tell of the key.
    for (const at of [...Array.from({ length: 12 }, (_, i) => from + (to - from) * i / 11), ...Array.from({ length: 12 }, (_, i) => over - 0.5 - 2 * i)]) {
      const { card, picture, hold } = await begin();
      card.at(at, () => { hold(!held); });
      await card.run(() => picture.stats().samples > 0);
      const wait = made(card, "merge").from - at;
      assert.ok(!together(card) || wait >= 250, `${held ? "let go" : "pressed"} ${wait.toFixed(1)} ms before two at once`);
      picture.stop();
    }
  }
});

test("nothing is made for a picture that is closed, also where a browser cannot give the card back", async (t: Context) => {
  // Also when it is closed after the card was taken away, and the card comes back after that.
  for (const [closes, back] of [[true, 0], [false, 0], [true, 20], [false, 20]] as const) for (const name of ["first", "shade", "film", "sample", "merge", "sway"]) {
    const card = new Card(t, { quick: 20, closes }), { picture, failed } = await shown(card);
    await card.run(() => !!made(card, name));
    const before = card.made.length;
    if (back) { card.lose(back); card.at(card.now + back / 2, () => { picture.stop(); }); } else picture.stop();
    // It comes to an end, and nobody waits for anything any more.
    await card.run();
    assert.deepEqual([card.made.length, failed, card.forced], [before, [], []], name);
  }
});

test("a card that is given back is asked for everything again, and drawn on like one at the opening", async (t: Context) => {
  /** What is drawn on the last of these cards: how often the first picture, and everything from the whole one on until it is at rest. */
  const drawn = async (cards: readonly Kind[], clock: boolean): Promise<[first: number, whole: string]> => {
    const kinds = cards.map((kind) => ({ ...kind, clock })), card = new Card(t, { cards: kinds }), { picture, failed } = await shown(card, { enough: 64 }), rests = (): boolean => picture.stats().still && picture.stats().leaves;
    for (const [i] of kinds.entries()) { if (i) card.lose(BEAT); await card.run(() => card.card === i && rests()); }
    assert.deepEqual([failed, card.dead], [[], []]);
    picture.stop();
    const all = card.drawn.filter((d) => d.card === kinds.length - 1).map((d) => d.name), grown = all.indexOf("merge");
    return [all.slice(0, grown).filter((name) => name === "shade").length, all.slice(grown).join(" ")];
  };
  // The next card need not be as quick as the one before: a computer can have two.
  for (const clock of [true, false]) for (const [before, after] of [[0.1, 0.1], [0.02, 2], [2, 0.02]] as const) {
    const [again, whole] = await drawn([{ pass: before }, { pass: after }], clock), [once, opening] = await drawn([{ pass: after }], clock);
    assert.equal(whole, opening, `${before} and then ${after} ms`);
    // It rests until the whole one comes, though its shade may still be coming then.
    assert.ok(again <= once && once < 20, `the first picture is drawn ${again} times, and ${once} at the opening`);
  }
});

test("a card that is given back and cannot draw the picture is told of, as at the opening", async (t: Context) => {
  for (const kind of [{ name: "Google SwiftShader" }, { light: false }]) for (const name of ["first", "merge", "sway"]) {
    const card = new Card(t, { quick: 20, cards: [{}, kind] }), { failed } = await shown(card);
    await card.run(() => !!made(card, name));
    card.lose(5);
    await card.run();
    assert.deepEqual([failed.length, card.made.filter((m) => m.card === 1)], [1, []], `${JSON.stringify(kind)} at ${name}`);
  }
});

test("when the picture is made ready, or never will be, nobody waits for anything", async (t: Context) => {
  const undisturbed = new Card(t, { quick: 20 }), { picture } = await shown(undisturbed);
  await undisturbed.run();
  assert.ok(picture.stats().leaves && undisturbed.waits > 30);
  // The card is taken away for good at any moment.
  for (let when = 1; when <= undisturbed.waits; when++) {
    const card = new Card(t, { quick: 20 });
    card.waited = (waits) => { if (waits === when) card.lose(); };
    const { failed, hold } = await shown(card);
    await card.run();
    assert.deepEqual([card.lost, failed], [true, []]);
    const before = card.frames;
    hold(true); hold(false);
    await card.run();
    assert.equal(card.frames, before, `taken at wait ${when}: a frame is asked for that cannot be drawn`);
  }
  // Or it is to stay with the first picture, or the card refuses a program and nobody closes the picture.
  const only = new Card(t, { quick: 20 });
  await shown(only, { first: "only" });
  await only.run();
  for (const refused of ["film", "sample", "merge", "sway"]) {
    const card = new Card(t, { quick: 20, refused }), failed: string[] = [];
    let opened: Picture | null | undefined;
    void open(card.canvas, { failed: (error) => { failed.push(String(error)); } }).then((p) => { opened = p; });
    await card.run(() => !!opened);
    opened!.resize(390, 300, 1); opened!.show(scene("product", 0, {}));
    await card.run();
    assert.deepEqual(failed, [`Error: ${refused} is refused`]);
  }
});

test("a card that is taken away and comes back shows the whole picture again, in sight or not", async (t: Context) => {
  // At once, and between two questions: a window behind others asks once a second.
  for (const first of [true, false]) for (const [hidden, back] of [[false, 0], [false, 5], [true, 5]] as const) for (const name of ["first", "shade", "film", "sample", "merge", "sway"]) {
    const card = new Card(t, { quick: 20 }), told = `${first ? "" : "whole at once, "}${hidden ? "hidden, " : ""}taken at ${name}, back after ${back} ms`;
    let taken = false;
    card.waited = () => { if (!taken && made(card, name)) { taken = true; card.hidden = hidden; card.lose(back); } };
    const { picture, failed } = await shown(card, { first });
    await card.run(() => taken && !card.lost && card.hidden && card.now > 60_000, 70_000);
    card.hidden = false;
    await card.run(() => card.card === 1 && picture.stats().samples > 0, 90_000);
    assert.deepEqual([taken, failed, card.dead, card.forced], [true, [], [], []], told);
    assert.ok(card.card === 1 && picture.stats().samples > 0, `${told}: it is not whole`);
    picture.stop();
  }
});

test("when the card refuses one of two programs the page is told once, and nothing is made after it", async (t: Context) => {
  for (const refused of ["film", "sample", "merge"]) {
    const card = new Card(t, { quick: 20, refused }), { failed } = await shown(card);
    await card.run();
    assert.deepEqual(failed, [`Error: ${refused} is refused`]);
    assert.equal(card.made.at(-1)!.name, refused === "film" ? "sample" : refused);
  }
});

test("no shader raises to a power what may be less than nothing", () => {
  // Rounding makes a cosine a little larger than 1, and 1 less that has no fifth power: such a point is black, or keeps an old light for ever.
  const powers = [SAMPLE, MERGE, SHOW, SWAY, SHADE].flatMap((shader) => [...shader.matchAll(/\bpow\(.{12}/g)].map(([text]) => text));
  assert.ok(powers.length >= 2);
  for (const text of powers) assert.ok(text.startsWith("pow(max("), text);
});

test("every ray has chance of its own for all it asks", () => {
  const asked = [...RAYS.matchAll(/\brnd\((\d+)\)/g)].map((m) => Number(m[1]));
  assert.ok(asked.length > 8);
  assert.equal(Math.max(...asked), PAIRS - 1, "as many pairs as are asked for");
  assert.ok(chance(1).every((v) => v >= 0 && v < 1) && new Set(chance(1)).size === PAIRS * 2);
});

test("whoever draws the legends without the shader is told the same as the shader", () => {
  const caps = capsOf(new Array<number>(60).fill(0)), [, high, zero, wide, sum, mark] = /high=([\d.]+)\*\(key==15\?([\d.]+):1\.\).*?\*([\d.]+):high.*?pale\?(-[\d.]+):.*?\?([\d.]+):0\./s.exec(RAYS)!.map(Number);
  CELLS.forEach((name, cell) => {
    if (CELLS.indexOf(name) !== cell) return;
    const at = printed(cell), told = [-at.x, -at.y, at.turn, at.heavier];
    told.forEach((value, i) => assert.ok(Math.abs(value - caps[cell * 12 + 8 + i]!) < 1e-6, `${name}: ${told}`));
    assert.ok(Math.abs(at.height - high! * (name === "0" ? zero! : 1)) < 1e-5, `${name} is ${at.height} tall`);
    assert.equal(at.wide, name === "0" ? wide : 1);
    assert.equal(at.down, "÷×−+=".includes(name) ? sum : name === "." ? mark : 0, name);
  });
});
