// From one scene to the next: what is where at a moment. Nothing here knows about the graphics card.
import { GROUND, Key } from "./dome.ts";
import { ANSWER, ENTRY, KEYS, cellsOf, keyRect, solid, type KeyName } from "./layout.ts";
import { LEFT, RIGHT, ROWS, STEP, blows, print, segments } from "./letters.ts";
import { SIGNS } from "./legends.ts";
import { ARROWS, KEY_TOP, LEANS, LINE, SHEET_LINES, SHEET_WIDTH } from "./measures.ts";
import { Paper, TAPE_LINES, type Line } from "./paper.ts";
import { pull, resting, spring, type Stuff } from "./springs.ts";

export interface Scene {
  entry: string;
  /** In digits it may have ◂ before them or ▸ after them, for those that are out of sight. */
  answer: string;
  dim: boolean;
  mark: "." | ",";
  /** The keys that are held down, and where on each the finger is: −1 to 1 from its middle to its edges, x to the right and y upwards. */
  down: ReadonlyMap<KeyName, readonly [x: number, y: number]>;
  tape: readonly string[];
  /** How much of the solar cells is covered, 0 to 1. */
  covered: number;
  /** 0 to 24. */
  hour: number;
  /** −1 to 1 each way. */
  lean: readonly [x: number, y: number];
  /** The first and the last letter of the entry with a line under them: the one the caret stands before, or those that are selected. */
  caret?: readonly [from: number, to: number] | null;
  /** How many rows the tape ever had. Without it rows are new where they differ from those before. */
  printed?: number;
}

/** How long a finger means to take to the ground, in milliseconds; with the dome in its way it is a little more, and never twice the same. */
export const FEEL = 54;
/** Who taps one key again and again has no time to wait for the dome: so many times that from one tap to the next is leisure, and so many are a hurry. */
const LEISURE = 2.7, HURRY = 1.7;
/** Nobody sees less than this of a key: of its way, and of its lean. */
const UNSEEN = 0.002, UNSEEN_LEAN = 9e-4;
/** So much of the way from the middle of a key to its edge a finger can press. */
const EDGE = 0.9;
const CAMERA: Stuff = { pace: 6.5, loss: 1 };
/** The leaves before the window: twigs, leaves, and the gaps between those far away. The shade is so soft that nobody sees the last hundredths. */
const AIR: readonly Stuff[] = [{ pace: 2.8, loss: 0.32, near: 0.006 }, { pace: 5.6, loss: 0.17, near: 0.006 }, { pace: 4.1, loss: 0.22, near: 0.006 }];
/** What a press does to them, in the measure of their pace, and where they do not go any further. */
const BREATH = 0.45, STORM = 1.2;
/** The liquid crystal follows its voltage: nine tenths of the way on in 30 ms, off in 70. */
const ON = 13, OFF = 30;
/** After the light is gone the capacitor lasts about a second; back in the light it is full at once. */
const EMPTY = 420, FULL = 25;
/** The light needs so long to go to another hour. */
const TURN = 2000;
/** A picture at rest is woken by a change that happened a little ago, and the first frame after it already shows it. */
const WAKE = 4, WAKE_DIGITS = 10;
/** After a pause, as in a hidden tab or while the card prepares a program, time goes on from where it stopped, with one picture's worth of it. */
const PAUSE = 100, RESUMES = 16;

const DOTS = SHEET_WIDTH * ROWS * SHEET_LINES;
const DIM = 0.38;

export interface Listener {
  /** A finger comes to a key, slides on it before it is down, or leaves it: the key as it is, whether a finger came, and how many milliseconds ago it was as it is. */
  key(name: KeyName, key: Key, came: boolean, ago: number): void;
  /** The printer begins a line, and how many milliseconds ago; below 0 it will. */
  line(line: Line, ago: number): void;
  /** A key, the digits or the paper are moving. That the view goes with the pointer is no work, and the light and the leaves are none. */
  works?(): void;
}

