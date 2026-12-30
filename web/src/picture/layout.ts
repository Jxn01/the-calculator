// Where everything on the calculator is. Drawn in units of a 330 × 588 sheet that starts at the top left corner of the body; the rays work in
// millimetres from the middle of the body, x to the right, y to the top, z up from the desk.
import type { Key } from "../keys.ts";

export type KeyName = Key | "=" | "C";
export interface Rect { x: number; y: number; width: number; height: number }
export interface Places { display: Rect; solar: Rect; /** The paper behind the body; with nothing printed, its stub. */ tape: Rect; keys: Record<KeyName, Rect>; /** How many lines of tape are in sight, the empty one that was moved on last among them. */ room: number }

export const SHEET = { width: 330, height: 588 };
/** Millimetres in one unit of the sheet. */
export const MM = 0.212;

/**
 * Nobody puts a thing down quite straight: it lies turned to the left by this angle, about its middle. Everything on it is measured along its own
 * edges, so the camera is turned instead, and with it every place that is told to the page.
 */
export const TURN = 0.0074;
/** From a place on the calculator to the same place in the picture, both from the middle of the body with y to the top, and back. */
export const laid = (x: number, y: number): [number, number] => [x * Math.cos(TURN) - y * Math.sin(TURN), x * Math.sin(TURN) + y * Math.cos(TURN)];
export const along = (x: number, y: number): [number, number] => [x * Math.cos(TURN) + y * Math.sin(TURN), y * Math.cos(TURN) - x * Math.sin(TURN)];

/** How high the case is, in millimetres. */
export const TOP = 9;
/** Heights above the desk, and how far things reach, in millimetres. A pressed key still stands a little above the body. Plain numbers only: with
 *  something to work out in it, all of it would go to those who need none of it. */
export const DEPTH = {
  /** How far the walls of a key lean above the body, a millimetre up: most at the front, as they are moulded. */ skirt: { side: 0.27, back: 0.15, front: 0.48 },
  foot: 0.5, top: TOP, /** 20 units. */ corner: 4.24,
  /** The case is a lid on a tub. Seen from above it grows: the walls of both lean, the lid's more. seam: how high the two meet, and how far that is outside the
   *  sheet; edge: how round the lid is at the top, and base the tub where it turns in under the case. */
  seam: 5.6, edge: 0.75, base: 1.6, shell: { lid: 0.4, tub: 0.21, seam: 0.92 },
  key: 3.3, travel: 2.9, well: 2.1, slot: 3.2, gap: 0.56, roll: 0.34, keyEdge: { back: 0.36, front: 0.52 }, keyCorner: 1.7, dish: 0.2, keyFoot: 0.16,
  glass: 0.22, mask: 1.1, segments: 2.1, reflector: 2.95,
};

/** The keypad is a grid of 5 × 4 cells, row by row from the top. Two keys are two cells tall and one is two cells wide: they are named in both cells. */
export const GRID = { x: 20.3, y: 222.3, stepX: 60, stepY: 89.25, width: 49.4, height: 77.65 };
export const CELLS: readonly KeyName[] = ["7", "8", "9", "÷", "C", "4", "5", "6", "×", "−", "1", "2", "3", "+", "=", "0", "0", ".", "+", "="];
export const KEYS: readonly KeyName[] = [...new Set(CELLS)];

export const DISPLAY: Rect = { x: 20, y: 86, width: 290, height: 114 };
export const LCD: Rect = { x: 31, y: 97, width: 268, height: 92 };
export const SOLAR: Rect = { x: 191.5, y: 38, width: 118.5, height: 30 };
/** The entry's dots and the answer's cells: both end at the same right edge. */
export const ENTRY = { right: 291, y: 105.5, dot: 1.875, letters: 22 };
export const ANSWER = { right: 291, y: 147, cells: 11, width: 22.9, height: 33 };
/** As wide as the glass; the slot is as wide as the display. */
export const TAPE = {
  x: LCD.x, width: LCD.width, dot: 1.597, letters: 25, line: 17.7,
  /** From the back of the body to the newest line: it is still inside, and the head one line further in, where no eye reaches. And from the oldest line to the
   *  cut. */ first: -18, last: 24.3,
  /** What always stands out of the slot, from its back edge: the end of the tape before. */ stub: 19,
};
/** The opening in the top that the tape comes out of. What is left of the body behind it is the lip the paper bends over. */
export const SLOT: Rect = { x: DISPLAY.x, y: 13.5, width: DISPLAY.width, height: 6.5 };

