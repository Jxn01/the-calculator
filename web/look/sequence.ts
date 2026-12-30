// The sequence every change of the picture is judged by: 1 2 8 × 7 =, an endless answer, C, and the camera from side to side. And short ones: a line that is
// printed under others, and for the keys alone a tap, and one key ten times in a second.
import type { KeyName, Scene } from "../src/picture/picture.ts";
import { scene, tape } from "./scenes.ts";

interface Event { at: number; press?: KeyName; /** Where on the key, −1 to 1 each way from its middle, y upwards. */ on?: [number, number]; release?: KeyName; change?: Partial<Scene> }

const LONG = [...tape("e^(π√163)", 3), ""], SUM = ["128×7", "896", ""];
const EVENTS: Event[] = [
  { at: 100, press: "1", on: [0.1, -0.2], change: { entry: "1", answer: "1" } }, { at: 185, release: "1" },
  { at: 220, press: "2", on: [-0.7, 0.3], change: { entry: "12", answer: "12" } }, { at: 300, release: "2" },
  { at: 340, press: "8", on: [0.8, 0.8], change: { entry: "128", answer: "128" } },
  { at: 385, press: "×", on: [0, 0.6], change: { entry: "128×", dim: true } }, { at: 420, release: "8" }, { at: 470, release: "×" },
  { at: 520, press: "7", on: [0, 0], change: { entry: "128×7", answer: "896", dim: false } }, { at: 600, release: "7" },
  { at: 680, press: "=", on: [0.2, -0.8], change: { tape: SUM } }, { at: 780, release: "=" },
  { at: 2300, press: "=", on: [0, 0], change: { entry: "e^(π√163)", answer: scene("endless", 1).answer, tape: [...SUM, ...LONG] } }, { at: 2390, release: "=" },
  { at: 3800, press: "C", on: [-0.4, 0.4], change: { entry: "", answer: "0" } }, { at: 3890, release: "C" },
  { at: 4200, change: { lean: [1, 0.2] } }, { at: 4700, change: { lean: [-1, -0.4] } }, { at: 5300, change: { lean: [0, 0] } },
  { at: 6300, change: { covered: 1 } }, { at: 7400, change: { covered: 0 } }, { at: 7700, change: { hour: 18.4 } },
];
const TAPS: Event[] = Array.from({ length: 10 }, (_, i): Event[] => [{ at: 100 + i * 100, press: "5", on: [0.2 * Math.sin(i * 2.4), 0.2 * Math.cos(i * 2.4)], change: { entry: "5".repeat(i + 1), answer: "5".repeat(i + 1) } }, { at: 140 + i * 100, release: "5" }]).flat();
const OLD = Array.from({ length: 9 }, (_, i) => [`${i + 1}×${i + 11}`, `${(i + 1) * (i + 11)}`, ""]).flat(), DONE = { entry: "355÷113", answer: "3.1415929204" };
/** A line and its answer on a tape that is there already. */
const JOB: Event[] = [{ at: 0, change: { ...DONE, tape: OLD } }, { at: 100, press: "=", on: [0.1, 0], change: { tape: [...OLD, "355÷113", "3.14159292035398230088496", ""] } }, { at: 190, release: "=" }];
export const PLAYS: Record<string, readonly Event[]> = { sums: EVENTS, print: JOB, tap: [{ ...TAPS[0]!, on: [0, 0] }, { at: 135, release: "5" }], taps: TAPS };
export const LENGTH = 10300;
/** The moments compared with a converged picture, in milliseconds, and what each of them shows. */
export const MOMENTS: readonly (readonly [number, string])[] = [
  [104, "first frame of a press"], [121, "key going down"], [200, "key coming back"], [395, "two keys, digits fade"], [525, "a new number"], [1010, "a line is printed"], [1432, "the paper comes out"],
  [2280, "at rest again"], [2650, "a long answer"], [3825, "C"], [4300, "the camera moves"], [4850, "and back"], [6700, "the cells are covered"], [8400, "the hour jumps"], [9300, "and is nearly there"],
];

/** The scene at a time, and its number: it is another scene when the number is another. */
export function at(time: number, play = "sums"): [Scene, number] {
  let now = scene("idle", 0), count = 0;
  const down = new Map<KeyName, [number, number]>();
  for (const e of PLAYS[play]!) {
    if (e.at > time) break;
    count++;
    if (e.press) down.set(e.press, e.on ?? [0, 0]);
    if (e.release) down.delete(e.release);
    now = { ...now, ...e.change };
  }
  return [{ ...now, down }, count];
}
