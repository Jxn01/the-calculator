// The light at an hour of the day: a window outside the picture that stands where the sun stands, and a lamp for the night.
import { VEIL, screen, slanted } from "./tone.ts";

type Three = [number, number, number];
export interface Light {
  /** The sun or the lamp: where it is, the radius of its disc, what it gives to a flat sheet in the middle, and how much of it stays a cone. */
  lamp: Three; radius: number; shine: Three; cone: number;
  /** The window: its middle, the direction along its sill, half its size, its brightness, and how much of the lamp comes through it. */
  window: Three; sill: Three; half: [number, number]; sky: Three; through: number;
  /** What the room gives from above, the desk from below, and the body between its keys. */
  room: Three; desk: Three; deck: Three;
  /** What the camera makes of it: how far it opens, for each colour. */
  exposure: Three;
}

const mix = (a: number, b: number, t: number): number => a + (b - a) * t;
const mix3 = (a: Three, b: Three, t: number): Three => [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)];
const times = (a: Three, k: number): Three => [a[0] * k, a[1] * k, a[2] * k];
const ease = (from: number, to: number, x: number): number => { const t = Math.min(1, Math.max(0, (x - from) / (to - from))); return t * t * (3 - 2 * t); };

/** The desk's own colour, as light. */
export const DESK: Three = [0.4610, 0.2183, 0.0757];

/** What so dull a desk mirrors of the room and the sky, wherever it is looked at from. */
const SHEEN = 0.03;

/** How much of the window's brightness reaches a flat sheet, by its size and where it stands. The shader uses the same number. */
export const WINDOW_GAIN = 0.56;
function windowOnDesk(at: Three, half: readonly [number, number], sill: Three): number {
  const q = at[0] ** 2 + at[1] ** 2 + at[2] ** 2, d = Math.sqrt(q);
  return WINDOW_GAIN * 4 * half[0] * half[1] / Math.PI * Math.max(0, (-sill[1] * at[0] + sill[0] * at[1]) / d) / q * at[2] / d;
}

/** How much of the light's own colour the camera takes away. */
const ADAPTED = 0.75;

/**
 * Colours as light of the same brightness. The sun: a black body of 5800 K after the air has scattered its share (Rayleigh's depth of 0.097
 * at 550 nm, and haze), high in the sky and near the horizon. The sky: what the air scattered, a third of it by haze. After sunset
 * only the blue is left. Around a low sun the sky is rose, not blue. The room gives back what falls on its floor, its walls and the desk, so it is much warmer than the sky.
 */
const SUN: Three = [1.17, 0.975, 0.785], LOW_SUN: Three = [1.42, 0.93, 0.44];
const SKY: Three = [0.83, 0.945, 1.74], LOW_SKY: Three = [1.2, 0.91, 1.08], DUSK: Three = [0.68, 0.91, 1.9];
const ROOM: Three = [1.08, 0.99, 0.85], LOW_ROOM: Three = [1.16, 0.97, 0.76];
/** The radius of the sun as an angle, with the bright haze close around it (the disc alone is 0.0046). */
const SUN_SIZE = 0.0126;

export function light(hour: number): Light {
  const h = ((hour % 24) + 24) % 24;
  const sun = ease(6.2, 7.2, h) * (1 - ease(18.9, 19.7, h));
  const lamp = h < 12 ? 1 - ease(5.2, 6.15, h) : ease(19.8, 20.5, h);  // switched on when the sun has gone
  const day = ease(5.2, 7, h) * (1 - ease(19.2, 20.8, h));
  const height = Math.max(0.12, 0.92 * Math.sin(Math.PI * (h - 5) / 15.4));  // of the sun, in radians
  const side = (h - 13.2) * 15 * Math.PI / 180;  // from the top of the desk, the morning on the left
  const low = 1 - ease(0.15, 0.85, height), blue = 1 - sun;
  const toward = (up: number, far: number): Three => [Math.sin(side) * Math.cos(up) * far, Math.cos(side) * Math.cos(up) * far, Math.sin(up) * far];

  const night = lamp > 0, turn = side + 0.3;  // the wall is not square to the sun
  const up = height + 0.45 * blue * (1 - height), half: [number, number] = [235, 335];
  const window = toward(up, 420 / Math.cos(up)), sill: Three = [Math.cos(turn), -Math.sin(turn), 0];
  const shine: Three = night ? times([0.92, 0.77, 0.56], lamp) : times(mix3(SUN, LOW_SUN, low), mix(0.95, 1.55, low) * Math.sin(height) * sun);
  const sky = times(mix3(mix3(SKY, LOW_SKY, low), DUSK, blue), 2.7 * mix(0.02, 1, day) * mix(1, 0.75, low));
  const room = mix3([0.04, 0.038, 0.042], times(mix3(ROOM, LOW_ROOM, low), 0.095), day);
  const through = windowOnDesk(window, half, sill);
  const flat = [0, 1, 2].map((i) => shine[i]! + sky[i]! * through + room[i]!) as Three;
  // A camera opens up when the light goes, but not all the way: an evening may look like one.
  const open = Math.min(3.2, 1.05 * (0.92 / (0.3 * flat[0] + 0.6 * flat[1] + 0.1 * flat[2])) ** 0.8) * mix(1, 0.84, lamp);
  // It also takes most of the light's own colour away, as eyes do: the desk is the same yellow in the evening, and the evening is still warm.
  const grey = 0.2126 * flat[0] + 0.7152 * flat[1] + 0.0722 * flat[2];
  const exposure = flat.map((v) => open * (grey / v) ** ADAPTED) as Three;
  const desk: Three = [flat[0] * DESK[0], flat[1] * DESK[1], flat[2] * DESK[2]];
  return {
    ...(night ? { lamp: [-135, 118, 300] as Three, radius: 30, cone: 1, through: 0 } : { lamp: toward(height, 60000), radius: 60000 * SUN_SIZE, cone: 0, through: 1 }),
    shine, window, sill, half, sky, room, desk, deck: times(flat, 0.36), exposure,
  };
}

/** The desk at the upper edge of a tall window as the screen shows it, in steps from 0 to 255: what is around the picture there takes this colour. */
export function brow(hour: number): Three {
  const { desk, exposure } = light(hour);
  return screen([0, 1, 2].map((i) => desk[i]! * (1 + SHEEN / DESK[i]!) * exposure[i]! * slanted(0.5) + VEIL[i]!) as Three).map((v) => Math.round(v * 255)) as Three;
}
