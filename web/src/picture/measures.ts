// Measures that the shader shares with what moves, prints and lies on a photograph. There is no shader text here: who needs only these does not load it.
import { ANSWER, DEPTH, MM, SLOT, TAPE } from "./layout.ts";

/** Numbers for the shader, always with a decimal point. */
export const f = (n: number): string => (Number.isInteger(n) ? `${n}.` : String(Number(n.toPrecision(7))));

/** Dots in a row of the sheet that holds every printed line. */
export const SHEET_WIDTH = 160;
/** Lines of the sheet before the tape begins: the entry, an answer in words, and the segments: one column a cell, one row a segment, and the arrow after the last cell. */
export const SHEET_LINES = 3;
/** The column beside the segments where the arrows that fill a cell begin: one column a cell, to the right in the first row and to the left in the second. */
export const ARROWS = ANSWER.cells + 1;
/** The row of the sheet that holds the line under the entry, in the entry's own columns: the segments do not reach that far. */
export const LINE = 20;

/** Pieces of the tape's curve: their length in millimetres and their number. */
export const TAPE_PIECE = 9, TAPE_PIECES = 22;
/** The paper bends a little across as well: how much, by the square of the distance from its middle. */
export const CUP = 0.0027;
/** One corner of the cut end has been bent up: how far from its tip, how steep it stands, and how soft the bend is. */
export const BENT = { from: 5.2, slope: 0.62, soft: 1.3 };
/** How much higher than its middle a side of the paper can be. */
export const TAPE_SIDE = CUP * (TAPE.width / 2 * MM) ** 2 + 0.6 + BENT.slope * BENT.from;
/** Before the back edge of the body, in millimetres: where the paper comes to lie on the lip, and where it leaves the floor of the slot. */
export const LIP = SLOT.y * MM - 0.13, INSIDE = SLOT.y * MM + 0.67;

/** A key leans by three degrees and a half at most, and its side goes no more than this deeper than its middle, in millimetres. */
export const LEANS = { slope: Math.tan(3.5 * Math.PI / 180), side: 0.67 };

/** Above the body the walls of a key lean, so its top is smaller than its foot: by so much on each side, and its middle lies so far behind the foot's. */
export const KEY_TOP: { less: readonly [number, number]; back: number } = (() => {
  const { side, back, front } = DEPTH.skirt, { key, keyFoot } = DEPTH;
  return { less: [side * key - keyFoot, (back + front) / 2 * key - keyFoot], back: (front - back) / 2 * key };
})();
