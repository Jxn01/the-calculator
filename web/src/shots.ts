// The photographs of the calculator for a browser that cannot draw it: what is on them, and at which hours they were taken.
import { type Frame, GRID, SHEET, laid, keyRect, type KeyName, type Rect, TAPE } from "./picture/layout.ts";
import { hourly } from "./hour.ts";

/** What a photograph shows, in units of the sheet from its upper left corner, and how many pixels it has for one of them. */
export interface Shot extends Rect { density: number }

const WIDE = { x: -885, y: -110, width: 2100, height: 830 };
/** From small to large: a phone's, one for most screens, one for a window that stands, and one that is sharp on the finest and largest screens. */
export const SHOTS = {
  phone: { x: -60, y: -300, width: 450, height: 950, density: 3.4 },
  wide: { ...WIDE, density: 1.75 },
  tall: { x: -215, y: -300, width: 760, height: 950, density: 3.25 },
  large: { ...WIDE, density: 2.6 },
} as const satisfies Record<string, Shot>;
export type Name = keyof typeof SHOTS;

/** Whether a photograph fills a window whose calculator lies here, and has pixels enough for it, or would have with so many times as many. */
export function fills(name: Name, { unit, left, top }: Frame, [width, height, dpr]: readonly [number, number, number, ...unknown[]], times: number): boolean {
  const { x, y, width: w, height: h, density } = SHOTS[name];
  return left + x * unit <= 0 && left + (x + w) * unit >= width && top + y * unit <= 0 && top + (y + h) * unit >= height && unit * dpr <= density * times;
}

/** The smallest that will do. Nobody sees that a photograph is a little enlarged. */
export const choose = (place: Frame, size: Parameters<typeof fills>[2]): Name =>
  (Object.keys(SHOTS) as Name[]).find((name) => fills(name, place, size, 1.15)) ?? (size[0] < size[1] ? "tall" : "large");

/** The keypad with a little around it: here every key is photographed while it is held. */
export const PAD: Rect = { x: GRID.x - 10, y: GRID.y - 11, width: 5 * GRID.stepX + 10, height: 4 * GRID.stepY + 12 };

/** What belongs to a key on a photograph: itself, and its half of the gaps around it. */
export function cellOf(name: KeyName): Rect {
  const key = keyRect(name), width = key.width + GRID.stepX - GRID.width, height = key.height + GRID.stepY - GRID.height;
  const [x, y] = laid(key.x + (key.width - SHEET.width) / 2, (SHEET.height - key.height) / 2 - key.y);
  return { x: SHEET.width / 2 + x - width / 2, y: SHEET.height / 2 - y - height / 2, width, height };
}

/** In half of the world the point is a comma. Beside the held keys there is one more column: that key with a comma, up and held. */
export const COMMA = { x: PAD.x + PAD.width, up: PAD.y, held: PAD.y + GRID.stepY + 4 };
/** Below the commas stands the light that falls on the tape: a long empty one, photographed so many times smaller. */
export const ROLL = { x: COMMA.x, y: COMMA.held + GRID.stepY + 4, times: 5 };
/** The part of the tape that is seen on a photograph, down to the back of the body. */
export const rollOf = (name: Name): Rect => ({ x: TAPE.x + 6, y: SHOTS[name].y, width: TAPE.width - 12, height: -SHOTS[name].y });
/** The photograph of the held keys and that column. */
export const HELD: Rect = { ...PAD, width: PAD.width + GRID.stepX };

/** Close enough to each other that nobody sees the shadows jump when the photograph comes over the plain face. */
export const HOURS = [6.5, 7.5, 8.2, 9.6, 12.5, 15.6, 17, 18, 19.2, 23] as const;

/** The hour of the photograph that is nearest to an hour, in the same light: the sun's or the lamp's. */
export function nearest(hour: number): number {
  const { lamp } = hourly(hour);
  return HOURS.filter((at) => hourly(at).lamp === lamp).reduce((best, at) => Math.abs(at - hour) < Math.abs(best - hour) ? at : best);
}

/** The name of a photograph's file, without its kind. */
export const named = (shot: Name, hour: number, held: boolean): string => `${shot}-${Math.round(hour * 100)}${held ? "-held" : ""}`;
