import assert from "node:assert/strict";
import { test } from "node:test";
import { DOTS, FEW, ROWS, blows, print } from "../src/picture/letters.ts";
import { LEAST, pieces, signs, taken } from "./print.ts";

const W = 40, H = 20;
/** Paper that is lit less and less to the right, with a few dark places on it: from column x and row y, counted from below, so wide and high, and what is left of the light there. */
function paper(...dark: [x: number, y: number, w: number, h: number, left: number][]): Uint8Array {
  const out = new Uint8Array(W * H * 4).fill(255);
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
    const left = dark.find(([x0, y0, w, h]) => x >= x0 && x < x0 + w && y >= y0 && y < y0 + h)?.[4] ?? 1;
    out.fill(Math.round((230 - 2 * x) * left), (y * W + x) * 4, (y * W + x) * 4 + 3);
  }
  return out;
}

test("the print is measured sign by sign", () => {
  // A sign of two strokes, one with a dark place in it; far enough away a pale point, in weaker light.
  const found = signs(paper(), paper([5, 6, 2, 7, 0.6], [8, 6, 1, 7, 0.3], [30, 6, 2, 2, 0.85]), W, 2);
  assert.equal(found.length, 2);
  const [sign, point] = found as [typeof found[0], typeof found[0]];
  assert.deepEqual([Math.round(sign.x), Math.round(sign.y)], [6, 10], "where it stands, from the upper left corner");
  assert.ok(sign.contrast > 3, `the darkest of it counts: ${sign.contrast}`);
  assert.ok(point.contrast > 1.2 && point.contrast < LEAST, `a pale point is too faint: ${point.contrast}`);
});

test("a sign that is not there is not found, and light is no ink", () => {
  assert.equal(signs(paper(), paper(), W, 2).length, 0);
  assert.equal(signs(paper([5, 6, 2, 2, 0.5]), paper(), W, 2).length, 0, "what became brighter");
  assert.equal(signs(paper(), paper([5, 6, 2, 2, 0.5]), W, 2, 9).length, 0, "what lies below the tape");
});

test("what tells one sign from another is known", () => {
  const all = taken(), of = (sign: string, as: string): string => { const one = all.find((t) => t.sign === sign && t.as === as); return one ? `${one.lost.map((at) => `${at % 8},${at >> 3}`).join(" ")}|${one.extra.map((at) => `${at % 8},${at >> 3}`).join(" ")}` : "nothing"; };
  assert.equal(of("÷", "−"), "2,1 2,5|", "its two points");
  assert.equal(of("÷", "without 2,1"), "2,1|", "and each of them");
  assert.equal(of("÷", "+"), "|2,2 2,4", "the gaps between them and the line");
  assert.equal(of(",", "."), "2,6 1,7|", "the tail, wherever the point stands");
  assert.equal(of(",", "without 1,7"), "1,7|", "and its tip");
  assert.equal(of("=", "without 0,2 1,2 2,2 3,2 4,2"), "0,2 1,2 2,2 3,2 4,2|", "one of its lines");
  assert.equal(of("!", "without 2,6"), "2,6|");
  assert.ok(of("8", "0") !== "nothing", "two digits, however much they differ");
  assert.equal(of("7", "π"), "nothing", "nobody takes one for the other");
  assert.equal(all.filter(({ sign, as }) => sign === "×" && as === "x").length, 0, "the same sign in another row is no other one");
});

test("no two signs are drawn alike, but for those that only stand higher or lower", () => {
  const shape = (sign: string): string => { const all = DOTS[sign]!.flatMap((bits, x) => Array.from({ length: ROWS }, (_, y) => ({ x, y })).filter(({ y }) => (bits >> y) & 1)), left = Math.min(...all.map(({ x }) => x)), top = Math.min(...all.map(({ y }) => y)); return all.map(({ x, y }) => `${x - left},${y - top}`).join(" "); };
  const all = new Map<string, string>();
  for (const sign of Object.keys(DOTS)) if (/[^ \u{e000}-\u{f8ff}]/u.test(sign)) all.set(shape(sign), (all.get(shape(sign)) ?? "") + sign);
  assert.equal([...all.values()].filter((same) => [...same].length > 1).join(" "), "−_ ×x ,' ⁰₀ ¹₁ ²₂ ³₃ ⁴₄ ⁵₅ ⁶₆ ⁷₇ ⁸₈ ⁹₉");
});

test("the smaller a piece of a sign, the more of the blow gets each of its dots", () => {
  const width = 29, sheet = new Uint8Array(width * ROWS * 2);
  // The tail of a comma touches the row of dots below, but not the letter there.
  print("÷.8,", sheet, width, 0); print("8÷88", sheet, width, 1);
  const blow = blows(sheet, width), at = (letter: number, x: number, y: number, line = 0): number => blow[(line * ROWS + y) * width + width + 1 - (4 - letter) * 6 + x]!;
  assert.deepEqual([at(0, 2, 1), at(0, 2, 5)], [255, 255], "the points of a division sign are alone");
  assert.equal(at(0, 0, 3), 51, "its line has five");
  assert.equal(at(1, 1, 5), 63, "a point four");
  assert.deepEqual([at(3, 2, 4), at(3, 1, 7)], [42, 42], "a comma six, with its tail");
  assert.deepEqual([at(2, 1, 0), at(0, 1, 0, 1), at(3, 1, 0, 1)], [0, 0, 0], "a digit is struck as a digit");
  assert.equal(at(0, 2, 2), 0, "where nothing is printed there is no blow");
});

test("the operations are small signs, and the digits are not, but for the 1", () => {
  const most = (sign: string): number => Math.max(...pieces(DOTS[sign]!.flatMap((bits, x) => Array.from({ length: ROWS }, (_, y) => y * 8 + x).filter((_, y) => (bits >> y) & 1))).map((piece) => piece.length));
  for (const sign of "+−×÷=.,;:!()/|1") assert.ok(most(sign) <= FEW, sign);
  for (const sign of "023456789") assert.ok(most(sign) > FEW, sign);
});
