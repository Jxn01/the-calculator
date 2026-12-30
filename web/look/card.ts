// A window and a graphics card that are not there. Their clock is wound by hand, the card's driver compiles aside and answers nobody at the end of each
// program, and the card can be taken away and given back at any moment. What must never be asked of a card is noted.
import assert from "node:assert/strict";
import type { Context } from "node:test";
import { FIRST } from "../src/picture/first.ts";
import { SHOW, SWAY } from "../src/picture/filter.ts";
import { MERGE, SAMPLE } from "../src/picture/history.ts";
import { SHADE } from "../src/picture/leaves.ts";

/** What a driver was seen to need for each program, in milliseconds: aside, and then for its end, during which it answers nobody and no picture is shown. */
const NEEDS: Record<string, readonly [name: string, aside: number, silent: number]> = {
  [FIRST]: ["first", 50, 50], [SHADE]: ["shade", 50, 50], [SHOW]: ["film", 50, 50], [SAMPLE]: ["sample", 1000, 380], [MERGE]: ["merge", 700, 300], [SWAY]: ["sway", 50, 50],
};
/** Out of the browser's cache a program is there at once, but some drivers finish it only when it draws, and are as silent then. */
export const KEPT = 400;
/** Between two frames of the screen, in milliseconds: a whole number, for a frame that is rounded down to the one before it never ends. */
export const BEAT = 16;

/** A program: when it was handed over and when it was done, and to which card, for each time that it was given back is another. */
export interface Made { name: string; from: number; to: number; card: number }
/** What a card is called, how long it draws a program, in milliseconds, and whether it has pictures for more light than a screen can show, and a clock. */
export interface Kind { name?: string; pass?: number; light?: boolean; clock?: boolean }
const CLOCK = "EXT_disjoint_timer_query_webgl2", LIGHT = "EXT_color_buffer_float";
interface Waiting { id: number; at: number; go: () => void; frame: boolean }

export class Card {
  now = 0;
  /** Whether the window is behind others: no frames, and timers once a second. */
  hidden = false;
  /** Every program, in the order in which they were handed over. */
  readonly made: Made[] = [];
  /** When the driver answered nobody. */
  readonly silent: [from: number, to: number][] = [];
  /** Questions that made the page stand still until a program was done. */
  readonly forced: string[] = [];
  /** Calls with things that belong to a card which is gone, and for what this one can do but was not asked to: a card that is given back knows nothing of what the one before was asked. */
  readonly dead: string[] = [];
  /** Kinds of textures that were filled. */
  readonly filled: string[] = [];
  /** What was drawn, and on which card. */
  readonly drawn: { name: string; card: number }[] = [];
  /** How many frames of the screen the page asked for. */
  frames = 0;
  /** Which card it is, and whether it is gone at the moment. */
  card = 0; lost = false;
  /** How often somebody began to wait for a timer, and what happens then. */
  waits = 0; waited: (waits: number) => void = () => undefined;
  readonly canvas: HTMLCanvasElement;
  readonly gl: WebGL2RenderingContext;
  private readonly how: { parallel: boolean; kept: boolean; quick: number; refused: string; closes: boolean; cards: readonly Kind[] };
  private waiting: Waiting[] = [];
  private ids = 0; private over = 0; private used: object = {};
  /** To which card a thing belongs. */
  private readonly of = new WeakMap<object, number>();
  private readonly texts = new WeakMap<object, string>();
  private readonly programs = new WeakMap<object, Made>();
  /** Those of which the page was told that they are done, and those that will be finished only when they draw. */
  private readonly told = new WeakSet<object>(); private readonly cold = new WeakSet<object>();
  /** What this card was asked to be able to do. */
  private can = new Set<string>();
  /** What it is being timed for, and what it took: that is known two frames later. */
  private timing: object | null = null;
  private readonly times = new WeakMap<object, { ms: number; at: number }>();

