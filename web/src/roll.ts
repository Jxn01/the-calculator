// Draws the paper of the tape on a canvas, in the shape and at the place of the picture's, and the shadow it throws.
import { Pane, WIDTH } from "./ink.ts";
import { DEPTH, type Frame, MM, type Rect, SHEET, SLOT, TAPE, frame, tapeLength } from "./picture/layout.ts";
import { ROWS, STEP, print } from "./picture/letters.ts";

/** The eye stands so high above the desk, in millimetres, and so far below the back of the body, in units; and the paper is seen a little higher than where it lies. */
const EYE = 450, STAND = 742, HIGHER = 1.2, MIDDLE = SHEET.width / 2;
/** The end of a short tape stands up towards the eye: so much further out it can be seen, in units. */
export const NEARER = 8;
/** The paper is seen down to here: the front of the slot hides the rest. */
const END = SLOT.y + 1.5;
/** The plain paper in the light of the day, and what the print leaves of the light. */
const PAPER = [226, 220, 216], PRINT = "#686775";
/** From one place of a printed letter to those it can run together with, and what lies around the corner between them. */
const WAYS: readonly (readonly [number, ...number[]])[] = [[0], [1], [WIDTH], [WIDTH + 1, 1, WIDTH], [WIDTH - 1, -1, WIDTH]];
type Pen = CanvasRenderingContext2D;

/** The paper is a chain of parabolas, each so many millimetres long, between points that shape them. */
const PIECE = 9;
export function curve(point: (i: number) => number, way: number): number {
  const at = way / PIECE + 1, first = Math.floor(at), u = at - first, a = point(first), b = point(first + 1), c = point(first + 2);
  return ((a - 2 * b + c) * u * u + 2 * (b - a) * u + a + b) / 2;
}

/**
 * How high the paper of a tape at rest lies above the desk so far from the back of the body, all in millimetres: a short one stands up from the lip, a long one
 * falls to the desk, in a shallow wave, and keeps the bend of its roll towards the cut. It is the picture's paper.
 */
export const lying = (way: number, long: number): number => curve((i) => {
  const smooth = (from: number, to: number, v: number): number => { const t = Math.min(1, Math.max(0, (v - from) / (to - from))); return t * t * (3 - 2 * t); };
  const v = (i - 1.5) * PIECE, up = Math.min(v, 9) + 2.732, stands = DEPTH.top + 0.12 * up + 0.075 * up * up - 1.369, curl = Math.max(0, v - Math.max(3, long - 30)) / 30;
  const wave = 2.2 * smooth(46, 68, v) * (1 - smooth(72, 100, v)) + 0.9 * smooth(105, 130, v) * (1 - smooth(130, 155, v));
  const lies = Math.max(0.25, 9.3 - 8.9 * smooth(-3, 48, v) + wave * (1 - smooth(long - 30, long, v)) + 6.5 * smooth(10, 26, long) * curl * curl);
  return stands + (lies - stands) * smooth(1, 18, long);
}, way);

/** How far the end of the paper reaches past its length at a place, in units: torn along small teeth and ripped in two places, as the picture's is. */
export function tear(place: number): number {
  const { sin, floor, abs, min, max } = Math, part = (v: number) => v - floor(v);
  const x = (place - MIDDLE) * MM, s = x / 1.42 + 0.05 * sin(x * 0.83), k = floor(s), a = (x + 17) / 12, b = (21 - x) / 8;
  const back = (v: number, from: number) => { const t = min(1, max(0, (v - from) / (1 - from))); return 1 - t * t * (3 - 2 * t); };
  const ran = a > 0 && a < 1 ? 1.2 * a * a * back(a, 0.88) : b > 0 && b < 1 ? 0.7 * b ** 1.5 * back(b, 0.8) : 0, ripped = min(4 * ran, 1);
  const tooth = (0.46 + 0.16 * part(sin((k + 0.3) * 12.9) * 437.5) ** 2) * (0.88 + 0.2 * sin(x * 0.53 + 0.4) * sin(x * 0.17 + 1)) * abs(2 * (s - k) - 1);
  return (0.16 - tooth * (1 - ripped) - (0.2 + ran + 0.07 * sin(x * 3.7 + 1) + 0.04 * sin(x * 8.3)) * ripped + 0.015 * sin(x * 9) * sin(x * 3.1) + 0.3 * sin(x * 0.09 + 0.8)) / MM;
}

