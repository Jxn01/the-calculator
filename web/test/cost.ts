// What work costs: milliseconds of the processor, as they are on the computer that the limits were set on. A slow computer, or one with much else to do, needs
// longer for everything, so a fixed piece of work done just before and just after says how much longer.
import { cpuUsage } from "node:process";

interface Means { /** Milliseconds this program has worked. */ clock: () => number; yardstick: () => void; /** How many of them the yardstick takes on that computer. */ there: number }

const line = new Float32Array(1 << 18);
/** Sums, products and a megabyte of numbers, which is what the measured work is made of too. */
function yardstick(): void {
  let x = 0.5;
  for (let i = 0; i < 1 << 21; i++) { x = x * 3.9 * (1 - x); line[(i * 7) & (line.length - 1)]! += x; }
}
const HERE: Means = { clock: () => { const { user, system } = cpuUsage(); return (user + system) / 1000; }, yardstick, there: 2.65 };

function taken(work: () => void, { clock }: Means): number {
  const start = clock();
  work();
  return clock() - start;
}

/** How many times as long as there everything takes here and now, and never less than once. */
export function slower(means = HERE): number {
  return Math.max(1, Math.min(...[1, 2, 3].map(() => taken(means.yardstick, means))) / means.there);
}

/** The cheapest of some tries. */
export function cost(work: () => void, tries: number, means = HERE): number {
  let least = Infinity, before = slower(means);
  for (let i = 0; i < tries; i++) {
    const took = taken(work, means), after = slower(means);
    least = Math.min(least, took / ((before + after) / 2));
    before = after;
  }
  return least;
}

for (let i = 0; i < 3; i++) yardstick();  // the first ones are slower everywhere