/** Where a finger presses a key, in millimetres from its middle. A fingertip is broad: its middle never presses on the very edge, and on a wall it slips to the top. */
export function landing(on: readonly [number, number], w: number, h: number): [number, number] {
  const to = (v: number, half: number, less: number, back: number): number => Math.min(back + EDGE * (half - less), Math.max(back - EDGE * (half - less), v * EDGE * half));
  return [to(on[0], w, KEY_TOP.less[0], 0), to(on[1], h, KEY_TOP.less[1], KEY_TOP.back)];
}

export class Motion {
  listener: Listener | null = null;
  /** For each of the 20 cells how far the key named there is down, and how it leans. */
  readonly keys = new Float32Array(60);
  readonly signs = new Int32Array(20);
  readonly paper: Paper;
  /** What the sheet of dots says now: how dark, and how much that changed in the last step, or on the tape what part of the blow it gets, two bytes each. */
  readonly sheet = new Uint8Array(SHEET_WIDTH * ROWS * (SHEET_LINES + TAPE_LINES) * 2);
  /** The rows of the sheet that have changed since it was last asked for: from, to. */
  dirty: [number, number] = [0, ROWS * (SHEET_LINES + TAPE_LINES)];
  lean: [number, number] = [0, 0];
  hour = 0;
  ink = 1; glare = 1; wordSize = 1;
  /** Whether digits changed in the last step. */
  digits = false;
  /** How far the air has moved the leaves, in three phases; and whether it moves them at all. */
  readonly wind: [number, number, number] = [0, 0, 0];
  air = true;
  /** How many milliseconds the last step took. */
  took = 0;
  /** Whether that was a pause: where every picture takes so long, it is none. */
  private slow = false;
  private scene: Scene | null = null;
  private readonly calm: boolean;
  private readonly down = new Map<number, { key: Key; name: KeyName; w: number; h: number; since: number }>();
  private presses = 0;
  private readonly view = [spring(), spring()] as const;
  private readonly leaves = AIR.map(() => spring());
  private readonly level = new Float32Array(DOTS); private readonly want = new Float32Array(DOTS);
  private charge = 1;
  private turn = { from: 0, to: 0, at: 1 };
  private now = 0; private awake = false; private fading = 0;  private glareTo = 1; private digitsWake = false; private typed: readonly string[] | null = null;

  constructor(options: { stub: boolean; calm: boolean }) {
    this.calm = options.calm;
    this.paper = new Paper(options);
    this.paper.listener = (line, ago) => this.listener?.line(line, ago);
    for (const name of KEYS) {
      const { column, row } = cellsOf(name), { w, h } = solid(keyRect(name));
      this.down.set(row * 5 + column, { key: new Key(w, h, LEANS.slope, LEANS.side), name, w, h, since: -Infinity });
    }
  }

  show(next: Scene, now: number): void {
    const first = !this.scene;
    if (!this.awake) { this.now = now - WAKE; this.awake = true; }
    const ago = this.since(now);
    for (const [id, k] of this.down) {
      const on = next.down.get(k.name), before = this.scene?.down.has(k.name);
      if (on) {
        const [x, y] = landing(on, k.w, k.h);
        // A key that slides under the finger lands otherwise than was foreseen. Once it is down nothing more is to be heard of that.
        if (before) { if (k.key.move(x, y) && !k.key.hit) this.listener?.key(k.name, k.key, false, ago); }
        else {
          const other = Math.sin(++this.presses * 12.9898) * 43758.5453;
          k.key.press(x, y, FEEL * (0.92 + 0.16 * (other - Math.floor(other))), Math.min(1, Math.max(0.05, ((now - k.since) / FEEL - HURRY) / (LEISURE - HURRY))));
          k.since = now;
          if (first) k.key.run(200); else this.listener?.key(k.name, k.key, true, ago);
          if (!first && !this.calm && this.air) this.leaves.forEach((s, i) => { s.speed += BREATH * AIR[i]!.pace * Math.max(0, 1 - Math.abs(s.at + s.speed / AIR[i]!.pace) / STORM); });
        }
      } else if (before) {
        // A finger that came after the last picture stays as long as it was there, however long the next picture takes.
        const stays = k.since > this.now ? Math.min(now - this.now, now - k.since + RESUMES) : ago;
        k.key.lift(stays); this.listener?.key(k.name, k.key, false, stays);
      }
      this.signs[id] = SIGNS.indexOf(k.name === "." ? next.mark : k.name);
    }
    if (first || next.lean !== this.scene!.lean) this.view.forEach((s, i) => { s.to = this.calm ? 0 : Math.min(1, Math.max(-1, next.lean[i]!)); if (first) s.at = s.to; });
    if (first) { this.hour = next.hour; this.turn = { from: next.hour, to: next.hour, at: 1 }; this.charge = 1 - next.covered; }
    else if (next.hour !== this.turn.to) {
      // The shorter way round the clock.
      const way = ((next.hour - this.hour + 36) % 24 + 24) % 24 - 12;
      this.turn = { from: next.hour - way, to: next.hour, at: 0 };
    }
    this.write(next, first);
    this.paper.show(next.tape, first, ago, next.printed);
    this.scene = next;
  }