  /**
   * A driver can work aside or not, find its programs in the browser's cache, be so many times as quick, and refuse a program. A browser may have no way
   * to give a card back. Cards: the first, and each that comes after a loss; the last one stands for all that follow.
   */
  constructor(t: Context, { parallel = true, kept = false, quick = 1, refused = "", closes = true, cards = [{}] as readonly Kind[] } = {}) {
    this.how = { parallel, kept, quick, refused, closes, cards };
    this.gl = new Proxy({}, { get: (_, name) => typeof name !== "string" ? undefined : name === "canvas" ? this.canvas : /^[A-Z]/.test(name) ? name : (...given: unknown[]) => this.call(name, given) }) as WebGL2RenderingContext;
    this.canvas = Object.assign(new EventTarget(), { width: 300, height: 150, getContext: () => this.gl }) as unknown as HTMLCanvasElement;
    t.mock.method(performance, "now", () => this.now);
    t.mock.method(globalThis, "setTimeout", (go: () => void, ms = 0) => {
      const at = this.now + Math.max(4, ms), id = this.later(this.hidden ? Math.ceil(at / 1000) * 1000 : at, go);
      this.waited(++this.waits);
      return id;
    });
    const card = this;
    // The pictures of the surfaces are there as soon as they are asked for. Whoever wants other files as well takes this one's place.
    t.mock.method(globalThis, "fetch", () => Promise.resolve({ ok: true, blob: () => Promise.resolve({}) }));
    Object.assign(globalThis, {
      createImageBitmap: () => Promise.resolve({ close: () => undefined }),
      document: { get hidden() { return card.hidden; } },
      requestAnimationFrame: (go: (now: number) => void) => ++this.frames && this.later((Math.floor(this.now / BEAT) + 1) * BEAT, () => { go(this.now); }, true),
      cancelAnimationFrame: (id: number) => { this.waiting = this.waiting.filter((w) => w.id !== id); },
    });
  }

  private get kind(): Kind { return this.how.cards[Math.min(this.card, this.how.cards.length - 1)]!; }

  private later(at: number, go: () => void, frame = false): number {
    this.waiting.push({ id: ++this.ids, at, go, frame });
    return this.ids;
  }
  /** Something happens at a moment, whoever waits for what. */
  at(moment: number, go: () => void): void { this.later(moment, go); }

  private thing(): object {
    const made = {};
    this.of.set(made, this.lost ? -1 : this.card);
    return made;
  }

  /** A question that is answered only when the program is done. */
  private force(program: object, name: string): void {
    const made = this.programs.get(program);
    if (!made) return;
    if (this.how.parallel && !this.told.has(program)) this.forced.push(`${name} of ${made.name}`);
    this.now = Math.max(this.now, made.to);
  }

