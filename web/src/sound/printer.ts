// How a line sounds that is printed: motor, letters and carriage of a real printer, laid one after the other as the picture prints them.
import type { Line } from "../picture/paper.ts";
import { RATE, gainTo, type Takes } from "./takes.ts";

type Marks = readonly number[];
export interface PrinterTakes {
  /** The motor alone, from its start until the first letter: from, to. */ starts: readonly Marks[];
  /** Whole lines: a quiet moment, the blow of a letter, a quiet moment, and so on. */ lines: readonly Marks[];
  /** The carriage flies back and the motor runs down: from, blow, to. */ ends: readonly Marks[];
  /** The paper alone moves by a line: from, blow, to. */ feeds: readonly Marks[];
  /** The motor runs down after that: from, to. */ stops: readonly Marks[];
}
/** A part of the recording with one blow in it. */
interface Part { from: number; blow: number; to: number }

/** How loud a letter is, on the scale of the recordings. In the room it is 14 decibels louder than a key; here only 3, or one of the two would hurt or be lost. */
export const LOUD = 5;
const ms = RATE / 1000;
/** Pieces lie over each other for so many samples; the motor comes in from under the carriage in so many. */
const OVER = 2 * ms, UNDER = 30 * ms;
/** So many takes fit a letter about equally well, and so many were heard too lately. */
const FIT = 7, WAIT = 14;
/** No letter is cut off by the next one's beginning before it has rung for so long; and usually that one begins so long before its own blow. */
const LEAST = 5 * ms, LEAD = 26 * ms;
const part = ([from, blow, to]: Marks): Part => ({ from: from!, blow: blow!, to: to! });

export class Printer {
  private readonly letters: Part[]; private readonly gain: number;
  private readonly heard: Part[] = [];
  private readonly turns = { starts: 0, ends: 0, feeds: 0, stops: 0 };
  private readonly takes: Takes<PrinterTakes>; private readonly chance: () => number;

  constructor(takes: Takes<PrinterTakes>, chance: () => number = Math.random) {
    this.takes = takes; this.chance = chance; this.gain = gainTo(LOUD, takes.about);
    this.letters = takes.about.lines.flatMap((marks) => marks.flatMap((from, i) => (i % 2 === 0 && i + 2 < marks.length ? [{ from, blow: marks[i + 1]!, to: marks[i + 2]! }] : [])))
      .sort((a, b) => a.to - a.blow - (b.to - b.blow));
  }

  /** The next one of a kind, each in its turn. */
  private next(kind: keyof Printer["turns"]): Marks { const all = this.takes.about[kind]; return all[this.turns[kind]++ % all.length]!; }

  /** A letter that rings for so many samples after its blow, and begins so early that nothing is missing after the one before it, whose blow was so long ago. */
  private letter(rings: number, early: number, before: number): Part {
    const free = this.letters.filter((l) => !this.heard.includes(l)), fit = free.filter((l) => l.to - l.blow >= rings && l.blow - l.from >= early).slice(0, FIT);
    const among = fit.length ? fit : free.slice(-FIT), letter = among[Math.floor(this.chance() * among.length)]!;
    this.heard.push(letter);
    if (this.heard.length > WAIT) this.heard.shift();
    return { ...letter, from: Math.max(letter.from, Math.ceil(letter.blow - before + LEAST)) };
  }

  /** The sound of a line, and so many milliseconds after the line's beginning it begins. */
  line({ starts, feeds, letters, back }: Line): { data: Float32Array<ArrayBuffer>; from: number } {
    // What is heard, and the sample at which its blow is due.
    const laid = feeds.map((t) => ({ ...part(this.next("feeds")), at: t * ms }));
    letters.forEach((t, i) => {
      const at = t * ms, last = laid.at(-1), before = last ? at - last.at : Infinity;
      laid.push({ ...this.letter(((letters[i + 1] ?? back) - t) * ms - LEAD, last ? before - (last.to - last.blow) : 0, before), at });
    });
    laid.push({ ...part(this.next(letters.length ? "ends" : "feeds")), at: back * ms });
    if (!letters.length) {
      const [from, to] = this.next("stops") as [number, number], moved = laid.at(-1)!;
      laid.push({ from, blow: from, to, at: moved.at + moved.to - moved.blow });
    }
    const end = laid.at(-1)!;
    // Before all of them runs the motor: from its start, or in the middle of its work, where it goes on under the carriage of the line before.
    const motor = this.next("starts") as [number, number], first = laid[0]!, begins = first.at - first.blow + first.from, long = Math.min(motor[1] - motor[0], starts ? Infinity : begins + 12 * ms), start = Math.round(begins - long);
    const out = new Float32Array(Math.ceil(end.at) + end.to - end.blow - start);
    this.lay(out, motor[1] - Math.round(long), motor[1] + OVER, 0, starts ? OVER : UNDER);
    laid.forEach((p, i) => {
      const at = Math.round(p.at - p.blow + p.from) - start, next = laid[i + 1], until = next ? Math.round(next.at - next.blow + next.from) - start : out.length, stops = Math.min(until, at + p.to - p.from);
      this.lay(out, p.from, p.from + stops - at + (next ? OVER : 0), at, OVER);
      // Where a piece is too short the motor is heard alone.
      if (stops < until) this.lay(out, motor[1] - (until - stops), motor[1] + OVER, stops, OVER);
    });
    return { data: out, from: start / ms };
  }

  /** Lays a part of the recording over what is there, with soft ends. */
  private lay(out: Float32Array, from: number, to: number, at: number, soft: number): void {
    const { gain, takes: { data } } = this, long = Math.min(to - from, out.length - at, data.length - from), first = Math.max(0, -at), rise = Math.min(long, soft), fall = Math.max(rise, long - OVER);
    // Two seconds are a hundred thousand samples, and the picture is waiting: only the ends are worked out with care.
    for (let i = first; i < rise; i++) out[at + i]! += gain * data[from + i]! * i / soft * Math.min(1, (long - i) / OVER);
    for (let i = Math.max(first, rise); i < fall; i++) out[at + i]! += gain * data[from + i]!;
    for (let i = Math.max(first, fall); i < long; i++) out[at + i]! += gain * data[from + i]! * (long - i) / OVER;
  }
}
