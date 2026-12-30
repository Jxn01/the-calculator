// The calculator behind the face: what every key and every reply does to the entry, the answer and the tape. It knows of time, but not of a page.
import { answerLine, answerRows, entryLine, entryRows } from "./display.ts";
import type { Engine } from "./engine.ts";
import { Entry } from "./entry.ts";
import { type Key, typed } from "./keys.ts";
import type { Kind, Locale, Reply } from "./reply.ts";
import { type Shown, show } from "./voice.ts";

/** After so many milliseconds without a change the entry has rested. */
export const REST_MS = 700;
/** A "=" that was typed has finished the entry when nothing follows for so long. On a phone's keyboard it takes two more taps to the next digit. */
export const FINISH_MS = 1200;
/** Digits after the mark that are asked for at first: enough for the display and for all the tape prints. */
export const FIRST_DIGITS = 200;
/** So many places before the end of what is here, more digits are asked for. */
const AHEAD = 100;
/** Rows of the tape that are kept. */
const TAPE_ROWS = 60;
/** Steps that can be undone. */
const STEPS = 300;
/** The row that ends a calculation: the paper moves on by a line, and what was printed last comes out from under the head. */
const FEED = "";

/** What is an answer. The other words say that there is none, and would only flash while somebody types. */
const ANSWERS: ReadonlySet<Kind> = new Set(["number", "true", "false"]);

/** What there is to see. */
export interface Sight {
  entry: string;
  /** The letters of it that are marked: the one the caret stands before, or those that are selected. */
  mark: readonly [from: number, to: number] | null;
  answer: string;
  dim: boolean;
  /** An empty row ends each calculation. */
  tape: readonly string[];
  /** How many rows the tape ever had: the oldest are gone. */
  printed: number;
}

export class Calculator {
  readonly entry: Entry;
  #engine: Pick<Engine, "ask" | "flowing">;
  #changed: () => void;
  /** The last reply to the entry as it is, and what stands on the display: they differ while there is nothing to say. */
  #heard: Reply | null = null;
  #shown: Shown = { reply: null, dimmed: false };
  #exact = false;
  /** The place the answer begins with, and the letter the entry does. */
  #at = 0;
  #first = 0;
  #tape: readonly string[] = [];
  #printed = 0;
  /** Whether the tape still waits for the answer to its last entry. */
  #owed = false;
  /** What was asked, for how many digits, and whether that is all there are. */
  #asked = "";
  #digits = 0;
  #dry = false;
  /** Whether words may come: nothing has changed for a while, or "=" was pressed. */
  #rested = false;
  /** What waits until the entry has rested, and until a "=" that was typed has finished it. */
  #resting: ReturnType<typeof setTimeout> | undefined;
  #finishing: ReturnType<typeof setTimeout> | undefined;
  /** Counts what was done, so that a key that is held knows whether it was the last. */
  #turn = 0;
  #depth = 0;
  /** What the entry has been, a step at a time, with its caret. The last is what it is, unless something was undone. */
  #steps: readonly (readonly [text: string, start: number, end: number])[] = [["", 0, 0]];
  #step = 0;

  /** `changed` is called once after everything that may have changed what there is to see. */
  constructor(locale: Locale, engine: Pick<Engine, "ask" | "flowing">, changed: () => void) {
    this.entry = new Entry(locale);
    this.#engine = engine;
    this.#changed = changed;
  }

