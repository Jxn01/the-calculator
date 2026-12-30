// What is printed on the plain calculator, made when the page is built: every key lies where the picture shows it, and its legend and the name on the body
// are drawn with the picture's own strokes. So nothing jumps when the picture comes, and no font has a say in it. Nothing of this file is sent to a browser.
import { camera } from "./picture/history.ts";
import { CELLS, DEPTH, KEYS, MM, SHEET, SOLAR, keyRect, type KeyName } from "./picture/layout.ts";
import { NAME, PEN, REACH, SHAPES, type Stroke, printed } from "./picture/legends.ts";
import { KEY_TOP } from "./picture/measures.ts";
import { capsOf } from "./picture/shapes.ts";

type Point = readonly [number, number];

/** A window like most. In others the eye stands a little higher or lower, which moves the top of a key by a third of a unit at most. */
const WINDOW = { width: 1280, height: 720, bottom: 0 };
const { eye } = camera(WINDOW, WINDOW.width, WINDOW.height, [0, 0]), caps = capsOf(new Array<number>(CELLS.length * 3).fill(0));

/** A key at rest: where the middle of its top is seen, in units of the sheet from the middle of its place to the right and down; how far it is turned, in radians with the clock; and how much larger it looks. */
export function seat(name: KeyName): { x: number; y: number; turn: number; near: number } {
  const at = CELLS.indexOf(name) * 12, r = keyRect(name), [x, y, z, turn] = caps.subarray(at, at + 4) as unknown as [number, number, number, number];
  const near = (eye[2] - DEPTH.top) / (eye[2] - z), seen = [x, y + KEY_TOP.back].map((v, i) => eye[i]! + (v - eye[i]!) * near) as [number, number];
  return { x: seen[0] / MM + SHEET.width / 2 - r.x - r.width / 2, y: SHEET.height / 2 - seen[1] / MM - r.y - r.height / 2, turn, near };
}

/** Decimals in a drawing: a twentieth of a unit is an eighth of a pixel in the largest window. */
const FINE = 1;
/** A number as short as it can be written. */
const short = (v: number, decimals = 2): string => String(Math.round(v * 10 ** decimals) / 10 ** decimals).replace(/^(-?)0\./, "$1.");
/** Numbers one after the other, with a space only where the next would run into the last. */
const row = (numbers: readonly number[]): string => numbers.map((v) => short(v, FINE)).reduce((all, v) => all + (/^-/.test(v) || !all ? "" : " ") + v, "");
const apart = (p: Point, q: Point): number => Math.hypot(p[0] - q[0], p[1] - q[1]);

/** The paths of a drawing, one for each pen. */
class Drawing {
  readonly #paths = new Map<string, string>();

  /**
   * Adds strokes of a sign. grown: by how much of its height it is heavier to every side; size: its height in units; put: where a point of it belongs, both
   * in units; more: what else is to be said about the path.
   */
  add(strokes: readonly Stroke[], grown: number, size: number, put: (p: Point) => Point, more = ""): void {
    for (const { points, curve, pen = PEN, filled } of strokes) {
      const ends = [...points], last = ends.length - 1, ring = apart(ends[0]!, ends[last]!) < 1e-9;
      // The ends grow like the sides.
      if (!filled && !ring) for (const [i, next] of [[0, 1], [last, last - 1]] as const) {
        const [p, q] = [points[i]!, points[next]!], l = apart(p, q);
        ends[i] = [p[0] + (p[0] - q[0]) / l * grown, p[1] + (p[1] - q[1]) / l * grown];
      }
      // Every point is told from the one its line or curve began with, as short numbers; what was rounded away is made up for by the next.
      const on = ends.map(put).map((p) => p.map((v) => Number(v.toFixed(FINE))) as unknown as Point), step = curve ? 3 : 1;
      const ways = on.slice(1).flatMap((p, i) => { const from = on[Math.floor(i / step) * step]!; return [p[0] - from[0], p[1] - from[1]]; });
      const look = `${filled ? ' fill="currentColor"' : ""} stroke-width="${short(2 * ((filled ? 0 : pen) + grown) * size)}"${more}`;
      this.#paths.set(look, `${this.#paths.get(look) ?? ""}M${row(on[0]!)}${curve ? "c" : "l"}${row(ways)}${filled || ring ? "z" : ""}`);
    }
  }

