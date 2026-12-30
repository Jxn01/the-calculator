// The light of the picture at an hour of the day, as the page around it needs it: without the picture, which comes later.

/** The longest shadow of the plain calculator, in units of its sheet. */
export const LONGEST = 110;

/** What the light leaves of each colour when the sun is low, and in the light of the lamp. */
const LOW = [0.98, 0.965, 0.935], LAMP = [0.975, 0.965, 0.915];

/** Hour, the colour of the desk, where the shadow of the calculator ends, to the right and down, and how far it is from the light of the day, below 0 for the lamp. Between two rows everything changes evenly. */
const HOURS: readonly (readonly [number, number, number, number, number, number, number])[] = [
  [0, 159, 114, 75, 15, 21, -1], [5.6, 158, 114, 75, 15, 21, -1], [5.85, 153, 110, 75, 15, 21, -1], [5.95, 148, 108, 75, 15, 21, -1], [6, 139, 102, 71, 15, 21, -1],
  [6.05, 133, 97, 69, 15, 21, -1], [6.1, 130, 95, 68, 15, 21, -1], [6.15, 131, 96, 69, 104, -35, 1], [6.3, 144, 106, 76, 106, -31, 1],
  [6.35, 150, 110, 78, 106, -29, 1], [6.7, 164, 117, 79, 108, -19, 1], [6.95, 170, 121, 80, 99, -11, 1], [7.3, 173, 123, 81, 82, -1, 0.8],
  [8.4, 174, 125, 84, 49, 16, 0.2], [9.25, 173, 125, 85, 32, 22, 0], [11.9, 174, 125, 85, 2, 28, 0], [14.45, 173, 125, 85, -2, 31, 0],
  [16.3, 173, 125, 85, -27, 32, 0.2], [17.6, 174, 124, 83, -59, 28, 0.8], [18.45, 172, 122, 80, -97, 19, 1], [18.7, 171, 121, 79, -109, 13, 1],
  [19, 168, 119, 78, -110, 4, 1], [19.25, 163, 116, 78, -110, -4, 1], [19.7, 148, 109, 78, -109, -17, 1], [19.8, 142, 105, 75, -108, -20, 1], [19.85, 142, 105, 75, 15, 21, -1],
  [19.9, 149, 109, 77, 15, 21, -1], [20.15, 158, 114, 76, 15, 21, -1], [20.5, 159, 114, 75, 15, 21, -1], [24, 159, 114, 75, 15, 21, -1],
];

/** Colours go from 0 to 255; `light` is what it leaves of white, and `lamp` whether it comes from the lamp. */
export function hourly(hour: number): { desk: number[]; shadow: number[]; light: number[]; lamp: boolean } {
  const next = Math.max(HOURS.findIndex(([at]) => at > hour), 1), a = HOURS[next - 1]!, b = HOURS[next]!, t = Math.min(1, (hour - a[0]) / (b[0] - a[0]));
  const now = a.map((value, i) => value + (b[i]! - value) * t);
  return { desk: now.slice(1, 4).map(Math.round), shadow: now.slice(4, 6), lamp: now[6]! < 0, light: (now[6]! < 0 ? LAMP : LOW).map((part) => Math.round(255 * (1 - (1 - part) * Math.abs(now[6]!)))) };
}
