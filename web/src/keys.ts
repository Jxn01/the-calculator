// What each key types, tapped or held.
import type { Entry } from "./entry.ts";
import { MARK } from "./reply.ts";

export type Key = "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "." | "+" | "−" | "×" | "÷";

export const KEYS: Record<Key, { tap: string; hold?: string }> = {
  "0": { tap: "0", hold: "°" },
  "1": { tap: "1", hold: "!" },
  "2": { tap: "2", hold: "²" },
  "3": { tap: "3", hold: "π" },
  "4": { tap: "4", hold: "e" },
  "5": { tap: "5", hold: "|" },
  "6": { tap: "6", hold: "ln(" },
  "7": { tap: "7", hold: "sin(" },
  "8": { tap: "8", hold: "cos(" },
  "9": { tap: "9", hold: "tan(" },
  ".": { tap: ".", hold: "(" },
  "+": { tap: "+", hold: "%" },
  "−": { tap: "−", hold: " mod " },
  "×": { tap: "×", hold: "^" },
  "÷": { tap: "÷", hold: "√" },
};

/** The words that something must follow, so that a bracket after them opens. Without accents, since they are read without them too. */
export const OPENERS = new Set(
  `
  abs acos acosh acot acsc also arccos arccosh arccot arccotg arccsc arcctg arch arcosh arcsec arcsin arcsinh arctan arctanh arctg arsh arsinh
  artanh arth asec asin asinh atan atanh binom binomial binomialis bizonyitsd cbrt ceil ceiling ch cos cosec cosh cot cotg coth csc csch ctg
  cth derivald derivalt derivative det determinans determinant differentiate egeszresz egyszerusitsd erf exp expand factor faktorizald fejtsd
  felso floor gamma gcd gyok hatarertek integral integrald integrate kerekites kerekitsd kobgyok lcm lg lim limit lkkt ln lnko log max min mod
  ncr negyzetgyok npr of oldd osszeg prim prime product prove root round sec sech sgn sh sign simplify sin sinh solve sqrt sum szignum szorzat
  szumma tan tanh tg th zeta
  `.match(/\w+/g),
);
/** The letters a text ends in. `π` is a sign and no letter. The search starts only where a run begins, which keeps long ones quick. */
const LETTERS = /(?<!(?!π)\p{L})(?:(?!π)\p{L})+$/u;

/** What a key puts into this entry. */
export function typed(key: Key, held: boolean, entry: Entry): string {
  if (key !== ".") {
    const text = (held && KEYS[key].hold) || KEYS[key].tap;
    // "2e+3" in one piece is read as a power of ten.
    if (text === "+" && /\de$/i.test(entry.before)) return " + ";
    // Letters in a row are read as one word.
    return /^[a-z]/.test(text) && LETTERS.test(entry.before) ? ` ${text}` : text;
  }
  if (held) return bracket(entry.before);
  // A comma is a decimal mark only between two digits, so a leading one needs its zero.
  return (/\d$/.test(entry.before) ? "" : "0") + MARK[entry.locale];
}

const CLOSING = new Map([["(", ")"], ["[", "]"], ["{", "}"]]);

/** When a bracket is open and a value stands before the caret, what closes that bracket fits. */
function bracket(before: string): string {
  /** What closes the brackets that are open, the innermost last. */
  const open: string[] = [];
  let bars = 0;
  for (const c of before) {
    const closing = CLOSING.get(c);
    if (closing) open.push(closing);
    else if (c === open.at(-1)) open.pop();
    else if (c === "|") bars++;
  }
  const end = before.trimEnd();
  const word = LETTERS.exec(end)?.[0].toLowerCase().normalize("NFD").replace(/\p{M}/gu, "");
  // The number in `log_2` and `log₂` is the base, and the argument is still to come.
  let value = /[\p{N}π)\]}!%°]$/u.test(end) && !/(?:_\d*|[₀-₉])$/.test(end);
  if (word) value = !OPENERS.has(word);
  else if (end.endsWith("|")) value = bars % 2 === 0;
  return (value && open.at(-1)) || "(";
}

export const HOLD_MS = 400;
/** A page that hears of the time this much too late, in milliseconds, has stood still. Then it waits so long for a lift that is on its way: it comes with the next frame. */
const LATE = 30, WAITS = 20;

/**
 * Tells a hold from a tap. A key types the moment it goes down, as on a real calculator. If it is still down after a while, its deeper relative takes the
 * place of what it typed. What counts is the time between the events themselves: when a busy page hears of them, a timer may have been quicker than the finger.
 */
export class Press {
  readonly #type: () => (held: boolean) => void;
  readonly #now: () => number;
  /** Changes what the key has typed, as long as it is down. */
  #turn: ((held: boolean) => void) | null = null;
  #held = false;
  #landed = 0;
  #timer: ReturnType<typeof setTimeout> | undefined;

  /** `type` types the key, and gives what puts its deeper relative in the place of that, and what it typed in the place of its relative. */
  constructor(type: () => (held: boolean) => void, now = () => performance.now()) {
    this.#type = type;
    this.#now = now;
  }

  /** The finger landed, at this time. Where a browser knows none, it is the time it is heard of. */
  down(at: number): void {
    at ||= this.#now();
    this.up(at);
    this.#turn = this.#type();
    this.#held = false;
    this.#landed = at;
    const due = this.#now() + HOLD_MS, hold = (): void => this.#hold(true);
    this.#timer = setTimeout(() => { if (this.#now() < due + LATE) hold(); else this.#timer = setTimeout(hold, WAITS); }, HOLD_MS);
  }

  /** The finger lifted, or slid off, at this time. What the key typed stays. */
  up(at: number): void {
    at ||= this.#now();
    clearTimeout(this.#timer);
    this.#hold(at - this.#landed >= HOLD_MS);
    this.#turn = null;
  }

  #hold(held: boolean): void {
    if (held !== this.#held) this.#turn?.(held);
    this.#held = held;
  }
}

/** Whether a finger that moved this many pixels meant "to the left". */
export function swipedLeft(dx: number, dy: number): boolean {
  return dx <= -30 && Math.abs(dy) <= -dx / 2;
}
