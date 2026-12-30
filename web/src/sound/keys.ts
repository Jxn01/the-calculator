// How a key sounds: one of the presses that somebody once recorded, as hard as this one is.
import { KEYS, keyRect, type KeyName } from "../picture/layout.ts";
import { gainTo, type Takes } from "./takes.ts";

/** Of each press where it begins, its loudest moment and its end, when the key lands and when it comes back. From dull to bright. */
export interface KeyTakes { keys: readonly (readonly [number, number, number, number, number, number])[] }
/** One of them, for one press, and how fast it is played. */
export interface Take { which: number; pace: number }
/** Lead: so many samples before its loudest moment it begins. */
export interface Clip { data: Float32Array<ArrayBuffer>; lead: number }

/** How loud a usual press is, on the scale of the recordings. */
export const LOUD = 2;
/** The speeds with which a key usually lands and comes back, in metres a second. A faster one is louder, but by much less than it is faster. */
const USUAL = [0.07, 0.05] as const, LOUDER = 0.4;
/** Every key has so many takes that are its own, all of about the same colour; neighbours in colour share some. The last ones anybody heard wait their turn. */
const OWN = 5, WAIT = 2;
/** A large key is played a little slower, and none twice at quite the same pace. */
const DEEPER = 0.15, UNEVEN = 0.012;

const areaOf = (name: KeyName): number => { const r = keyRect(name); return r.width * r.height; };
const SMALL = Math.min(...KEYS.map(areaOf));
/** The keys from dull to bright: the large ones first, and the others so that keys side by side differ. */
const COLOURS = KEYS.map((name, i) => ({ name, at: areaOf(name) > 1.5 * SMALL ? i / 100 : 1 + (i * 7) % KEYS.length })).sort((a, b) => a.at - b.at).map((k) => k.name);

export class Keys {
  private readonly heard: number[] = [];
  private readonly takes: Takes<KeyTakes>; private readonly chance: () => number; private readonly gain: number;

  constructor(takes: Takes<KeyTakes>, chance: () => number = Math.random) { this.takes = takes; this.chance = chance; this.gain = gainTo(LOUD, takes.about); }

  /** The takes that are a key's own. */
  own(name: KeyName): number[] {
    const count = this.takes.about.keys.length, own = Math.min(OWN, count);
    const first = Math.round(COLOURS.indexOf(name) / (COLOURS.length - 1) * (count - own));
    return Array.from({ length: own }, (_, i) => first + i);
  }

  /** Chooses for a new press: a hard one tends to the brighter takes. */
  take(name: KeyName, speed: number): Take {
    const free = this.own(name).filter((i) => !this.heard.includes(i));
    const at = 0.5 + 0.3 * Math.log2(speed / USUAL[0]) + this.chance() - 0.5, which = free[Math.min(free.length - 1, Math.max(0, Math.floor(at * free.length)))]!;
    this.heard.push(which);
    if (this.heard.length > WAIT) this.heard.shift();
    return { which, pace: (areaOf(name) / SMALL) ** -DEEPER * (1 + UNEVEN * (2 * this.chance() - 1)) };
  }

  /** The key lands (0) or comes back (1) with a speed. */
  clip({ which, pace }: Take, part: 0 | 1, speed: number): Clip {
    const [from, peak, to] = this.takes.about.keys[which]!.slice(part * 3) as [number, number, number], { data } = this.takes;
    const out = new Float32Array(Math.floor((to - from) / pace)), loud = this.gain * (speed / USUAL[part]) ** LOUDER;
    for (let i = 0; i < out.length; i++) {
      // Between four samples, so that a slower pace takes nothing of the bright part.
      const at = from + i * pace, k = Math.floor(at), t = at - k, a = data[k - 1]!, b = data[k]!, c = data[k + 1]!, d = data[k + 2] ?? 0;
      out[i] = loud * (b + t / 2 * (c - a + t * (2 * a - 5 * b + 4 * c - d + t * (3 * (b - c) + d - a))));
    }
    return { data: out, lead: (peak - from) / pace };
  }
}