/** How a tape lies while it is printed. */
export interface Lies {
  /** From the back of the body to its end, in units. */
  long: number;
  /** How high above the desk it is so far from the back of the body, in millimetres. */
  high: (way: number) => number;
  /** How much of the newest line is still to come out of the slot, 0 to 1. */
  feed: number;
}

export const atRest = (lines: number): Lies => {
  const long = tapeLength(lines);
  return { long, high: (way) => lying(way, long * MM), feed: 0 };
};

/** Where a point is seen that lies at x and y on the sheet, so many millimetres above the desk: what is nearer to the eye is seen further out than the top of the body. */
const seen = (x: number, y: number, high: number): [number, number] => {
  const k = (EYE - DEPTH.top) / (EYE - high);
  return [MIDDLE + (x - MIDDLE) * k, STAND + (y - STAND) * k];
};

/** It bends across as well: so much higher than its middle it is there, in millimetres. */
export const cupped = (x: number): number => 0.0027 * ((x - TAPE.x - TAPE.width / 2) * MM) ** 2;

/** The outline of the paper, each point put where `place` wants it: told x and y on the sheet, and how high it is there. */
function outline({ long, high }: Lies, place: (x: number, y: number, high: number) => [number, number]): Path2D {
  const path = new Path2D(), right = TAPE.x + TAPE.width, to = (x: number, y: number) => path.lineTo(...place(x, y, high(Math.max(0, -y) * MM) + cupped(x)));
  for (let y = END; y > -long; y -= 6) to(TAPE.x, y);
  for (let x = TAPE.x; x <= right; x += 0.8) to(x, -long - tear(x));
  for (let y = -long; y < END; y += 6) to(right, y);
  to(right, END);
  path.closePath();
  return path;
}

const rgb = (values: readonly number[]): string => `rgb(${values.map(Math.round).join()})`;

/** How bright paper is at a place of a way along which it is so high, all in millimetres. Where it rises towards the light it turns away from it. The light throws the shadow of each millimetre of height so far back along the way. */
const lit = (high: Lies["high"], way: number, back: number): number => { const rises = high(way + 0.5) - high(way - 0.5); return (0.3 + 0.7 * (1 - rises * back) / Math.hypot(1, rises)) ** 0.45; };

/**
 * Draws the paper: `fill` puts the light on it, on more than the paper, as it is on paper that lies as `usual`. No more of the tape than `most`, in units, is ever
 * in sight.
 */
