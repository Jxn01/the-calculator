// The tape: how it is printed and fed, line by line, and how a sheet of paper that is pushed out of a slot lifts, curls and settles.
import { DEPTH, MM, SLOT, TAPE, tapeLength } from "./layout.ts";
import { print } from "./letters.ts";
import { LIP, TAPE_PIECE, TAPE_PIECES, TAPE_SIDE } from "./measures.ts";

/** The newest lines of the tape that are kept. */
export const TAPE_LINES = 60;
/** Of a longer tape the cut is never in sight. */
const LONGEST = (TAPE_PIECES - 1) * TAPE_PIECE;
/** The rhythm of a real printer of this kind, as it was recorded, in milliseconds: the key that asks for it has to land; the motor starts and needs so long
 *  to the first letter, or to where it moves the paper alone; from one move to the next that is of the paper alone; from the last letter to where the carriage
 *  flies back; and from there to the next line's first. */
const LANDS = 67, MOTOR = 200, ALONE = 162, BACK = 93, NEXT = 143;
/** The letters sit around a wheel that turns from one to the next: to the neighbour in so many milliseconds, and the whole way round in so many more. */
const WHEEL = "0123456789.,+−×÷=()^√πe", STEP_ON = 40, ROUND = 48;
/** The paper moves with the carriage: from so many milliseconds before it hits its stop until so many after, slow enough to be seen coming. The work on the
 *  next line begins earlier than that. */
const MOVES = [15, 75] as const, WORK = 40;
/** A job that takes longer than this is hurried, but never more than so many times. */
const PATIENCE = 2500, HURRY = 1.6;
/** What the paper does on its way, in steps of a millisecond: how it is pulled into its shape, how stiff it is, what it loses, and how much a push lifts it. */
const PULL = 1100, STIFF = 2600, LOSS = 26, PUSH = 9;

const smooth = (a: number, b: number, x: number): number => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };

/** Heights of the tape along its length: over the lip, down to the desk, a shallow wave, and towards the cut the bend it has kept from its roll. A short one
 *  stands up. */
export function bend(length: number): Float32Array {
  const lying = smooth(1, 18, length);
  return Float32Array.from({ length: TAPE_PIECES + 2 }, (_, i) => {
    const v = (i - 1.5) * TAPE_PIECE, up = Math.min(v, 9) + LIP;
    const stands = DEPTH.top + 0.15 + 0.12 * up + 0.075 * (up * up - TAPE_PIECE ** 2 / 4);
    const fall = 9.3 - 8.9 * smooth(-3, 48, v), wave = 2.2 * smooth(46, 68, v) * (1 - smooth(72, 100, v)) + 0.9 * smooth(105, 130, v) * (1 - smooth(130, 155, v));
    const curl = Math.max(0, v - Math.max(3, length - 30)) / 30;
    const lies = Math.max(0.25, fall + wave * (1 - smooth(length - 30, length, v)) + 6.5 * smooth(10, 26, length) * curl * curl);
    return stands + (lies - stands) * lying;
  });
}

/** No part of a tape this long is higher: its curve stays below the points that shape it, of which each piece has three. */
export const highest = (heights: Float32Array, length: number): number => Math.max(...heights.slice(0, Math.floor(length / TAPE_PIECE) + 4)) + TAPE_SIDE;

/** How a line is printed, in milliseconds from its beginning: whether the motor stood still, when the paper is brought to the head, when each letter is struck,
 *  and when the carriage flies back and takes the paper with it. For a line without letters the paper then moves alone. */
export interface Line { starts: boolean; feeds: number[]; letters: number[]; back: number }

/** Lead: whether the paper has to be brought to the head first. */
function plan(text: string, starts: boolean, lead: boolean, hurry: number): Line {
  const letters: number[] = [], feeds = lead ? [LANDS + MOTOR] : [];
  let t = starts ? LANDS + MOTOR + (lead ? ALONE : 0) : (text ? NEXT : ALONE) / hurry - WORK, before = -1;
  for (const letter of [...text].slice(0, TAPE.letters)) {
    const at = (WHEEL.indexOf(letter) + WHEEL.length) % WHEEL.length;
    if (letters.length) t += (STEP_ON + ROUND * ((at - before + WHEEL.length) % WHEEL.length) / WHEEL.length) / hurry;
    letters.push(t); before = at;
  }
  return { starts, feeds, letters, back: text ? t + BACK / hurry : t };
}

export class Paper {
  /** Told when a line begins, and how many milliseconds ago that was. */
  listener: ((line: Line, ago: number) => void) | null = null;
  /** What has been printed and is kept, the line under the head last: another list whenever anything of it changes. */
  lines: readonly string[] = [];
  /** How many lines there ever were, and how many are still to come out of the slot: a little more than the one under the head while the last is on its way. */
  number = 0; feed = 0;
  /** All the paper that ever came out, and what of it is behind the body, in millimetres. */
  run = 0; long: number;
  heights: Float32Array;
  private readonly speeds = new Float32Array(TAPE_PIECES + 2);
  private queue: string[] = [];
  private count: number | undefined;
  private line: Line | null = null;
  private at = 0;  // since the line under the head began
  private blow = Infinity;  // since the carriage of the line before hit its stop
  private rest = 0;  // time not yet spent, in milliseconds
  private moving = false;
  private readonly calm: boolean;
  private readonly start: number;

  constructor({ stub, calm }: { stub: boolean; calm: boolean }) {
    this.calm = calm;
    this.start = stub ? TAPE.stub - SLOT.y : 0;
    this.long = this.start * MM;
    this.heights = bend(this.long);
  }

