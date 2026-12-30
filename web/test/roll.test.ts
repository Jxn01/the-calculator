import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { cupped, grounds, lying, tear } from "../src/roll.ts";
import { MM, SHEET, TAPE, tapeLength } from "../src/picture/layout.ts";
import { bend } from "../src/picture/paper.ts";
import { TAPE_PIECE } from "../src/picture/measures.ts";
import { SHAPES } from "../src/picture/shapes.ts";

test("the paper is torn as it is in the picture", () => {
  // The picture's own formula, which reads almost the same in both languages.
  const [text] = /float torn\(.*?\nfloat tear\(.*?\n\}/s.exec(SHAPES)!;
  const formula = text!.replace(/float (\w+)\(float (\w+)\)/g, "function $1($2)").replace(/\bfloat /g, "let ");
  const { sin, sqrt, abs, min, floor } = Math, mix = (a: number, b: number, t: number): number => a + (b - a) * t;
  const smoothstep = (from: number, to: number, v: number): number => { const t = Math.min(1, Math.max(0, (v - from) / (to - from))); return t * t * (3 - 2 * t); };
  const theirs = new Function("sin", "sqrt", "abs", "min", "floor", "mix", "smoothstep", "fract", "tapeEnd", `${formula}; return tear;`)(sin, sqrt, abs, min, floor, mix, smoothstep, (v: number) => v - floor(v), 0) as (x: number) => number;
  for (let place = TAPE.x; place <= TAPE.x + TAPE.width; place += 0.7) {
    const wanted = theirs((place - SHEET.width / 2) * MM) / MM;
    assert.ok(Math.abs(tear(place) - wanted) < 0.02, `at ${place}: ${tear(place)} and not ${wanted}`);
  }
});

test("the paper lies as it does in the picture", () => {
  for (let lines = 0; lines < 40; lines++) {
    const long = tapeLength(lines) * MM, heights = bend(long);
    for (let way = 0; way < Math.min(long, 170); way++) {
      // The picture's paper is a chain of parabolas between heights that lie a piece apart.
      const at = way / TAPE_PIECE + 1, i = Math.floor(at), u = at - i, [a, b, c] = [heights[i]!, heights[i + 1]!, heights[i + 2]!];
      const theirs = ((a - 2 * b + c) * u * u + 2 * (b - a) * u + a + b) / 2;
      assert.ok(Math.abs(lying(way, long) - theirs) < 0.01, `${lines} lines, ${way} mm from the slot: ${lying(way, long)} and not ${theirs}`);
    }
  }
});

test("the plain tape bends across as the one in the picture does", () => {
  const cup = Number(/CUP=([\d.]+)/.exec(SHAPES)![1]), middle = TAPE.x + TAPE.width / 2;
  for (const x of [TAPE.x, middle - 50, middle, TAPE.x + TAPE.width]) assert.ok(Math.abs(cupped(x) - cup * ((x - middle) * MM) ** 2) < 0.01, `at ${x}: ${cupped(x)}`);
});

test("the shadow of the paper falls on a case that ends where the drawn one does", () => {
  /** Only notes what is drawn. */
  class Path { readonly corners: number[][] = []; rect(): void { /* the desk */ } moveTo(): void { /* at the end */ } lineTo(): void { /* down the side */ } closePath(): void { /* done */ } arcTo(...corner: number[]): void { this.corners.push(corner); } }
  const before = globalThis.Path2D;
  globalThis.Path2D = Path as unknown as typeof Path2D;
  try {
    const css = readFileSync(new URL("../static/style.css", import.meta.url), "utf8"), [, top, side, round] = /\.case,#sheet::after\{inset:calc\(var\(--u\)\*([\d.-]+)\) calc\(var\(--u\)\*([\d.-]+)\) [^;]*;border-radius:calc\(var\(--u\)\*([\d.]+)\)\}/.exec(css)!.map(Number);
    for (const ground of grounds() as unknown as Path[]) {
      const [left, right] = ground.corners;
      assert.deepEqual([left![0], left![1], left![4]], [side, top, round], "its left side, its back and how round it is");
      assert.deepEqual([right![0], right![1], right![4]], [SHEET.width - side!, top, round], "its right side");
    }
  } finally { globalThis.Path2D = before; }
});
