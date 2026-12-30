// The entry being typed, its caret, and the entries before it.
import { type Locale, MARK, type Reply } from "./reply.ts";

/** In characters. A longer link is not made, and not followed. */
const LONGEST_LINK = 2000;
/** In digits. A longer answer goes on as its source. */
const LONGEST_ANSWER = 30;

/** What takes the answer as its left side when it is typed after "=". A space may be the start of one. */
const OPERATOR = /^\s*(?:[-+−–*×·/÷:^!%°=≠<≤>≥⁰¹²³⁴-⁹⁻]|mod(?!\p{L})|x\s*\d|$)/iu;
/** Those of them that bind tighter than a leading minus. `*` may be the first half of `**`, a power. */
const TIGHT = /^\s*(?:[*^!%°⁰¹²³⁴-⁹⁻]|$)/u;

export class Entry {
  readonly locale: Locale;
  #text = "";
  #start = 0;
  #end = 0;
  /** The text in link notation, once the engine has said it. */
  #link: string | null = null;
  /** The reply to go on from: there is one only between "=" and the next change. */
  #answer: Reply | null = null;
  /** The same after a lone "x" typed right after "=": a digit next makes it a times sign, and anything else a letter. */
  #times: Reply | null = null;
  #past: string[] = [];
  /** Where in the past the text is from; its length stands for the text being typed. */
  #at = 0;
  /** What was being typed when the walk through the past began. */
  #draft: string | null = null;

  constructor(locale: Locale) {
    this.locale = locale;
  }

  get text(): string {
    return this.#text;
  }
  get start(): number {
    return this.#start;
  }
  get end(): number {
    return this.#end;
  }

  /** Whether "=" was pressed and nothing has changed since. */
  get finished(): boolean {
    return this.#answer !== null;
  }

  /**
   * What to ask the engine. A "=" typed at the end is no part of it: as long as nothing follows, it only says that the entry is finished.
   * In `<=` and its kind it is part of a sign.
   */
  get question(): string {
    const text = this.#text.trimEnd();
    if (!text.endsWith("=")) return this.#text;
    const before = text.slice(0, -1).trimEnd();
    return before && !/[<>!=:~]$/.test(before) ? before : this.#text;
  }

  /** The text the next key follows: none after "=", where a key starts afresh. */
  get before(): string {
    return this.#answer ? "" : this.#text.slice(0, this.#start);
  }