  /** How much time has passed since everything was as it is, a pause counted as the next step will count it. */
  private since(now: number): number {
    const gap = Math.max(0, now - this.now);
    return gap <= PAUSE ? gap : this.slow ? PAUSE : RESUMES;
  }

  /** What the display shall show. */
  private write(next: Scene, first: boolean): void {
    const cells = segments(next.answer, ANSWER.cells), words = cells ? "" : next.answer, plain = new Uint8Array(DOTS), lit = next.dim ? DIM : 1;
    print([...next.entry].slice(-ENTRY.letters).join(""), plain, SHEET_WIDTH, 0);
    print(words, plain, SHEET_WIDTH, 1);
    for (let i = 0; i < DOTS; i++) this.want[i] = plain[i] ? i < SHEET_WIDTH * ROWS ? 1 : lit : 0;
    cells?.cells.forEach((bits, i) => {
      for (let k = 0; k < 8; k++) this.want[(16 + k) * SHEET_WIDTH + i] = (bits >> k) & 1 ? lit : 0;
      if (bits & (RIGHT | LEFT)) this.want[(bits & RIGHT ? 16 : 17) * SHEET_WIDTH + ARROWS + i] = lit;
    });
    if (next.caret) {
      const [from, to] = next.caret, letters = [...next.entry].length, first = Math.max(from, letters - ENTRY.letters);
      for (let x = (first - letters) * STEP + 1; x < Math.min((to + 1 - letters) * STEP, 1); x++) this.want[LINE * SHEET_WIDTH + SHEET_WIDTH + x] = 1;
    }
    if (cells?.more || next.answer.endsWith("…")) this.want[16 * SHEET_WIDTH + ANSWER.cells] = lit;
    const size = words ? Math.min(3.25, 252 / ([...words].length * STEP)) : this.wordSize;
    // Words of another size leave no ghost: their dots would stand in the wrong places.
    if (size !== this.wordSize) { this.level.fill(0, SHEET_WIDTH * ROWS, 2 * SHEET_WIDTH * ROWS); this.wordSize = size; }
    if (first || this.calm) this.level.set(this.want);
    if (first || this.want.some((v, i) => v !== this.level[i])) { this.fading = 2; this.digitsWake = !first; }
    else if (this.calm) this.fading = 2;
    // A long entry reaches into the corner where the glass shows the window.
    this.glareTo = Math.min(1, Math.max(0, (17 - [...next.entry].length) / 4));
    if (first) this.glare = this.glareTo;
  }

