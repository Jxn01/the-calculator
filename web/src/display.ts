// What stands on the two lines of the display and on the tape, as text. Nothing here knows how it is drawn.
import { tight } from "./entry.ts";
import { ANSWER, ENTRY, TAPE } from "./picture/layout.ts";
import { type Locale, MARK, type Reply } from "./reply.ts";
import { say } from "./voice.ts";

/** How many letters of dots fit in a line, and how many digits of segments. */
export const LETTERS = ENTRY.letters;
export const CELLS = ANSWER.cells;
/** The arrows that stand in a cell of the answer where digits are out of sight. */
export const BEFORE = "◂", AFTER = "▸";
/** Rows of the tape for one entry, and for one answer. */
const ROWS = 7;
/** A power of ten that leaves less room than this for the digits goes along with them. */
const ROOM = 6;

/** Signs that a keyboard has beside those of the keys. Each is one letter, so the caret stays where it is. */
const LOOKS: Record<string, string> = { "-": "−", "–": "−", "·": "×", "•": "×" };
const FRACTION = /^−?\d+\/\d+$/;

/** The part of the entry that is in sight. */
export interface EntryLine {
  text: string;
  /** The first and the last letter in it that is selected, or twice the one the caret stands before. Nothing when it stands at the end. */
  mark: readonly [from: number, to: number] | null;
  /** The letter of the entry it begins with. Given back the next time, it moves no further than it must. */
  first: number;
}

export function entryLine(entry: string, start: number, end: number, first: number): EntryLine {
  const letters = [...entry], from = [...entry.slice(0, start)].length, at = from + [...entry.slice(start, end)].length;
  const last = Math.max(letters.length - LETTERS, 0);
  // Three dots stand for what is out of sight on either side, and the caret is never under them.
  if (at === letters.length) first = last;
  else first = Math.min(Math.max(at - LETTERS + 2, Math.min(first, at - 1), 0), last);
  const text = part(letters, first, LETTERS).map((letter, i) => LOOKS[letter] ?? (letter === "*" && letters[first + i - 1] !== "*" && letters[first + i + 1] !== "*" ? "×" : letter));
  const mark = start < end ? [Math.max(from - first, 0), at - first - 1] as const : at < letters.length ? [at - first, at - first] as const : null;
  return { text: text.join(""), mark, first };
}

/** The part of the answer that is in sight. */
export interface AnswerLine {
  text: string;
  /** The place it begins with, and the last one it can begin with by now. */
  at: number;
  most: number;
}

/** Nothing to show is a zero, as on every calculator. A number is written so that its digits can be drawn along from a place on. */
export function answerLine(reply: Reply | null, exact: boolean, at: number, locale: Locale): AnswerLine {
  if (!reply) return along("0", "", false, at);
  if (reply.kind !== "number") return along(say(reply.kind, locale) ?? "", "", false, at);
  if (exact && reply.exact) return along([...reply.exact].length > LETTERS ? tight(reply.exact) : reply.exact, "", false, at);
  if (reply.huge || reply.e) {
    const { head, tail, more } = parts(reply, locale);
    return along(head, tail, more, at);
  }

  // Digits stand in cells of their own, and the mark in that of the digit before it. There may be a million, so only those in sight are touched.
  const { sign = "", int = "", frac = "", more = false } = reply, whole = sign + int, cells = whole.length + frac.length;
  const most = Math.max(cells - CELLS, 0);
  at = Math.min(Math.max(at, 0), most);
  const to = at + CELLS, mark = frac && at < whole.length && to >= whole.length ? MARK[locale] : "";
  // The beginning of a number must not look like the whole of a smaller one: where digits before the mark follow, or any went before, an arrow takes the cell.
  const left = at > 0 ? 1 : 0, right = to < whole.length ? 1 : 0;
  const text = whole.slice(at + left, to - right) + mark + frac.slice(Math.max(at + left - whole.length, 0), Math.max(to - whole.length, 0));
  return { text: (left ? BEFORE : "") + text + (right ? AFTER : more || to < cells ? "…" : ""), at, most };
}

/** Letters of dots that go along, before a tail that stays. */
function along(head: string, tail: string, more: boolean, at: number): AnswerLine {
  if (tail.length > LETTERS - ROOM) [head, tail] = [head + tail, ""];
  const letters = [...head], room = LETTERS - tail.length;
  const most = Math.max(letters.length - room + (more ? 1 : 0), 0);
  at = Math.min(Math.max(at, 0), most);
  if (more) letters.push("…");
  return { text: part(letters, at, room).join("") + tail, at, most };
}

/** So many letters from one on. Three dots take the place of the outermost where others are out of sight. */
function part(letters: string[], from: number, count: number): string[] {
  const seen = letters.slice(from, from + count);
  if (from > 0 && seen.length) seen[0] = "…";
  if (from + count < letters.length) seen[count - 1] = "…";
  return seen;
}

/** A number as text: its digits, and the power of ten after them. */
function parts(reply: Reply, locale: Locale): { head: string; tail: string; more: boolean } {
  const { sign = "", int = "", frac = "", more = false, e = 0, huge } = reply, mark = MARK[locale];
  if (!huge) return { head: sign + int + (frac && mark + frac), tail: e ? `×10^${String(e).replace("-", "−")}` : "", more };
  const { count, first, last } = huge;
  if (!count || !first) return { head: `${sign}…${last}`, tail: "", more };
  // All of its digits with the mark after the first: so its power of ten is one less than their number.
  return { head: `${sign}${first[0]}${mark}${first.slice(1)}…${last}`, tail: `×10^${BigInt(count) - 1n}`, more };
}

/** What the tape prints for an entry. */
export const entryRows = (entry: string): string[] => rows(tight(entry));

/** What the tape prints for an answer, in the form in which it stands on the display. */
export function answerRows(reply: Reply, exact: boolean, locale: Locale): string[] {
  if (reply.kind !== "number") return rows(say(reply.kind, locale) ?? "");
  if (exact && reply.exact) return rows(tight(reply.exact));
  const { sign = "", int = "", huge } = reply, { head, tail, more } = parts(reply, locale);
  if (huge?.count && huge.first) {
    return [`${sign}${huge.first}…`, `…${huge.last}`, ...rows(`${grouped(huge.count, locale)} ${locale === "hu" ? "számjegy" : "digits"}`)];
  }
  // The digits of a fraction only repeat themselves.
  if (more) return rows(head, `…${tail}`, FRACTION.test(reply.exact ?? "") ? 1 : ROWS);
  const neat = sign + grouped(int, locale) + head.slice(sign.length + int.length) + tail;
  return rows(neat.length > TAPE.letters ? head + tail : neat);
}

/** A text cut into rows. An end is given where the text goes on for ever: it is printed after so much of it as there is room for. */
function rows(text: string, end = "", most = ROWS): string[] {
  const room = most * TAPE.letters, letters = [...text.slice(0, 2 * room + 2)];
  if (letters.length + end.length > room || end) letters.splice(Math.max(room - (end.length || 1), 0), Infinity, ...(end || "…"));
  return Array.from({ length: Math.ceil(letters.length / TAPE.letters) }, (_, i) => letters.slice(i * TAPE.letters, (i + 1) * TAPE.letters).join(""));
}

/** Groups of three, as each language has them. */
function grouped(digits: string, locale: Locale): string {
  if (digits.length > TAPE.letters || locale === "hu" && digits.length < 5) return digits;
  return digits.replace(/\B(?=(?:\d{3})+$)/g, locale === "hu" ? " " : ",");
}