  get sight(): Sight {
    const { text, start, end, locale } = this.entry, { text: entry, mark } = entryLine(text, start, end, this.#first);
    return { entry, mark, answer: answerLine(this.#shown.reply, this.#exact, this.#at, locale).text, dim: this.#shown.dimmed, tape: this.#tape, printed: this.#printed };
  }

  /** What is on the display, as the engine said it. */
  get shown(): Shown {
    return this.#shown;
  }

  /** The answer to the entry as it is, once the entry has been finished or has rested. */
  get settled(): Reply | null {
    return this.#rested && !this.#shown.dimmed ? this.#shown.reply : null;
  }

  /** Whether the display shows the exact form. */
  get exact(): boolean {
    return this.#exact;
  }

  /** Types a key. What comes back puts its deeper relative in its place, or itself again, with everything else as it was before, unless something has happened since. */
  press(key: Key): (held: boolean) => void {
    const back = this.entry.save(), [shown, exact, steps, step] = [this.#shown, this.#exact, this.#steps, this.#step];
    let turn = this.#turn;
    const type = (held: boolean): void => {
      if (turn !== this.#turn) return;
      back();
      [this.#shown, this.#exact, this.#steps, this.#step] = [shown, exact, steps, step];
      this.#write((entry) => entry.insert(typed(key, held, entry)));
      turn = this.#turn;
    };
    type(false);
    return type;
  }

  /** Something that was typed on a keyboard. A "=" at the end is text at first, since `2+2=5` is a statement; a second one finishes the entry. */
  type(text: string): void {
    if (text === "=" && this.#ended()) this.equals();
    else this.#write((entry) => entry.insert(text));
  }

  /** The text field has changed by itself, and holds this now. Whatever becomes of it is told, so that the field does not keep what is not here. */
  edit(text: string, caret: number): void {
    this.#do(() => {
      if (text === `${this.entry.text}=` && this.#ended()) this.equals();
      else this.#write((entry) => entry.edit(text, caret));
    });
  }

  /** Undoes a step (-1), or does it again (1). */
  undo(by: -1 | 1): void {
    const step = this.#steps[this.#step + by];
    if (!step) return;
    this.#step += by;
    const [text, start, end] = step;
    this.#do(() => {
      this.#write((entry) => { entry.edit(text, end); entry.select(start, end); });
      // A "=" that comes back would finish the entry again and again, and nobody could undo what was before it.
      clearTimeout(this.#finishing);
    });
  }

  remove(): void {
    this.#write((entry) => entry.remove());
  }

  clear(): void {
    this.#write((entry) => entry.clear());
  }

  /** Steps to an older (-1) or newer (1) entry. */
  recall(step: -1 | 1): void {
    const before = this.entry.text;
    this.entry.recall(step);
    if (this.entry.text !== before) this.#write(() => undefined);
  }

  /** Begins with an entry that nobody types, such as that of a link. */
  open(text: string): void {
    this.#do(() => {
      this.#write((entry) => { entry.clear(); entry.insert(text); });
      this.#rest();
    });
  }

  /** Moves the caret, or selects. A "=" that was typed finishes nothing after that: somebody is about to mend something. */
  select(start: number, end: number): void {
    const { start: from, end: to } = this.entry;
    this.entry.select(start, end);
    if (this.entry.start !== from || this.entry.end !== to) this.#do(() => { this.#turn++; clearTimeout(this.#finishing); });
  }

  /** The place in the entry nearest to so many letters from the right end of the line. */
  caret(back: number): number {
    const { text, start, end } = this.entry, line = entryLine(text, start, end, this.#first), seen = [...line.text].length;
    return [...text].slice(0, line.first + Math.min(Math.max(Math.round(seen - back), 0), seen)).join("").length;
  }

  /** "=": prints the entry at once, and its answer when it is there. */
  equals(): void {
    // The last reply heard counts, never the answer that is shown: that may be an older entry's.
    const heard = this.#heard;
    if (this.entry.finished || !heard) return;
    this.entry.commit(heard);
    if (!this.entry.finished) return;
    this.#do(() => {
      this.#turn++;
      this.#stop();
      this.#at = 0;
      // While the tape waits for the answer to this entry, it has printed it.
      if (!this.#owed) this.#print(entryRows(this.entry.text));
      this.#owed = this.#rested = true;
      this.#say(heard);
    });
  }

  /** The decimal form and the exact one change places, where there is one. */
  turn(): void {
    const { reply } = this.#shown;
    if (reply?.kind !== "number" || !reply.exact) return;
    this.#do(() => { this.#exact = !this.#exact; this.#at = 0; });
  }

  /** Draws the answer along by so many places. Gives whether it moved. */
  slide(by: number): boolean {
    const { at, most } = this.#line(this.#at), to = Math.min(Math.max(at + by, 0), most);
    this.#do(() => { this.#at = to; this.#feed(); });
    return this.#at !== at;
  }

  /** Whether "=" at this place would say nothing new: the entry is finished, or has one at its end already. */
  #ended(): boolean {
    const { finished, text, question, start } = this.entry;
    return finished || question !== text && start === text.length;
  }

  /** Changes the entry and asks for it, which is done for an empty one as well. */
  #write(change: (entry: Entry) => void): void {
    this.#do(() => {
      this.#turn++;
      change(this.entry);
      this.#stop();
      this.#at = 0;
      // An answer that is still on its way will not be printed any more.
      if (this.#owed) this.#print([FEED]);
      this.#rested = this.#owed = this.#dry = false;
      this.#digits = FIRST_DIGITS;
      this.#ask(this.entry.question);
      const { text, question, start } = this.entry;
      if (text) this.#resting = setTimeout(() => this.#do(() => this.#rest()), REST_MS);
      if (question !== text && start === text.length) this.#finishing = setTimeout(() => this.equals(), FINISH_MS);
    });
  }

