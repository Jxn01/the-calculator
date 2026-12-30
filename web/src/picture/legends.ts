// The signs on the keys and the name on the body. Each is a pen of one width drawn along a few curves; at the start they become a texture of
// distances, which stays sharp at any size.
import { CELLS, MM } from "./layout.ts";

type Point = readonly [number, number];
/** A line runs through its points; a curve takes them as start, two handles, end, and goes on with three more. */
export interface Stroke { points: readonly Point[]; curve?: boolean; pen?: number; /** The points are the outline itself. */ filled?: boolean }

/** Half the width of the pen. The height of a figure is 1. */
export const PEN = 0.066;
const line = (...points: Point[]): Stroke => ({ points });
const area = (...points: Point[]): Stroke => ({ points, filled: true });
const curve = (...points: Point[]): Stroke => ({ points, curve: true });
const dot = (x: number, y: number): Stroke => ({ points: [[x, y - 0.075], [x, y + 0.075]], pen: 0.075 });

/** A closed bowl: a little squarer than an ellipse, as figures of this kind are. */
function bowl(x: number, y: number, w: number, h: number): Stroke {
  const a = w * 0.6, b = h * 0.58;
  return curve([x + w, y], [x + w, y + b], [x + a, y + h], [x, y + h], [x - a, y + h], [x - w, y + b], [x - w, y], [x - w, y - b], [x - a, y - h], [x, y - h], [x + a, y - h], [x + w, y - b], [x + w, y]);
}

const SIX: Stroke[] = [
  bowl(0.335, 0.325, 0.255, 0.262),
  curve([0.575, 0.735], [0.555, 0.875], [0.465, 0.937], [0.35, 0.937], [0.17, 0.937], [0.075, 0.77], [0.075, 0.45], [0.075, 0.4], [0.078, 0.36], [0.084, 0.31]),
];

/** Every sign: how wide it is, and its strokes, from the left of its line to the right and from the line up. */
export const SHAPES: Record<string, { width: number; strokes: readonly Stroke[] }> = {
  "0": { width: 0.66, strokes: [bowl(0.33, 0.5, 0.257, 0.44)] },
  "1": { width: 0.6, strokes: [line([0.385, 0], [0.385, 1]), curve([0.12, 0.765], [0.28, 0.765], [0.352, 0.83], [0.366, 1])] },
  "2": { width: 0.66, strokes: [
    curve([0.09, 0.665], [0.09, 0.84], [0.185, 0.937], [0.335, 0.937], [0.485, 0.937], [0.585, 0.845], [0.585, 0.705], [0.585, 0.55], [0.47, 0.475], [0.335, 0.39], [0.19, 0.298], [0.103, 0.215], [0.09, 0.02]),
    line([0.026, 0.063], [0.63, 0.063])] },
  "3": { width: 0.66, strokes: [
    curve([0.09, 0.7], [0.095, 0.85], [0.18, 0.937], [0.32, 0.937], [0.465, 0.937], [0.557, 0.86], [0.557, 0.74], [0.557, 0.6], [0.455, 0.535], [0.33, 0.532], [0.3, 0.531], [0.28, 0.531], [0.245, 0.531]),
    curve([0.245, 0.531], [0.28, 0.531], [0.3, 0.531], [0.33, 0.53], [0.48, 0.526], [0.588, 0.44], [0.588, 0.3], [0.588, 0.15], [0.48, 0.063], [0.325, 0.063], [0.17, 0.063], [0.072, 0.155], [0.066, 0.31])] },
  "4": { width: 0.66, strokes: [line([0.475, 0], [0.475, 1]), line([0.012, 0.275], [0.645, 0.275]), area([0.475, 1], [0.4, 1], [0.012, 0.335], [0.012, 0.209], [0.17, 0.209], [0.17, 0.341], [0.142, 0.341], [0.409, 0.795])] },
  "5": { width: 0.66, strokes: [
    area([0.112, 1], [0.575, 1], [0.575, 0.874], [0.216, 0.874], [0.184, 0.62], [0.165, 0.47], [0.046, 0.47]),
    curve([0.115, 0.485], [0.17, 0.575], [0.245, 0.61], [0.335, 0.61], [0.485, 0.61], [0.588, 0.5], [0.588, 0.34], [0.588, 0.17], [0.48, 0.063], [0.32, 0.063], [0.18, 0.063], [0.085, 0.14], [0.07, 0.275])] },
  "6": { width: 0.66, strokes: SIX },
  "7": { width: 0.63, strokes: [line([0.03, 0.937], [0.634, 0.937]), curve([0.58, 0.915], [0.4, 0.74], [0.27, 0.42], [0.225, 0])] },
  "8": { width: 0.66, strokes: [bowl(0.33, 0.737, 0.215, 0.2), bowl(0.33, 0.297, 0.257, 0.236)] },
  "9": { width: 0.66, strokes: SIX.map((s) => ({ ...s, points: s.points.map(([x, y]): Point => [0.66 - x, 1 - y]) })) },
  "÷": { width: 0.72, strokes: [line([0.04, 0.46], [0.68, 0.46]), dot(0.36, 0.735), dot(0.36, 0.185)] },
  "×": { width: 0.72, strokes: [line([0.135, 0.235], [0.585, 0.685]), line([0.135, 0.685], [0.585, 0.235])] },
  "−": { width: 0.72, strokes: [line([0.04, 0.46], [0.68, 0.46])] },
  "+": { width: 0.72, strokes: [line([0.04, 0.46], [0.68, 0.46]), line([0.36, 0.14], [0.36, 0.78])] },
  "=": { width: 0.72, strokes: [line([0.04, 0.59], [0.68, 0.59]), line([0.04, 0.33], [0.68, 0.33])] },
  ".": { width: 0.3, strokes: [dot(0.15, 0.075)] },
  ",": { width: 0.3, strokes: [dot(0.15, 0.075), { points: [[0.19, 0.06], [0.18, -0.04], [0.105, -0.11]], pen: 0.035 }] },
  C: { width: 0.8, strokes: [curve([0.722, 0.665], [0.69, 0.84], [0.57, 0.94], [0.412, 0.94], [0.2, 0.94], [0.07, 0.77], [0.07, 0.5], [0.07, 0.23], [0.2, 0.06], [0.412, 0.06], [0.58, 0.06], [0.71, 0.175], [0.733, 0.36])] },
  J: { width: 0.56, strokes: [curve([0.475, 1], [0.475, 0.75], [0.475, 0.5], [0.475, 0.31], [0.475, 0.14], [0.395, 0.06], [0.268, 0.06], [0.14, 0.06], [0.066, 0.14], [0.066, 0.32])] },
  X: { width: 0.72, strokes: [line([0.055, -0.03], [0.665, 1.03]), line([0.055, 1.03], [0.665, -0.03])] },
  N: { width: 0.78, strokes: [line([0.09, 0], [0.09, 1]), line([0.69, 0], [0.69, 1]), line([0.09, 1], [0.69, 0])] },
};