export function paper(pen: Pen, rows: readonly string[], lies: Lies, most: number, falls: Falls, fill: () => void, usual: Lies["high"] = () => 0): void {
  const right = TAPE.x + TAPE.width;
  const place = (x: number, y: number, high: number): [number, number] => { const [a, b] = seen(x, y, high); return y > 0 ? [x, y] : [a, b - HIGHER]; };
  pen.save(); pen.clip(outline(lies, place)); fill(); pen.restore();
  // Where it stands up it is darker, and in the slot.
  const from = -Math.min(lies.long, most), bend = pen.createLinearGradient(0, from, 0, END), down = falls(MIDDLE, 0, 1)[1] * MM;
  for (let i = 0; i <= 40; i++) {
    const y = from + (END - from) * i / 40, way = -y * MM;
    bend.addColorStop(i / 40, `rgb(0 0 0/${Math.max(0, 1 - lit(lies.high, way, down) / lit(usual, way, down) + (y > SLOT.y ? 0.2 : 0))})`);
  }
  pen.fillStyle = bend;
  pen.fill(outline(lies, place));

  const text = new Path2D(), dots = new Uint8Array(WIDTH * ROWS), end = right - (TAPE.width - (TAPE.letters * STEP - 1) * TAPE.dot) / 2;
  for (let back = 0; back < rows.length; back++) {
    const row = rows[rows.length - 1 - back]!, top = -TAPE.first - (back + 1 - lies.feed) * TAPE.line;
    if (-top - TAPE.line > most) break;
    print(row, dots.fill(0), WIDTH, 0);
    const at = (i: number): [number, number] => { const y = top + (Math.floor(i / WIDTH) + 0.5) * TAPE.dot; return place(end - (WIDTH - i % WIDTH - 0.5) * TAPE.dot, y, lies.high(-y * MM)); };
    dots.forEach((on, i) => {
      // What lies side by side has run together into strokes, and what touches at a corner as well, where no other way leads around it.
      if (on) for (const [next, ...around] of WAYS) if (dots[i + next] && !around.some((way) => dots[i + way])) {
        const [x, y] = at(i), [toX, toY] = at(i + next);
        text.moveTo(x, y); text.lineTo(toX + 0.01, toY);
      }
    });
  }
  // The line under the head is there already, but the case hides it.
  pen.save();
  pen.beginPath(); pen.rect(TAPE.x, -9999, TAPE.width, 9999 + END); pen.clip();
  pen.globalCompositeOperation = "multiply";
  pen.strokeStyle = PRINT; pen.lineWidth = TAPE.dot * 1.1; pen.lineCap = "round";
  pen.stroke(text);
  pen.restore();
}

/** Where on the desk the shadow of a point falls that lies at x and y on the sheet, so many millimetres above it. */
export type Falls = (x: number, y: number, high: number) => [number, number];
/** The shadow of the paper, and the colours that the desk and the body have in it. */
export interface Shadow { falls: Falls; desk: string; body: string }

/** What is desk and what is body, as they are seen where the paper comes out. In front of the slot no shadow of the paper falls on the body. */
export function grounds(): readonly [desk: Path2D, body: Path2D] {
  const desk = new Path2D(), body = new Path2D(), [left, top, right] = [-5.6, 1.3, SHEET.width + 5.6];
  desk.rect(-9999, -9999, 19999, 19999);
  for (const [part, end] of [[desk, 999], [body, 17]] as const) {
    part.moveTo(left, end); part.arcTo(left, top, 99, top, 28); part.arcTo(right, top, right, end, 28); part.lineTo(right, end); part.closePath();
  }
  return [desk, body];
}

/** Throws the shadow of the paper on one of them, which lies so high, in millimetres. It is so soft, and falls only a part of the way when the light comes from everywhere. */
export function cast(pen: Pen, lies: Lies, falls: Falls, colour: string, on: Path2D, ground: number, soft = 3, part = 1): void {
  const { a, b } = pen.getTransform(), k = Math.hypot(a, b), away = pen.canvas.width * 2;
  pen.save();
  pen.clip(on, "evenodd");
  // Only the soft shadow of the shape is wanted, so the shape itself is drawn far away.
  pen.shadowColor = colour; pen.shadowBlur = soft * k; pen.shadowOffsetX = away;
  pen.translate(-away * a / k / k, away * b / k / k);
  pen.fill(outline(lies, (x, y, high) => { const [sx, sy] = falls(x, y, high - ground); return seen(x + (sx - x) * part, y + (sy - y) * part, ground); }));
  pen.restore();
}

/** Throws the shadow of the paper on the desk and on the body. */
export function shade(pen: Pen, lies: Lies, { falls, desk, body }: Shadow): void {
  const [beside, back] = grounds();
  cast(pen, lies, falls, desk, beside, 0);
  cast(pen, lies, falls, body, back, DEPTH.top);
}

/** So far to each side of the body the shadow of the paper can fall, in units. */
const ASIDE = 230;

/** A row of the plain tape comes out in so many milliseconds. */
const FEED = 110;