  /** Lets time pass until now, in milliseconds. Gives whether anything moved, or may still move. */
  step(now: number): boolean {
    if (!this.awake || !this.scene) return false;
    const ms = this.since(now), s = ms / 1000;
    this.slow = now - this.now > PAUSE;
    this.now = now; this.took = ms;
    let moving = false;

    for (const [id, { key, w, h }] of this.down) {
      key.run(ms);
      const seen = this.keys.subarray(id * 3, id * 3 + 3), depth = key.z / GROUND, { p, q } = key;
      if (key.still || Math.abs(depth - seen[0]!) > UNSEEN || Math.max(Math.abs(p - seen[1]!) * w, Math.abs(q - seen[2]!) * h) > UNSEEN_LEAN * Math.max(w, h)) seen.set([depth, p, q]);
      if (!key.still) moving = true;
    }
    let works = moving;

    for (const [i, v] of this.view.entries()) { pull(v, CAMERA, s); this.lean[i as 0 | 1] = v.at; if (!resting(v)) moving = true; }

    for (const [i, v] of this.leaves.entries()) { pull(v, AIR[i]!, s); this.wind[i as 0 | 1 | 2] = v.at; if (!resting(v)) moving = true; }

    if (this.turn.at < 1) {
      this.turn.at = this.calm ? 1 : Math.min(1, this.turn.at + ms / TURN);
      const t = this.turn.at, way = this.turn.to - this.turn.from;
      this.hour = t < 1 ? ((this.turn.from + way * t * t * (3 - 2 * t)) % 24 + 24) % 24 : this.turn.to;
      if (t < 1) moving = true;
    }

    const full = 1 - this.scene.covered;
    if (this.charge !== full) {
      this.charge = full + (this.charge - full) * Math.exp(-ms / (full < this.charge ? EMPTY : FULL));
      if (Math.abs(this.charge - full) < 0.004) this.charge = full; else moving = true;
    }
    // Liquid crystal needs a certain voltage: above it is dark, a little below it is clear.
    const v = Math.min(1, Math.max(0, (this.charge - 0.14) / 0.6));
    this.ink = v * v * (3 - 2 * v);
    if (this.glare !== this.glareTo) {
      this.glare = this.glareTo + (this.glare - this.glareTo) * Math.exp(-ms / 80);
      if (Math.abs(this.glare - this.glareTo) < 0.004) this.glare = this.glareTo; else moving = true;
    }

    if (this.fading) {
      if (this.fade(this.digitsWake ? Math.max(ms, ms ? WAKE_DIGITS : 0) : ms)) works = moving = true;
      if (ms) this.digitsWake = false;
    }
    if (!this.paper.still) { this.paper.step(ms); works = moving = true; }
    this.type();
    this.awake = moving;
    if (works) this.listener?.works?.();
    return moving;
  }

  /** Digits on their way: gives whether they have still some of it to go. */
  private fade(ms: number): boolean {
    const on = 1 - Math.exp(-ms / ON), off = 1 - Math.exp(-ms / OFF);
    let left = false;
    this.digits = false;
    for (let i = 0; i < DOTS; i++) {
      const was = this.level[i]!, to = this.want[i]!;
      let now = was;
      if (was !== to) {
        now += (to - was) * (to > was ? on : off);
        if (Math.abs(to - now) < 0.006) now = to; else left = true;
        this.level[i] = now;
      }
      const dark = Math.round(now * 255);
      if (dark !== this.sheet[i * 2]) this.digits = true;
      this.sheet[i * 2 + 1] = Math.abs(dark - this.sheet[i * 2]!);
      this.sheet[i * 2] = dark;
    }
    this.soil(0, ROWS * SHEET_LINES);
    // One more round, so that nothing is marked as changed any longer.
    this.fading = left || this.digits ? 2 : 0;
    return this.fading > 0;
  }

  /** The tape's dots, when its lines are others. */
  private type(): void {
    const { paper } = this;
    if (paper.lines === this.typed) return;
    this.typed = paper.lines;
    const plain = new Uint8Array(SHEET_WIDTH * ROWS * TAPE_LINES);
    paper.set(plain, SHEET_WIDTH, 0);
    const blow = blows(plain, SHEET_WIDTH);
    plain.forEach((v, i) => { this.sheet[(DOTS + i) * 2] = v; this.sheet[(DOTS + i) * 2 + 1] = blow[i]!; });
    this.soil(ROWS * SHEET_LINES, ROWS * (SHEET_LINES + Math.max(1, paper.lines.length)));
  }

  /** The sheet has changed from one row to another, or is not known at all any more. */
  soil(from = 0, to = ROWS * (SHEET_LINES + TAPE_LINES)): void { this.dirty = [Math.min(this.dirty[0], from), Math.max(this.dirty[1], to)]; }
}