/** The order of the signs in the texture, one square after the other. */
export const SIGNS = Object.keys(SHAPES);
export const widthOf = (sign: string): number => SHAPES[sign]!.width;

/** The name on the body: how tall it is in millimetres and how much heavier than drawn; where the middle of each letter stands, in heights from the start, and how much narrower than drawn it is; and where the name ends. */
export const NAME = (() => {
  let end = 0;
  const letters = ["J", "X", "N", "−", "0", "1", "1"].map((sign) => {
    const dash = sign === "−", start = end, width = widthOf(sign);
    end += dash ? 0.56 : width + 0.13;
    return { sign, x: start + (dash ? 0.215 : width / 2), narrow: dash ? 1.75 : 1 };
  });
  return { height: 8.7 * MM, heavier: 0.1, letters, end };
})();

/** Texels in a square, the height of figures a square covers, and the distance at which the texture is full. */
export const CELL = 72, COVER = 1.36, REACH = 0.1;

/** Always the same number from -0.5 to 0.5 for the same question about a key. */
export const some = (id: number, what: number): number => { const v = Math.sin((id + 3) * [12.9898, 78.233, 37.719, 53.117, 26.651, 41.323, 63.727, 17.931, 91.337, 33.719, 57.113, 71.971][what]!) * 43758.5453; return v - Math.floor(v) - 0.5; };

/**
 * The signs on the keys: how tall one is in millimetres, how much taller the zero grows with its key and how much wider still; and, in parts of its height, how
 * far below the middle of its key it stands. The signs for sums are drawn on the line of the figures and come up to the middle, and a mark stays down.
 */
export const PRINT = { height: 21.5 * MM, zero: 1.3, wide: 1.12, sum: -0.04, mark: 0.36 };

/**
 * The legends are printed by a pad that never comes down quite in the middle of a key. For each cell of the keypad: how far, in millimetres to the right and up,
 * the middle of its key's top lies from the middle of the sign; how far the sign is turned, in radians with the clock; and how much heavier it is than drawn, as a
 * part of the range from 0 to 1 in which its texture tells the edge.
 */
export const padded = (cell: number): [x: number, y: number, turn: number, heavier: number] => [0.56 * some(cell, 7), 0.56 * some(cell, 8), 0.036 * some(cell, 9), 0.075 + 0.05 * some(cell, 10)];

/** The same for whoever draws a legend without the shader: x and y say where the middle of the sign lies on its key, and height, wide and down are those of PRINT. */
export function printed(cell: number): { x: number; y: number; turn: number; heavier: number; height: number; wide: number; down: number } {
  const [x, y, turn, heavier] = padded(cell), name = CELLS[cell]!, zero = name === "0";
  return { x: -x, y: -y, turn, heavier, height: PRINT.height * (zero ? PRINT.zero : 1), wide: zero ? PRINT.wide : 1, down: "÷×−+=".includes(name) ? PRINT.sum : name === "." ? PRINT.mark : 0 };
}