  /** Moves the caret, or selects. */
  select(start: number, end: number): void {
    const inside = (at: number) => Math.min(Math.max(at, 0), this.#text.length);
    const [from, to] = [inside(Math.min(start, end)), inside(Math.max(start, end))];
    if (from === this.#start && to === this.#end) return;
    this.#start = from;
    this.#end = to;
    this.#answer = this.#times = null;
  }

  /** What stands before this when it is typed now, if that is not what is there: after "=" nothing, or the answer to go on from. `null` when it goes where the caret is. */
  ahead(typed: string): string | null {
    if (!typed) return null;
    if (this.#answer) return OPERATOR.test(typed) ? operand(this.#answer, typed, this.locale) : "";
    return this.#times && /^\d/.test(typed) ? operand(this.#times, "×", this.locale) + this.#text : null;
  }

  insert(typed: string): void {
    // Line breaks and other control characters would not survive a text field. They part two numbers, and so do two spaces: one may group the digits of a number.
    const text = typed.replace(/^\p{Cc}+|\p{Cc}+$/gu, "").replace(/\p{Cc}+/gu, "  ");
    if (!text) return;
    const ahead = this.ahead(text), head = ahead ?? this.before;
    this.edit(head + text + (ahead === null ? this.#text.slice(this.#end) : ""), head.length + text.length);
  }

  /** The entry is this now, as the text field has it after something was typed or pasted, a word deleted, or a letter put right by a phone. */
  edit(text: string, caret: number): void {
    // The same text after "=" has been typed anew.
    if (text === this.#text && !this.#answer) return this.select(caret, caret);
    const answer = /^x$/i.test(text) ? this.#answer : null;
    this.#write(text, caret);
    this.#times = answer;
  }

  /** Removes the selection, or one character before the caret. */
  remove(): void {
    const pair = (this.#text.codePointAt(this.#start - 2) ?? 0) > 0xffff;
    const from = this.#start < this.#end ? this.#start : Math.max(this.#start - (pair ? 2 : 1), 0);
    this.#write(this.#text.slice(0, from) + this.#text.slice(this.#end), from);
  }

  clear(): void {
    this.#write("");
  }

  /** Keeps everything as it is now. What comes back brings it back, as long as nothing was finished in between. */
  save(): () => void {
    const [text, start, end, link, answer, times, at, draft] = [
      this.#text, this.#start, this.#end, this.#link, this.#answer, this.#times, this.#at, this.#draft,
    ];
    return () => {
      [this.#text, this.#start, this.#end, this.#link, this.#answer, this.#times, this.#at, this.#draft] = [
        text, start, end, link, answer, times, at, draft,
      ];
    };
  }

  /**
   * Takes note of a reply to the text as it stands. Call it with every one.
   * After "=" it becomes the answer to go on from, and the text may be rewritten as `commit` does.
   */
  understood(reply: Reply): void {
    if (reply.link) this.#link = reply.link;
    if (this.#answer) this.commit(reply);
  }

  /**
   * "=": the entry is finished, and the next key starts afresh or goes on from the answer. Call it once, with the last reply to this very text.
   * It rewrites the text the way it was understood, without the air the engine puts around the signs: `128×7` stays where it is. That is the same entry and no reason to ask again: a new question would start a heavy job over.
   */
  commit(reply: Reply): void {
    if (this.#answer) {
      // A better reply to the same entry: what was filed for it is replaced.
      this.#past.pop();
      this.#answer = null;
    }
    if (reply.kind === "unfinished" || !reply.entry.trim()) return;
    const text = tight(reply.entry);
    this.#write(text);
    this.#link = reply.link || null;
    this.#answer = reply;
    if (this.#past.at(-1) !== text) this.#past.push(text);
    this.#at = this.#past.length - 1;
  }

  /** Steps to an older (-1) or newer (1) entry; after the newest comes the one that was being typed. */
  recall(step: -1 | 1): void {
    const at = this.#at + step;
    const text = at === this.#past.length ? this.#draft : this.#past[at];
    if (text == null) return;
    const draft = this.#at === this.#past.length ? this.#text : this.#draft;
    this.#write(text);
    this.#at = at;
    this.#draft = draft;
  }

  /** The part of the address that carries this entry: empty when there is nothing to carry or too much, `null` until the engine has read the entry. */
  toLink(): string | null {
    if (!this.#text.trim()) return "";
    if (this.#link === null) return null;
    if (this.#link.length > LONGEST_LINK) return "";
    return `#${encodeURI(this.#link.replace(/\p{Cs}/gu, "\ufffd")).replaceAll("%5E", "^")}`;
  }

  static fromLink(hash: string, locale: Locale): Entry | null {
    const text = hash.replace(/^#/, "").replace(/(?:%[0-9a-f]{2})+/gi, decode);
    if (!text.trim() || text.length > LONGEST_LINK) return null;
    const entry = new Entry(locale);
    entry.insert(text);
    return entry;
  }

  #write(text: string, caret = text.length): void {
    this.#text = text;
    this.#start = this.#end = caret;
    this.#link = this.#answer = this.#times = this.#draft = null;
    this.#at = this.#past.length;
  }
}

/** Without the air around the signs. */
export const tight = (text: string): string => text.replace(/ ([-+−×÷=<>≤≥≠]) /g, "$1");

/** What an operator typed after "=" goes on with. */
function operand(reply: Reply, operator: string, locale: Locale): string {
  const { sign = "", int = "", frac = "" } = reply;
  const whole = reply.kind === "number" && !reply.more && !reply.huge && !reply.e;
  if (!whole || int.length + frac.length > LONGEST_ANSWER) return `(${tight(reply.entry)})`;
  const answer = sign + int + (frac && MARK[locale] + frac);
  return sign && TIGHT.test(operator) ? `(${answer})` : answer;
}

/** Percent signs that encode nothing stay as they are, so a link can be written by hand. */
function decode(encoded: string): string {
  try {
    return decodeURIComponent(encoded);
  } catch {
    return encoded;
  }
}