/** The tape of the plain calculator, from its torn end to the slot. The page turns it with the sheet. */
export class Tape {
  readonly #canvas: HTMLCanvasElement;
  readonly #pen: CanvasRenderingContext2D | null;
  readonly #shade: Pane;
  readonly #calm: boolean;
  #unit = 1; #dpr = 1; #most = 0;
  #rows: readonly string[] = [];
  #hidden = false;
  /** What the light leaves of white, and the shadow it makes. */
  #light: readonly number[] = [];
  #shadow: Shadow | null = null;
  constructor(canvas: HTMLCanvasElement, shade: HTMLCanvasElement, calm: boolean) {
    this.#canvas = canvas;
    this.#pen = canvas.getContext("2d");
    this.#shade = new Pane(shade);
    this.#calm = calm;
  }

  /** Puts it where it belongs in a window of this size. */
  fit(width: number, height: number, dpr: number, bottom: number): void {
    const place = frame(width, height, bottom);
    [this.#unit, this.#dpr, this.#most] = [place.unit, dpr, place.top / place.unit];
    this.#shade.fit(above(place), place, dpr);
    this.#draw();
  }

  shine(light: readonly number[], shadow: Shadow): void {
    [this.#light, this.#shadow] = [light, shadow];
    this.#draw();
  }

  /** Prints what is new. While a picture hides it, nothing is drawn, and afterwards everything is there at once. */
  show(rows: readonly string[], hidden: boolean): void {
    const before = this.#rows, back = this.#hidden && !hidden;
    [this.#rows, this.#hidden] = [rows, hidden];
    if (rows === before && !back) return;
    this.#draw();
    if (this.#calm || back || hidden) return;
    const paper = this.#canvas, left = parseFloat(getComputedStyle(paper).translate.split(" ")[1] ?? "") || 0;
    // The oldest may have gone.
    let gone = 0;
    while (before.slice(gone).some((row, i) => row !== rows[i])) gone++;
    const from = left + (rows.length - before.length + gone) * TAPE.line * this.#unit;
    for (const running of paper.getAnimations()) running.cancel();
    paper.animate({ translate: [`0 ${from}px`, "0 0"] }, from / TAPE.line / this.#unit * FEED);
  }

  #draw(): void {
    if (this.#hidden) return;
    const rows = this.#rows, pen = this.#pen, under = this.#shade.clean(), k = this.#unit * this.#dpr, lies = atRest(rows.length), seen = Math.min(lies.long, this.#most + TAPE.line) + NEARER;
    if (!pen || !under || !this.#shadow) return;
    const width = Math.ceil(SHEET.width * k), height = Math.ceil((seen + END) * k);
    this.#canvas.width = width;
    this.#canvas.height = height;
    Object.assign(this.#canvas.style, { width: `${width / this.#dpr}px`, height: `${height / this.#dpr}px` });
    pen.setTransform(k, 0, 0, k, 0, seen * k);
    // Bent across it turns one side to the light, and the other away: a low sun makes much of that. On a photograph what is bright does not grow as fast.
    const { falls } = this.#shadow, across = pen.createLinearGradient(TAPE.x, 0, TAPE.x + TAPE.width, 0), aside = (falls(MIDDLE, 0, 1)[0] - MIDDLE) * MM;
    for (let i = 0; i <= 8; i++) {
      const much = lit((x) => cupped(x / MM), (TAPE.x + TAPE.width * i / 8) * MM, -aside);
      across.addColorStop(i / 8, rgb(PAPER.map((value, c) => value * this.#light[c]! / 255 * Math.min(much, (1 + much) / 2))));
    }
    paper(pen, rows, lies, this.#most, falls, () => {
      pen.fillStyle = across;
      pen.fillRect(0, -9999, SHEET.width, 19999);
    });
    shade(under, lies, this.#shadow);
  }
}

/** The part of the desk that is in sight as far as the paper reaches, and its shadow. */
export const above = ({ unit, top }: Frame): Rect => ({ x: -ASIDE, y: -top / unit - 5, width: SHEET.width + 2 * ASIDE, height: top / unit + 83 });
