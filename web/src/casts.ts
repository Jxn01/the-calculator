// The shadows on the photograph are drawn, so they need the photograph's light: where it comes from, and what is left of it where something stands before it.
import { DEPTH, DISPLAY, MM, SHEET } from "./picture/layout.ts";
import { DESK, light } from "./picture/light.ts";
import { VEIL, screen } from "./picture/tone.ts";

type Three = readonly [number, number, number];
/** The colours of the body and of the ground behind the digits, as light. */
const BODY: Three = [0.68, 0.68, 0.65], GROUND: Three = [0.385, 0.418, 0.285];
/** What comes through the paper, and how much of the window's light comes around it: most of the blue, which is the sky's and falls from everywhere. */
const SHEER: Three = [0.28, 0.2, 0.36], AROUND: Three = [0.18, 0.32, 0.98], ALL: Three = [1, 1, 1];
/** The same on the body, close under it: there the sky does not come around it. */
const THROUGH: Three = [0.25, 0.19, 0.1], BESIDE: Three = [0.28, 0.3, 0.3];
/** What a digit lets through, and how much slower light is between the glasses of the display, so that it comes down steeper there. */
const CLEAR = 0.1, DENSE = 1.5;

export interface Casts {
  /** Where on the desk the shadow of a point falls: told x and y on the sheet and its height above the desk, in millimetres. */
  falls: (x: number, y: number, high: number) => [number, number];
  /** How far to the side and down the shadow falls of what hangs so many millimetres above the ground of the display, in units. */
  under: (high: number) => [number, number];
  /** The colours of the desk and of the body in the shadow of the paper. */
  desk: readonly number[]; body: readonly number[];
  /** How dark the shadow of a digit is, from 0 to 1. */
  digit: number;
}

export function casts(hour: number): Casts {
  const { lamp, shine, room, desk, exposure } = light(hour);
  const from = [SHEET.width / 2 + lamp[0] / MM, SHEET.height / 2 - lamp[1] / MM] as const;
  /** What a surface sends to the screen when so much of the sun or the lamp and so much of the window reaches it. */
  const seen = (own: Three, sun: Three, window: Three): number[] =>
    screen([0, 1, 2].map((i) => own[i]! * (shine[i]! * sun[i]! + (desk[i]! / DESK[i]! - shine[i]! - room[i]!) * window[i]! + room[i]!) * exposure[i]! + VEIL[i]!) as [number, number, number]).map((value) => Math.round(value * 255));
  const [bare, behind] = [seen(GROUND, ALL, ALL), seen(GROUND, [CLEAR, CLEAR, CLEAR], ALL)];
  return {
    falls: (x, y, high) => {
      const far = high / (lamp[2] - high);
      return [x + (x - from[0]) * far, y + (y - from[1]) * far];
    },
    under: (high) => {
      const to = [SHOWN[0] - from[0], SHOWN[1] - from[1]] as const, slant = Math.hypot(...to, (lamp[2] - DEPTH.top) / MM) * DENSE;
      const [x, y] = [to[0] / slant, to[1] / slant], deep = high / MM / Math.sqrt(1 - x * x - y * y);
      return [x * deep, y * deep];
    },
    desk: seen(DESK, SHEER, AROUND), body: seen(BODY, THROUGH, BESIDE),
    digit: 1 - behind[1]! / bare[1]!,
  };
}

/** The middle of the display. */
const SHOWN = [DISPLAY.x + DISPLAY.width / 2, DISPLAY.y + DISPLAY.height / 2] as const;
/** The digits stand so high above their ground, and the edge of the window they are seen through, in millimetres. */
export const FLOAT = DEPTH.reflector - DEPTH.segments, EDGE = DEPTH.reflector - DEPTH.mask;
