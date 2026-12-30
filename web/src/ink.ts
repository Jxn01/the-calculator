// Draws what the display says on a canvas, in the shapes and at the places of the picture.
import { ANSWER, DISPLAY, ENTRY, type Frame, LCD, type Rect, SHEET, TURN } from "./picture/layout.ts";
import { LEFT, POINT, RIGHT, ROWS, STEP, print, segments } from "./picture/letters.ts";

/** Dots in a row of the sheet that letters are set into. */
export const WIDTH = 160;
/** How dark a dimmed answer is. A segment that is off is as clear as the glass. */
const DIM = 0.32;
const INK = "#1c2427";
/** The liquid crystal lies deep in the body, so that from above the middle it is seen so far down and to the left of its place, in units. */
const DEEP = [-0.45, 2.5] as const;
/** The segments a to g and the point, in a cell of 16 × 26 that leans to the right. */
const SEGMENTS: readonly (readonly [number, number][])[] = (() => {
  const over = (points: [number, number][]): [number, number][] => points.map(([x, y]) => [x, 26 - y]);
  const left = (points: [number, number][]): [number, number][] => points.map(([x, y]) => [16 - x, y]);
  const top: [number, number][] = [[2.75, 0], [13.25, 0], [10.35, 2.9], [5.65, 2.9]];
  const side: [number, number][] = [[13.6, 0.7], [13.6, 11.1], [12.15, 12.55], [10.7, 11.1], [10.7, 3.6]];
  const middle: [number, number][] = [[4, 13], [5.45, 11.55], [10.55, 11.55], [12, 13], [10.55, 14.45], [5.45, 14.45]];
  return [top, side, over(side), over(top), left(over(side)), left(side), middle];
})();

/** A canvas over a part of the sheet, drawn in the units of the sheet. Its pixels are those of the screen, so what is drawn on it is as sharp as it can be. */
export class Pane {
  readonly #canvas: HTMLCanvasElement;
  readonly #pen: CanvasRenderingContext2D | null;
  /** Where in the window its upper left corner is, in pixels of the screen. */
  at: readonly [number, number] = [0, 0];
  constructor(canvas: HTMLCanvasElement) {
    this.#canvas = canvas;
    this.#pen = canvas.getContext("2d");
  }

  /** Lies over this part. A pane that is turned with the sheet by the page itself needs no turn of its own. */
  fit(part: Rect, { unit, left, top }: Frame, dpr: number): void {
    const cos = Math.cos(TURN), sin = Math.sin(TURN), k = unit * dpr;
    const x = (dx: number, dy: number) => (left + SHEET.width / 2 * unit) * dpr + (dx * cos + dy * sin) * k;
    const y = (dx: number, dy: number) => (top + SHEET.height / 2 * unit) * dpr + (dy * cos - dx * sin) * k;
    const x0 = part.x - SHEET.width / 2, x1 = x0 + part.width, y0 = part.y - SHEET.height / 2, y1 = y0 + part.height;
    const from = [Math.floor(x(x0, y0)), Math.floor(y(x1, y0))] as const, to = [Math.ceil(x(x1, y1)), Math.ceil(y(x0, y1))] as const;
    this.#place(from, [to[0] - from[0], to[1] - from[1]], dpr);
    this.#pen?.setTransform(k * cos, -k * sin, k * sin, k * cos, x(-SHEET.width / 2, -SHEET.height / 2) - from[0], y(-SHEET.width / 2, -SHEET.height / 2) - from[1]);
  }

  #place([x, y]: readonly [number, number], [width, height]: readonly [number, number], dpr: number): void {
    this.at = [x, y];
    this.#canvas.width = width;
    this.#canvas.height = height;
    Object.assign(this.#canvas.style, { left: `${x / dpr}px`, top: `${y / dpr}px`, width: `${width / dpr}px`, height: `${height / dpr}px` });
  }