/** The outline of a stroke: along its left side and back along its right one, or two rings when it is closed. */
function outline({ points, curve: curved, pen = PEN, filled }: Stroke): Point[][] {
  if (filled) return [[...points]];
  const path: Point[] = [];
  if (curved) {
    for (let i = 0; i + 3 < points.length; i += 3) {
      const [a, b, c, d] = points.slice(i, i + 4) as [Point, Point, Point, Point];
      for (let k = i ? 1 : 0; k <= 14; k++) {
        const t = k / 14, s = 1 - t, f = [s * s * s, 3 * s * s * t, 3 * s * t * t, t * t * t] as const;
        path.push([f[0] * a[0] + f[1] * b[0] + f[2] * c[0] + f[3] * d[0], f[0] * a[1] + f[1] * b[1] + f[2] * c[1] + f[3] * d[1]]);
      }
    }
  } else path.push(...points);
  const closed = path.length > 2 && Math.hypot(path[0]![0] - path.at(-1)![0], path[0]![1] - path.at(-1)![1]) < 1e-9;
  const left: Point[] = [], right: Point[] = [];
  path.forEach(([x, y], i) => {
    const before = path[i - 1] ?? (closed ? path.at(-2)! : path[i]!), after = path[i + 1] ?? (closed ? path[1]! : path[i]!);
    const dx = after[0] - before[0], dy = after[1] - before[1], l = Math.hypot(dx, dy) || 1;
    left.push([x - dy / l * pen, y + dx / l * pen]);
    right.push([x + dy / l * pen, y - dx / l * pen]);
  });
  right.reverse();
  return closed ? [left.slice(1), right.slice(1)] : [[...left, ...right]];
}

/** All signs in one row, one byte a texel: 255 well inside, 0 well outside, the edge in the middle. */
export function legends(): { width: number; height: number; data: Uint8Array } {
  const width = CELL * SIGNS.length, data = new Uint8Array(width * CELL), size = COVER / CELL;
  const near = new Float32Array(CELL * CELL), within = new Int8Array(CELL * CELL);
  SIGNS.forEach((sign, k) => {
    const { width: w, strokes } = SHAPES[sign]!, left = w / 2 - COVER / 2, low = 0.5 - COVER / 2;
    // The first texel whose middle is at or after a place, and the place of a texel's middle.
    const from = (v: number, start: number): number => Math.min(CELL, Math.max(0, Math.ceil((v - start) / size - 0.5))), at = (i: number, start: number): number => start + (i + 0.5) * size;
    for (const stroke of strokes) {
      // How far each texel is from the edge, but only as far as the texture tells; and how often the edge runs around it.
      near.fill(Infinity); within.fill(0);
      for (const ring of outline(stroke)) ring.forEach(([bx, by], i) => {
        const [ax, ay] = ring.at(i - 1)!, ex = bx - ax, ey = by - ay, l = ex * ex + ey * ey;
        const x0 = from(Math.min(ax, bx) - REACH, left), x1 = from(Math.max(ax, bx) + REACH, left);
        for (let j = from(Math.min(ay, by) - REACH, low), end = from(Math.max(ay, by) + REACH, low); j < end; j++) {
          const y = at(j, low), dy = ay - y;
          for (let n = x0; n < x1; n++) {
            const dx = ax - at(n, left), t = l ? Math.min(1, Math.max(0, -(dx * ex + dy * ey) / l)) : 0, d = (dx + ex * t) ** 2 + (dy + ey * t) ** 2, here = j * CELL + n;
            if (d < near[here]!) near[here] = d;
          }
        }
        if (ey) for (let j = from(Math.min(ay, by), low), end = from(Math.max(ay, by), low); j < end; j++) {
          const until = from(ax + ex * (at(j, low) - ay) / ey, left);
          for (let n = 0; n < until; n++) within[j * CELL + n]! += ey > 0 ? 1 : -1;
        }
      });
      for (let j = 0; j < CELL; j++) for (let i = 0; i < CELL; i++) {
        const y = at(j, low), here = j * CELL + i, out = j * width + k * CELL + i;
        let d = Math.sqrt(near[here]!) * (within[here] ? -1 : 1);
        // The slanted pens of these two are cut off level.
        if ((y > 1 || y < 0) && (sign === "X" || sign === "N")) d = Math.max(d, y - 1, -y);
        data[out] = Math.max(data[out]!, Math.round(255 * Math.min(1, Math.max(0, 0.5 - d / REACH / 2))));
      }
    }
  });
  return { width, height: CELL, data };
}