/** The first cell of a key and how many cells it covers. */
export function cellsOf(name: KeyName): { column: number; row: number; columns: number; rows: number } {
  const at = CELLS.indexOf(name), end = CELLS.lastIndexOf(name);
  const column = at % 5, row = (at - column) / 5;
  return { column, row, columns: (end % 5) - column + 1, rows: Math.floor(end / 5) - row + 1 };
}

export function keyRect(name: KeyName): Rect {
  const { column, row, columns, rows } = cellsOf(name);
  return {
    x: GRID.x + column * GRID.stepX, y: GRID.y + row * GRID.stepY,
    width: GRID.width + (columns - 1) * GRID.stepX, height: GRID.height + (rows - 1) * GRID.stepY,
  };
}

/** A rectangle of the sheet as centre and half size in millimetres. */
export function solid(r: Rect): { x: number; y: number; w: number; h: number } {
  return {
    x: (r.x + r.width / 2 - SHEET.width / 2) * MM, y: (SHEET.height / 2 - r.y - r.height / 2) * MM,
    w: r.width / 2 * MM, h: r.height / 2 * MM,
  };
}

export interface Frame { /** CSS pixels in one unit of the sheet. */ unit: number; /** The top left corner of the body, in CSS pixels. */ left: number; top: number }

/**
 * How large the calculator is and where it lies in a window of this size. Printing a tape does not change it, or a key would slip away under
 * a finger. The lowest part of the window, bottom, belongs to the device.
 */
export function frame(width: number, height: number, bottom = 0): Frame {
  // Upright it fills the width and lies low, where a thumb reaches. Otherwise it lies in the middle together with its shadow, so a little
  // higher than alone. A window like a phone on its side has no height to give away.
  const upright = width < height, part = upright ? 0.8 : height < 500 ? 0.9 : 0.75, low = upright ? 0.035 : (1 - part) / 2 + 0.01;
  const unit = Math.min(width / 354, part * height / SHEET.height);
  return { unit, left: (width - SHEET.width * unit) / 2, top: height - SHEET.height * unit - Math.max(low * height, bottom + 8) };
}

/** Air above the topmost line that still counts as in sight. */
const EDGE_OF_LINE = 4;

/** The length of a tape with this many lines, in units, from the back of the body. Without any it is the stub. */
export const tapeLength = (lines: number): number => (lines ? TAPE.first + lines * TAPE.line + TAPE.last : TAPE.stub - SLOT.y);

export function places(width: number, height: number, lines: number, bottom = 0): Places {
  const f = frame(width, height, bottom), long = tapeLength(lines);
  const put = (r: Rect): Rect => {
    const [x, y] = laid(r.x + (r.width - SHEET.width) / 2, (SHEET.height - r.height) / 2 - r.y);
    return { x: f.left + (x + (SHEET.width - r.width) / 2) * f.unit, y: f.top + ((SHEET.height - r.height) / 2 - y) * f.unit, width: r.width * f.unit, height: r.height * f.unit };
  };
  return {
    display: put(DISPLAY), solar: put(SOLAR), tape: put({ x: TAPE.x, y: -long, width: TAPE.width, height: long }),
    keys: Object.fromEntries(KEYS.map((name) => [name, put(keyRect(name))])) as Record<KeyName, Rect>,
    room: Math.max(0, Math.floor((f.top / f.unit - TAPE.first - EDGE_OF_LINE) / TAPE.line)),
  };
}
