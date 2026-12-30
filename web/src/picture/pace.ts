// How much a frame may cost. The rate of the screen comes first: a frame that would be late gives up samples, then resolution, and gets them back later.

import { COARSE } from "./filter.ts";

export interface Plan { /** Samples for every pixel, and for the pixels where something moves. */ whole: number; part: number; /** In so many strips, one a frame, the samples for every pixel are taken. */ strips: number; /** Of the full resolution, each way. */ scale: number;
  /** For each part that waits: the samples, and over how much of its height. */ later: [samples: number, share: number][] }
/** A part that moved a moment ago: how much of the picture it is, and how many samples it still needs. */
export interface Waiting { size: number; need: number }

/** Of the time between two frames, what the picture takes. The rest is for the page, the browser and everybody else. */
const SHARE = 0.68;
/** The steps the resolution goes down in. Each has to be missed or met for a while, or the picture would jump to and fro. */
const SCALES = [1, 0.84, 0.71, 0.59, 0.5], PATIENCE = 24;
const MOST = 32, LEAST = 2, STRIPS = 4;
/** Of its budget, what the first frame after a rest may use. */
const COLD = 0.2;
/** And the frames before anything is known of the card: rather too few samples than one long wait. */
const CAREFUL = 0.25;
/** The first so many times that a frame was measured tell most; after that a card without a timer is asked once in so many frames. */
const FIRST = 6, ASK = 30;
/** What is left of the budget at least. Frames that are late all the same have another reason. */
const FLOOR = 0.4;
/** After so many frames on time that had no room for a whole pass, twice as much is tried; how much longer it waits after a try that was too much, and at most. */
const TRY = 8, WARY = 16, LATEST = 2048;
/** A pass and all that follows it, of a million pixels, on a card nobody has measured yet: a phone's. */
const GUESS = 2.6;

/** What a frame was made of, in millions: samples, pixels put together, pixels shown, those of them with leaves that move, and samples of keys, digits and paper. */
export type Work = [samples: number, merged: number, shown: number, swayed: number, close: number];

export class Pace {
  /** Milliseconds between two frames of this screen. */
  beat = 1000 / 60;
  /** What a million of each take, in milliseconds. */
  private cost: Work = [GUESS, GUESS * 0.15, GUESS * 0.06, GUESS * 0.4, GUESS * 1.3];
  /** What is left of the budget after late frames, and how far it may come back. */
  private left = CAREFUL; private ceiling = 1;
  /** How many late frames there were lately, less what was on time; and how long it is since they were too many. */
  private late = 0; private calm = 0;
  /** A card that rests runs slowly, up to fourteen times, and needs some frames to wake up. */
  private awake = 1;
  private last = -1; private gaps: number[] = []; private drawn = 0;
  private step = 0; private want = 0;
  /** How often a frame was measured, and one with something that moves; how many there were since; whether the last one took longer than it may; whether one was late. */
  private known = 0; private close = 0; private unasked = 0; private over = false; private doubt = false;
  /** Whether nothing moves and what waits is too dear for one frame. Frames on time in a row; those since the last try, and how many of them it takes. */
  private poor = false; private even = 0; private idle = 0; private wait = TRY;
  /** While a try has not failed: what a frame took before it. */
  private tried = 0;
  /** The time of the last frame that was measured. */
  ms = 0;

  /** The gaps between frames while nothing was drawn yet. */
  listen(gaps: readonly number[]): void {
    const sorted = gaps.filter((g) => g > 2 && g < 60).sort((a, b) => a - b);
    if (sorted.length > 2) this.beat = Math.min(34, sorted[sorted.length >> 1]!);
  }

  /** A frame begins. The one before was drawn too, unless the picture was at rest. */
  tick(now: number, drew: boolean): void {
    const gap = drew && this.last >= 0 ? now - this.last : 0;
    this.last = now;
    this.awake = drew ? Math.min(1, this.awake * 1.12) : COLD;
    if (gap <= 0 || gap > 250) return;
    this.gaps.push(gap);
    if (this.gaps.length > 40) this.gaps.shift();
    this.drawn++; this.unasked++; this.calm++;
    if (this.gaps.length === 40 && this.drawn % 20 === 0) { const usual = [...this.gaps].sort((x, y) => x - y)[20]!; if (usual > 2 && usual < this.beat * 0.8) this.beat = usual; }
    if (gap > this.beat * 1.5) {
      // What the picture takes is measured. A late frame now and then is somebody else's; only when they keep coming does it make room for the others.
      this.doubt = true; this.even = 0;
      if (!this.over) this.late++;
      if (this.known && this.late > 2.4) { this.ceiling = this.left = Math.max(FLOOR, this.left * 0.75); this.late = this.calm = 0; }
      // Always late, however little is drawn: it is the screen that is slow.
      if (this.gaps.length === 40 && this.left <= FLOOR) { const g = [...this.gaps].sort((a, b) => a - b)[8]!; if (g > this.beat * 1.3) { this.beat = Math.min(34, g); this.left = this.ceiling = 1; this.late = 0; this.gaps = []; } }
    } else {
      this.late = Math.max(0, this.late - 1 / 6);
      if (this.calm > 600) this.ceiling = 1;
      if (this.known) this.left = Math.min(this.ceiling, this.left * 1.02);
      this.even++;
      if ((this.tried || this.poor && this.ms) && ++this.idle >= (this.tried ? TRY : this.wait)) {
        if (this.tried) this.wait = TRY;
        // A price that is too high keeps the frames so small that no clock can tell. So it is halved, and the next frame is waited for.
        this.tried = this.poor ? this.ms : 0; this.idle = 0;
        if (this.poor) { this.cost = this.cost.map((k) => k / 2) as Work; this.unasked = 2 * ASK; }
      }
    }
  }