  private call(name: string, given: unknown[]): unknown {
    if (name === "isContextLost") return this.lost;
    const [one, two] = given as [object, unknown];
    const asked = name === "getProgramParameter" && two === "done";
    if (this.lost) return asked ? true : /^(create|fence)/.test(name) ? this.thing() : null;
    if (given.some((g) => typeof g === "object" && g && this.of.has(g) && this.of.get(g) !== this.card)) { this.dead.push(name); return null; }
    switch (name) {
      case "getExtension": {
        const { light = true, clock = true } = this.kind, all: Record<string, object | false> = {
          KHR_parallel_shader_compile: this.how.parallel && { COMPLETION_STATUS_KHR: "done" }, WEBGL_lose_context: this.how.closes && { loseContext: () => { this.lose(); } },
          [LIGHT]: light && {}, [CLOCK]: clock && { TIME_ELAPSED_EXT: "elapsed", GPU_DISJOINT_EXT: "disjoint" },
        };
        this.can.add(one as unknown as string);
        return all[one as unknown as string] || null;
      }
      case "getParameter": return one as unknown === "RENDERER" ? this.kind.name ?? "a card" : one as unknown !== "disjoint" && 4096;
      case "texImage2D": this.filled.push(given[2] as string); return null;
      case "texStorage2D": if (given[2] === "RGBA16F" && !this.can.has(LIGHT)) this.dead.push(name); return null;
      case "beginQuery": if (this.can.has(CLOCK)) this.times.set(this.timing = two as object, { ms: 0, at: Infinity }); else this.dead.push(name); return null;
      case "endQuery": if (this.timing) this.times.get(this.timing)!.at = this.now + 2 * BEAT; this.timing = null; return null;
      case "getQueryParameter": { const time = this.times.get(one); return two === "QUERY_RESULT" ? time!.ms * 1e6 : !!time && this.now >= time.at; }
      case "shaderSource": this.texts.set(one, two as string); return null;
      case "attachShader": this.texts.set(one, this.texts.get(two as object)!); return null;
      case "linkProgram": {
        const [program, ...needs] = NEEDS[this.texts.get(one)!]!, [aside, end] = this.how.kept ? [1, 0] : needs.map((ms) => ms / this.how.quick) as [number, number], from = Math.max(this.now + aside, this.over);
        if (this.how.kept && /sample|merge/.test(program)) this.cold.add(one);
        this.over = from + end;
        this.silent.push([from, this.over]);
        const made = { name: program, from: this.now, to: this.over, card: this.card };
        this.programs.set(one, made);
        this.made.push(made);
        return null;
      }
      case "getProgramParameter":
        if (asked) { const done = this.now >= this.programs.get(one)!.to; if (done) this.told.add(one); return done; }
        this.force(one, name);
        return two === "ACTIVE_UNIFORMS" ? 1 : this.programs.get(one)!.name !== this.how.refused;
      case "getActiveUniform": this.force(one, name); return { name: "size" };
      case "getUniformLocation": this.force(one, name); return this.thing();
      case "getProgramInfoLog": this.force(one, name); return `${this.programs.get(one)!.name} is refused`;
      case "getAttachedShaders": return [];
      case "useProgram": this.force(one, name); this.used = one; return null;
      case "drawArrays":
        this.force(this.used, name);
        this.drawn.push({ name: this.programs.get(this.used)!.name, card: this.card });
        if (this.timing) this.times.get(this.timing)!.ms += this.kind.pass ?? 0.1;
        if (this.cold.delete(this.used)) { this.over = Math.max(this.now, this.over) + KEPT; this.silent.push([this.over - KEPT, this.over]); }
        return null;
      case "getSyncParameter": return this.now < this.over && this.silent.some(([from, to]) => this.now >= from && this.now < to) ? "UNSIGNALED" : "SIGNALED";
      default: return /^(create|fence)/.test(name) ? this.thing() : null;
    }
  }

  /** Takes the card away. The page is told at once, and may get another after so many milliseconds. */
  lose(back = Infinity): void {
    if (this.lost) return;
    this.lost = true;
    this.over = this.now;
    this.at(this.now, () => {
      this.canvas.dispatchEvent(new Event("webglcontextlost"));
      if (back < Infinity) this.at(this.now + back, () => { this.lost = false; this.card++; this.can.clear(); this.timing = null; this.canvas.dispatchEvent(new Event("webglcontextrestored")); });
    });
  }

  /** Lets the time run until something is so, or until nobody waits for anything any more. */
  async run(until: () => boolean = () => false, most = 60_000): Promise<void> {
    for (;;) {
      for (let i = 0; i < 40; i++) await null;  // all that can go on without the clock
      if (until()) return;
      this.waiting.sort((a, b) => a.at - b.at);
      const i = this.waiting.findIndex((w) => !(w.frame && this.hidden)), [next] = i < 0 ? [] : this.waiting.splice(i, 1);
      if (!next) return;
      assert.ok(next.at < most, "it goes on for ever");
      this.now = Math.max(this.now, next.at);
      // While the driver answers nobody there is no frame.
      if (next.frame && this.now < this.over && this.silent.some(([from, to]) => this.now >= from && this.now < to)) this.waiting.push({ ...next, at: this.over });
      else next.go();
    }
  }

  /** How long each silence was. Those that follow each other within a frame are one. */
  silences(): [from: number, to: number][] {
    const all: [from: number, to: number][] = [];
    for (const [a, b] of this.silent.sort((x, y) => x[0] - y[0])) { const last = all.at(-1); if (last && a - last[1] < 17) last[1] = Math.max(last[1], b); else all.push([a, b]); }
    return all;
  }
}