  #ask(text: string): void {
    this.#asked = text;
    this.#engine.ask(text, this.#digits, (reply) => this.#do(() => this.#hear(reply)));
  }

  #hear(reply: Reply): void {
    this.#heard = reply;
    this.entry.understood(reply);
    this.#say(reply);
  }

  #say(reply: Reply): void {
    const last = this.#shown, words = !ANSWERS.has(reply.kind) && reply.kind !== "over" && reply.kind !== "unfinished";
    if (words && !this.#rested) this.#shown = { reply: last.reply, dimmed: true };
    else this.#shown = show(last, reply);
    // The form belongs to the entry it was chosen for.
    if (this.#shown.reply?.entry !== last.reply?.entry) this.#exact = false;
    if (!this.#owed || reply.kind === "over") return;
    this.#owed = false;
    this.#print([...answerRows(reply, this.#exact, this.entry.locale), FEED]);
  }

  /** The entry has rested: now words may come. */
  #rest(): void {
    this.#rested = true;
    if (this.#heard) this.#say(this.#heard);
  }

  #stop(): void {
    clearTimeout(this.#resting);
    clearTimeout(this.#finishing);
  }

  #line(at: number) {
    return answerLine(this.#shown.reply, this.#exact, at, this.entry.locale);
  }

  /** Asks for more digits when the end of those that are here comes near. They are here at once, or come by themselves from then on, or there are none. */
  #feed(): void {
    while (!this.#dry && !this.#engine.flowing && !this.#exact && !this.#shown.dimmed && this.#shown.reply?.more && this.#shown.reply === this.#heard) {
      const { most } = this.#line(this.#at);
      if (most - this.#at >= AHEAD) return;
      this.#digits *= 2;
      this.#ask(this.#asked);
      if (!this.#engine.flowing && this.#line(this.#at).most <= most) this.#dry = true;
    }
  }

  #print(rows: string[]): void {
    this.#tape = [...this.#tape, ...rows].slice(-TAPE_ROWS);
    this.#printed += rows.length;
  }

  /** Tells of a change once, however much is done in one go. */
  #do(work: () => void): void {
    this.#depth++;
    try {
      work();
    } finally {
      if (--this.#depth === 0) {
        const { text, start, end } = this.entry;
        this.#first = entryLine(text, start, end, this.#first).first;
        // The caret may move on without a new step.
        let steps = this.#steps.slice();
        if (text !== steps[this.#step]![0]) {
          steps = steps.slice(0, this.#step + 1).slice(-STEPS);
          this.#step = steps.length;
        }
        steps[this.#step] = [text, start, end];
        this.#steps = steps;
        this.#changed();
      }
    }
  }
}