  svg(box: string): string {
    return `<svg aria-hidden="true" viewBox="${box}">${[...this.#paths].map(([look, d]) => `<path${look} d="${d}"/>`).join("")}</svg>`;
  }
}
/** The picture tells the edge of a sign by the distance from it: what is heavier there grows by so much of its height to every side. */
const grown = (heavier: number): number => heavier * 2 * REACH;

/** The legend of a key as a drawing in units of the sheet: its middle is the middle of the key's top, and it lies along the key's edges. */
export function legend(name: KeyName): string {
  const { x, y, turn, heavier, height, wide, down } = printed(CELLS.indexOf(name)), { near } = seat(name), size = height / MM * near, { width, strokes } = SHAPES[name]!;
  const put = ([px, py]: Point): Point => {
    const right = (px - width / 2) * size * wide + x / MM * near, up = (py - 0.5 - down) * size + y / MM * near;
    return [right * Math.cos(turn) + up * Math.sin(turn), right * Math.sin(turn) - up * Math.cos(turn)];
  };
  const drawing = new Drawing();
  drawing.add(strokes, grown(heavier), size, put);
  // The mark of one language is that of the other with a tail.
  if (name === ".") drawing.add(SHAPES[","]!.strokes.slice(1), grown(heavier), size, put, ' class="tail"');
  return drawing.svg("-20 -20 40 40");
}

/** A straight stroke whose pen is cut off level at the line of the letters and at their top, as the slanted ones of X and N are. */
function level({ points }: Stroke): Stroke {
  const [[ax, ay], [bx, by]] = points as readonly [Point, Point];
  const at = (y: number): number => ax + (bx - ax) * (y - ay) / (by - ay), half = PEN * Math.hypot(bx - ax, by - ay) / Math.abs(by - ay);
  return { points: [[at(0) - half, 0], [at(0) + half, 0], [at(1) + half, 1], [at(1) - half, 1]], filled: true };
}

/** The name on the body. It starts where the display does, beside the middle of the solar cells. */
export function name(): string {
  const drawing = new Drawing(), size = NAME.height / MM, middle = SOLAR.height / 2;
  for (const { sign, x, narrow } of NAME.letters) {
    const { strokes, width } = SHAPES[sign]!;
    drawing.add("XN".includes(sign) ? strokes.map(level) : strokes, grown(NAME.heavier), size, ([px, py]) => [((px - width / 2) / narrow + x) * size, middle - (py - 0.5) * size]);
  }
  return drawing.svg(`0 0 60 ${SOLAR.height}`);
}

/** The page with everything drawn that it has as letters. */
export const drawn = (page: string): string => page
  .replace(/(<button type="button" class="key[^>]*><span>)(.)(?=<\/span>)/g, (_, before: string, key: string) => before + legend(key as KeyName))
  .replace(/(<div class="name"[^>]*>)[^<]+/, (_, before: string) => before + name());

/** Where the top of every key is seen: --a and --b, and --t turned. */
export const seats = (): string => KEYS.map((key, i) => {
  const { x, y, turn } = seat(key);
  return `.key:nth-child(${i + 1}){--a:${short(x)};--b:${short(y)};--t:${short(turn * 180 / Math.PI)}deg}\n`;
}).join("");

/** A style sheet without what is only for its readers: the remarks, and the lines it is set in. */
export const lean = (css: string): string => css.replace(/\/\*[^]*?\*\//g, "\n").replace(/\s*\n\s*/g, "\n").replace(/(?<=^|[{};,])\n|\n(?=$|[{}])/g, "").replaceAll("\n", " ");