  /** Whether the next frame should be waited for, to see how long it takes. Where the card has a timer that is needed only if nothing comes from it. */
  asks(timed: boolean, moving: boolean): boolean {
    return this.awake === 1 && this.unasked >= (timed ? 2 * ASK : this.over || this.doubt || (moving ? this.close : this.known) < FIRST ? 0 : ASK);
  }

  /** What a frame took on the card, and what was in it. */
  spent(ms: number, work: Work): void {
    const parts = this.cost.map((k, i) => k * work[i]!), all = parts.reduce((x, y) => x + y), first = this.known < FIRST;
    this.ms = ms; this.unasked = 0; this.doubt = false;
    if (all <= 0 || ms <= 0 || ms > 200 && !first) return;
    if (this.tried && ms > Math.min(this.beat * (this.even > 2 ? 1.25 : 1), this.tried * 1.4)) {
      // More work took more time: the price was right.
      this.cost = this.cost.map((k) => k * 2) as Work;
      this.tried = this.idle = 0; this.wait = Math.min(LATEST, this.wait * WARY);
      return;
    }
    // Some clocks run on until the next frame begins. About a whole frame, and none was late: that says nothing about what was drawn.
    if (ms > all && this.even > 2 && (this.tried || ms > this.beat * 0.9)) { this.known++; return; }
    if (!this.known) this.left = 1;
    // Late frames of this kind are the picture's own doing: its price goes up, and nobody has to make room.
    this.over = ms > this.beat * SHARE * 1.2;
    if (this.over) this.late = 0;
    this.known++;
    if (work[4] > 0) this.close++;
    const off = Math.min(first ? 8 : 2, Math.max(first ? 1 / 8 : 0.5, ms / all)), share = Math.max(0.25, 1 / this.known);
    // Each part is blamed for as much of the difference as it has of the whole.
    const by = parts.map((p) => 1 + (off - 1) * share * p / all), rays = this.cost[0] * work[0] > this.cost[4] * work[4] ? by[0]! : by[4]!;
    // What was not in the frame gets dearer with the samples: it is made of the same rays.
    this.cost = this.cost.map((k, i) => k * (parts[i]! > 0 ? by[i]! : rays)) as Work;
    if (off < 0.7) this.unasked = ASK;
  }

  /** Whether there is time for leaves that move, next to a key that does. */
  roomForLeaves(pixels: number): boolean {
    const [, b, c, d, e] = this.cost;
    return pixels * (c + d / COARSE ** 2 + 0.05 * (b + e * LEAST)) < this.beat * SHARE * this.left;
  }

  /**
   * What the next frame may do. Pixels: how many the full picture has, in millions; moving: which part of it has to be drawn afresh; everywhere:
   * the whole of it moves, so that it cannot wait; unfinished: some pixels still need samples; sways: the leaves move; waiting: what moved a moment
   * ago, those that need most first.
   */
  plan(pixels: number, moving: number, everywhere: boolean, unfinished: boolean, sways = false, waiting: readonly Waiting[] = []): Plan {
    const [a, b, c, d, e] = this.cost, budget = this.beat * SHARE * this.left * this.awake - (sways ? c + d / COARSE ** 2 : c) * pixels;
    if (!everywhere) this.step = this.want = 0;
    else {
      // The first step at which a sample for one pixel in four and two for each of the moving parts fit.
      const fits = SCALES.findIndex((s) => (a / STRIPS + e * LEAST * moving + b) * pixels * s * s <= budget), to = fits < 0 ? SCALES.length - 1 : fits;
      this.want = to === this.step ? 0 : this.want + 1;
      if (this.want > (to > this.step ? 2 : PATIENCE)) { this.step += Math.sign(to - this.step); this.want = 0; }
    }
    const scale = SCALES[this.step]!, size = pixels * scale * scale, most = Math.max(LEAST, Math.floor(MOST * this.awake));
    let room = budget - (everywhere ? b * size : b * moving * size), part = 0;
    if (moving > 0) {
      // Where something moves samples do the most, but a finished picture is wanted too.
      const share = everywhere ? 0.4 : unfinished || waiting.length ? 0.7 : 1, each = e * moving * size;
      part = Math.min(most, Math.max(each * LEAST > room ? 1 : LEAST, Math.floor(room * share / each)));
      room -= part * each;
    }
    // What moved a moment ago knows less than the rest of the picture and comes before it. A part that is too large for one frame is done in strips.
    const longest = everywhere ? STRIPS : 4 * STRIPS, later = waiting.map(({ size: of, need }, i): [number, number] => {
      if (everywhere) return [0, 0];
      const area = of * size, times = Math.min(most, need, Math.floor((room / area - b) / e)), share = times > 0 ? 1 : Math.max(moving || i ? 0 : 1 / longest, room / area / (e + b));
      if (share < 1 / longest) return [0, 0];
      room -= times > 0 ? (times * e + b) * area : room;
      return [Math.max(1, times), share];
    });
    const rest = { part, scale, later };
    this.poor = !moving && !everywhere && later.some(([, share]) => share < 1);
    if (!everywhere && !unfinished) return { whole: 0, strips: 1, ...rest };
    // Pixels that get samples have to be put together as well; when everything moves that is paid for already.
    const again = everywhere ? 0 : b * size, whole = Math.floor((room - again) / (a * size));
    if (whole > 0) return { whole: Math.min(most, whole), strips: 1, ...rest };
    const strips = room > 0 ? Math.ceil((a * size + again) / room) : Infinity;
    this.poor = !moving && !everywhere;
    return { whole: strips <= longest || everywhere || !moving && !waiting.length ? 1 : 0, strips: Math.min(strips, longest), ...rest };
  }
}