  /** The pen, over an empty pane. */
  clean(): CanvasRenderingContext2D | null {
    const pen = this.#pen;
    pen?.save();
    pen?.resetTransform();
    pen?.clearRect(0, 0, this.#canvas.width, this.#canvas.height);
    pen?.restore();
    return pen;
  }
}

/** Adds the dots of a text that ends at the right edge: each a square with a hair of space around it. */
function dots(path: Path2D, text: string, right: number, top: number, size: number): void {
  const sheet = new Uint8Array(WIDTH * ROWS);
  print(text, sheet, WIDTH, 0);
  sheet.forEach((on, i) => {
    if (on) path.rect(right - (WIDTH - i % WIDTH - 0.03) * size, top + (Math.floor(i / WIDTH) + 0.03) * size, 0.94 * size, 0.94 * size);
  });
}

/** An arrow in a cell, as tall as the lower half of the digits: to the right, and to the left. */
const ONWARD: readonly (readonly [number, number])[] = [[4, 13.4], [13.6, 19.7], [4, 26]], BACK = ONWARD.map(([x, y]) => [16 - x, y] as const);

/** Adds what is lit in a cell. */
function cell(path: Path2D, bits: number, at: number): void {
  const left = ANSWER.right - (ANSWER.cells - at) * ANSWER.width, k = ANSWER.width / 19.4, down = ANSWER.height / 28;
  const x = (px: number, py: number) => left + (px + 3.3 - 0.105 * py) * k, y = (py: number) => ANSWER.y + (py + 1) * down;
  [...SEGMENTS.filter((_, i) => bits >> i & 1), ...(bits & RIGHT ? [ONWARD] : []), ...(bits & LEFT ? [BACK] : [])].forEach((points) => {
    points.forEach(([px, py], n) => (n ? path.lineTo(x(px, py), y(py)) : path.moveTo(x(px, py), y(py))));
    path.closePath();
  });
  if (bits & POINT) { path.moveTo(x(17.55, 24.6), y(24.6)); path.arc(x(16.1, 24.6), y(24.6), 1.45 * k, 0, 2 * Math.PI); }
}

/** How large the dots of an answer in words are: as large as the line allows, up to a limit. */
export const wordSize = (letters: number): number => Math.min(3.25, 252 / (letters * STEP));

/** What the display shows. */
export interface Lit {
  entry: string;
  mark?: readonly [from: number, to: number] | null;
  answer: string;
  dim: boolean;
}

/** The liquid crystal of the display. */
export class Crystal {
  /** The shadow of the digits on the ground behind them: how far to the side and down, in units, and how dark. */
  shadow: readonly [number, number, number] = [1.1, 1.3, 0.12];
  /** Beyond the shadow of the window's edge, so far to the side and down, there is no light that could throw another. */
  edge: readonly [number, number] = [0, 0];
  readonly #pane: Pane;
  constructor(canvas: HTMLCanvasElement) { this.#pane = new Pane(canvas); }

  fit(frame: Frame, dpr: number): void {
    this.#pane.fit(DISPLAY, frame, dpr);
  }

  draw({ entry, mark, answer, dim }: Lit): void {
    const pen = this.#pane.clean();
    if (!pen) return;
    const upper = new Path2D(), lower = new Path2D(), digits = segments(answer, ANSWER.cells);
    dots(upper, entry, ENTRY.right, ENTRY.y, ENTRY.dot);
    if (mark) {
      const first = ENTRY.right - ([...entry].length - mark[0]) * STEP * ENTRY.dot + ENTRY.dot, count = (mark[1] - mark[0] + 1) * STEP - 1;
      for (let i = 0; i < count; i++) upper.rect(first + (i + 0.03) * ENTRY.dot, ENTRY.y + (ROWS + 0.53) * ENTRY.dot, 0.94 * ENTRY.dot, 0.94 * ENTRY.dot);
    }
    if (digits) {
      digits.cells.forEach((bits, i) => cell(lower, bits, i));
    } else {
      const size = wordSize([...answer].length);
      dots(lower, answer, ANSWER.right, ANSWER.y + ANSWER.height - 1 - ROWS * size, size);
    }
    // There is more to the right.
    if (digits?.more || answer.endsWith("…")) {
      const x = ANSWER.right + 6.2, y = ANSWER.y + ANSWER.height / 2 + 0.5;
      lower.moveTo(x, y); lower.lineTo(x - 3.2, y - 3.2); lower.lineTo(x - 3.2, y + 3.2); lower.closePath();
    }
    pen.save();
    pen.translate(...DEEP);
    pen.fillStyle = INK;
    const fill = (path: Path2D, dark: number) => { pen.globalAlpha = dark; pen.fill(path); };
    const [aside, down, dark] = this.shadow, depth = dim ? DIM : 1;
    pen.save();
    pen.beginPath(); pen.rect(LCD.x + this.edge[0], LCD.y + this.edge[1], LCD.width, LCD.height); pen.clip();
    pen.translate(aside, down);
    fill(upper, dark); fill(lower, dark * depth);
    pen.restore();
    fill(upper, 1); fill(lower, depth);
    pen.restore();
  }
}