  get still(): boolean { return !this.moving; }

  /** Takes the tape as it shall be. What is new at its end is printed; with nothing printed yet, or at rest from the start, it is simply there. Ago: how long
   *  before now the paper's own time has stopped. Count: how many lines there ever were, for a tape whose lines may all be alike. */
  show(lines: readonly string[], first: boolean, ago = 0, count?: number): void {
    const had = [...this.lines, ...this.queue], more = count === undefined || this.count === undefined ? null : count - this.count;
    let gone = 0;
    while (more === null && gone < had.length && had.slice(gone).some((line, i) => line !== lines[i])) gone++;
    const added = lines.slice(more === null ? had.length - gone : Math.max(0, lines.length - Math.max(0, more)));
    this.count = count;
    // Fewer than before: it is another tape.
    if (!lines.length && had.length || more !== null && more < 0 || first || this.calm) {
      // For who wants less motion the paper is there at once, but it is heard all the same.
      if (!first) for (const [i, text] of added.entries()) {
        const line = plan(text, i === 0, false, 1);
        this.listener?.(line, ago);
        ago -= line.back + WORK;
      }
      this.lines = lines.slice(-TAPE_LINES); this.number = lines.length < TAPE_LINES ? lines.length : count ?? this.number + added.length; this.queue = []; this.feed = 0; this.blow = Infinity; this.line = null;
      this.measure();
      this.heights = bend(this.long); this.speeds.fill(0); this.moving = false;
      return;
    }
    if (!added.length) return;
    this.queue.push(...added);
    if (!this.moving) this.rest = 0;
    this.moving = true;
    if (!this.line) this.next(true, ago);
  }

  /** Begins the next line, if there is one. */
  private next(starts: boolean, ago: number): void {
    const text = this.queue.shift();
    this.line = null;
    if (text === undefined) return;
    // Paper that only moves is no work, and nothing is hurried for it.
    const left = [text, ...this.queue].filter(Boolean).reduce((sum, t) => sum + NEXT + BACK + Math.min(TAPE.letters, [...t].length) * (STEP_ON + ROUND / 2), 0);
    this.line = plan(text, starts, !this.number, Math.min(HURRY, Math.max(1, left / PATIENCE)));
    this.at = 0;
    this.listener?.(this.line, ago);
    this.lines = [...this.lines, text].slice(-TAPE_LINES);
    this.number++;
    this.feed++;
  }

  private measure(): void {
    const whole = this.number ? tapeLength(this.number) - this.feed * TAPE.line : this.start;
    // Before the first line the paper runs up to where the head is.
    const brought = this.number === 1 && this.line?.feeds.length ? this.moved(this.at - this.line.feeds[0]!) : 1;
    this.run = (this.start + (whole - this.start) * brought) * MM;
    this.long = Math.min(this.run, LONGEST);
  }

  /** How much of its way by a line the paper has done so many milliseconds after the blow. */
  private moved(since: number): number { return smooth(-MOVES[0], MOVES[1], since); }

  /** Lets time pass, in milliseconds. Gives whether anything has moved. */
  step(time: number): boolean {
    if (!this.moving) return false;
    this.rest += time;
    while (this.rest >= 1) { this.rest--; this.tick(); }
    return true;
  }

  private tick(): void {
    const before = this.run;
    this.blow++;
    if (this.line && ++this.at >= this.line.back + WORK) { this.blow = this.at - this.line.back; this.next(false, this.rest); }
    this.feed = 1 - this.moved(this.blow) + (this.line ? 1 - this.moved(this.at - this.line.back) : 0);
    this.measure();
    // The paper: every point is pulled towards the shape it will lie in and towards its neighbours, and a push from behind lifts the free part.
    const speed = this.run - before, shape = bend(this.long), h = this.heights, last = Math.min(h.length - 1, Math.floor(this.long / TAPE_PIECE) + 3);
    let still = !this.line && !this.feed;
    for (let i = 0; i < h.length; i++) {
      if (i < 3 || i > last) { h[i] = shape[i]!; this.speeds[i] = 0; continue; }
      const v = (i - 1.5) * TAPE_PIECE, loose = Math.sin(Math.PI * Math.min(1, v / Math.max(30, Math.min(this.long, 75))));
      const off = h[i]! - shape[i]!, bent = i < last ? (h[i - 1]! - shape[i - 1]! + h[i + 1]! - shape[i + 1]!) / 2 - off : h[i - 1]! - shape[i - 1]! - off;
      this.speeds[i]! += (-PULL * off + STIFF * bent - LOSS * this.speeds[i]!) / 1000 + PUSH * speed * loose;
    }
    for (let i = 3; i <= last; i++) {
      h[i]! += this.speeds[i]! / 1000;
      if (h[i]! < 0.25) { h[i] = 0.25; this.speeds[i] = Math.abs(this.speeds[i]!) * 0.2; }
      if (Math.abs(h[i]! - shape[i]!) > 0.004 || Math.abs(this.speeds[i]!) > 0.2) still = false;
    }
    if (still) { this.heights = shape; this.speeds.fill(0); this.moving = false; this.rest = 0; }
  }

  /** Sets the kept lines into a sheet of dots, from a row on. The newest is there as a whole while it is printed: nobody sees the head at work. */
  set(sheet: Uint8Array, width: number, row: number): void {
    this.lines.forEach((text, i) => { print([...text].slice(0, TAPE.letters).join(""), sheet, width, row + i); });
  }
}
