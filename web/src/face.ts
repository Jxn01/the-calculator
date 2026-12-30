// The face: what fingers, mouse and keyboard do to the calculator, and what of it is seen before the picture is there.
import type { Calculator, Sight } from "./calculator.ts";
import { Crystal } from "./ink.ts";
import { type Key, Press, swipedLeft } from "./keys.ts";
import { ANSWER, ENTRY, KEYS, type KeyName, LCD, frame } from "./picture/layout.ts";
import { STEP } from "./picture/letters.ts";
import type { Locale } from "./reply.ts";
import { tick, ticks } from "./sound/tick.ts";

/** How far a finger may wander on the answer and still have tapped it, in pixels. */
const STILL = 6;
/** A throw loses its speed in so many milliseconds, looks back on so many of the hand's movement, and ends below so many places a millisecond. */
const RUN = 420, GLANCE = 80, SLOW = 0.004;
/** What a wheel that turns by lines means with one, in pixels. */
const WHEEL_LINE = 24;
/** A click without a finger comes from a keyboard or a screen reader: its key goes down for so long. One so soon after a finger is that finger's own. */
const TOUCH = 90, ECHO = 700;

const NAMES: Record<Locale, Partial<Record<KeyName, string>>> = {
  en: { ".": "decimal point", "÷": "divided by", "×": "times", "−": "minus", "+": "plus", "=": "equals", C: "clear" },
  hu: { ".": "tizedesvessző", "÷": "osztva", "×": "szorozva", "−": "mínusz", "+": "plusz", "=": "egyenlő", C: "törlés" },
};
const LABELS = { en: { page: "Calculator", entry: "Entry" }, hu: { page: "Számológép", entry: "Művelet" } };

/** The key of the calculator that a key of a keyboard looks like. */
const LIKE: Record<string, KeyName> = { "-": "−", "–": "−", "*": "×", "·": "×", "/": "÷", ":": "÷", ",": ".", Enter: "=", Escape: "C", Delete: "C" };
const like = (key: string): KeyName | null => LIKE[key] ?? (KEYS.includes(key as KeyName) && key !== "C" ? key as KeyName : null);

export const element = <T extends HTMLElement>(id: string): T => document.getElementById(id) as T;

/** Where on a key a finger is: −1 to 1 from its middle to its edges, upwards and to the right. */
type Spot = readonly [x: number, y: number];
/** Where a finger lands that nobody can see: near the middle, and never twice on the same spot. */
const somewhere = (): Spot => [Math.random() * 0.9 - 0.45, Math.random() * 0.9 - 0.55];

export class Face {
  /** The keys that are down, and where the finger is on each. */
  readonly down = new Map<KeyName, Spot>();
  /** Whether something lies on the solar cells. */
  covered = 0;
  /** Where the pointer is in the window, and the eye with it: −1 to 1 to the right and upwards. */
  lean: Spot = [0, 0];
  #calculator: Calculator;
  #changed: () => void;
  #calm: boolean;
  #main = document.querySelector("main")!;
  #sheet = element("sheet");
  #entry = element<HTMLInputElement>("entry");
  #answer = element("answer");
  #ring = element("ring");
  #crystal = new Crystal(element<HTMLCanvasElement>("ink"));
  #buttons = new Map<KeyName, HTMLElement>();
  /** Pixels in a unit of the sheet. */
  #unit = 1;
  /** Whether the focus was last moved by the keyboard. */
  #tabbed = false;
  /** The word in the text field that a keyboard is still at work on. */
  #word: string | null = null;
  /** Whether it is this that puts something into the text field. */
  #writes = false;
  #throw = 0;

  /** `changed` is told when a key goes down or up, or the cells are covered: what the calculator itself does not know of. */
  constructor(calculator: Calculator, calm: boolean, changed: () => void) {
    this.#calculator = calculator;
    this.#calm = calm;
    this.#changed = changed;
    const { locale } = calculator.entry, { page, entry } = LABELS[locale];
    document.documentElement.lang = locale;
    document.title = page;
    this.#main.setAttribute("aria-label", page);
    this.#entry.setAttribute("aria-label", entry);
    [...document.querySelectorAll<HTMLElement>(".key")].forEach((button, i) => {
      const key = KEYS[i]!, name = NAMES[locale][key];
      this.#buttons.set(key, button);
      button.setAttribute("aria-label", name ?? key);
      ticks(button);
      this.#key(key, button);
    });
    this.#entryLine();
    this.#answerLine();
    this.#cells();
    this.#eye();
    this.#keyboard();
    // With a mouse there is a keyboard, and with a finger the phone's own would open.
    if (matchMedia("(hover: hover) and (pointer: fine)").matches) this.#entry.focus({ preventScroll: true });
  }

  /** Puts everything where it belongs in a window of this size. */
  fit(width: number, height: number, dpr: number, bottom: number): void {
    const place = frame(width, height, bottom);
    this.#unit = place.unit;
    this.#crystal.fit(place, dpr);
    this.#circle();
  }

  /** Shows this, or keeps it ready while a picture hides it. */
  show({ entry, mark, answer, dim }: Sight, hidden: boolean): void {
    if (!hidden) this.#crystal.draw({ entry, mark, answer, dim });
    const words = answer.replace(/[◂▸]/g, "…");
    if (this.#answer.textContent !== words) this.#answer.textContent = words;
    for (const [key, button] of this.#buttons) button.classList.toggle("down", this.down.has(key));
    document.body.classList.toggle("covered", this.covered > 0);
    this.#field();
  }

  /**
   * The text field holds what the calculator does. While it has the focus the browser puts in what differs, as if it were typed, and so its own undo always has something to do; what that is, the calculator says.
   * Without the focus neither this nor the caret is touched, since a phone would open its keyboard. Nor while a word is composed: WebKit has it selected, and loses it when it is not.
   */
  #field(): void {
    const field = this.#entry, { text, start, end, finished } = this.#calculator.entry, here = this.#word === null && document.activeElement === field, old = field.value;
    if (old !== text || finished && this.#word) {
      if (here) {
        const most = Math.min(old.length, text.length);
        let head = 0, tail = 0;
        while (head < most && old[head] === text[head]) head++;
        while (tail < most - head && old.at(-1 - tail) === text.at(-1 - tail)) tail++;
        field.setSelectionRange(head, old.length - tail);
        this.#writes = true;
        document.execCommand("insertText", false, text.slice(head, text.length - tail));
        this.#writes = false;
      }
      if (field.value !== text) field.value = text;
      // A keyboard would put the word it is at work on into the new text once more, unless the field is left.
      if (this.#word !== null) { this.#word = null; field.blur(); field.focus({ preventScroll: true }); }
    }
    if (here && (field.selectionStart !== start || field.selectionEnd !== end)) field.setSelectionRange(start, end);
  }

  #key(key: KeyName, button: HTMLElement): void {
    const { down } = this, calculator = this.#calculator, fingers = new Set<number>();
    let lifted = -Infinity;
    const press = new Press(() => calculator.press(key as Key));
    const act = (at: number): void => { if (key === "C") calculator.clear(); else if (key === "=") calculator.equals(); else press.down(at); };
    const free = (at: number): void => { press.up(at); if (down.delete(key)) this.#changed(); };
    /** Where on the key it is, or nothing when it is beside it. */
    const spot = ({ clientX, clientY }: PointerEvent): Spot | null => {
      const { x, y, width, height } = button.getBoundingClientRect(), at: Spot = [(clientX - x) / width * 2 - 1, 1 - (clientY - y) / height * 2];
      return Math.max(Math.abs(at[0]), Math.abs(at[1])) > 1 ? null : at;
    };
    button.addEventListener("pointerdown", (e) => {
      if (e.button) return;
      button.setPointerCapture(e.pointerId);
      fingers.add(e.pointerId);
      down.set(key, spot(e) ?? [0, 0]);
      if (e.pointerType === "touch") tick();
      act(e.timeStamp);
      this.#changed();
    });
    button.addEventListener("pointermove", (e) => {
      if (!fingers.has(e.pointerId)) return;
      const at = spot(e);
      if (at) { down.set(key, at); this.#changed(); }
      else if (fingers.delete(e.pointerId) && !fingers.size) free(e.timeStamp);
    });
    for (const end of ["pointerup", "pointercancel", "lostpointercapture"] as const) {
      button.addEventListener(end, (e) => { lifted = e.timeStamp; if (fingers.delete(e.pointerId) && !fingers.size) free(lifted); });
    }
    button.addEventListener("click", (e) => {
      if (e.timeStamp - lifted < ECHO && e.detail || e.target instanceof HTMLInputElement) return;
      down.set(key, somewhere());
      act(e.timeStamp);
      this.#changed();
      setTimeout(() => free(e.timeStamp + TOUCH), TOUCH);
    });
  }

  /** The upper line: a tap puts the caret there, a swipe to the left takes the last character away, and a mouse selects. */
  #entryLine(): void {
    const field = this.#entry, calculator = this.#calculator;
    let from: { x: number; y: number; at: number } | null = null;
    const at = ({ clientX }: MouseEvent): number => {
      const right = field.getBoundingClientRect().right - (LCD.x + LCD.width - ENTRY.right) * this.#unit;
      return calculator.caret((right - clientX) / (STEP * ENTRY.dot * this.#unit));
    };
    field.addEventListener("pointerdown", (e) => { if (!e.button) { field.setPointerCapture(e.pointerId); from = { x: e.clientX, y: e.clientY, at: at(e) }; } });
    field.addEventListener("pointermove", (e) => { if (from && e.pointerType === "mouse") calculator.select(from.at, at(e)); });
    field.addEventListener("pointerup", (e) => {
      if (from && e.pointerType !== "mouse" && swipedLeft(e.clientX - from.x, e.clientY - from.y)) calculator.remove();
      from = null;
    });
    field.addEventListener("pointercancel", () => { from = null; });
    // The browser would put the caret where its own letters are, and these are not where the display has them.
    field.addEventListener("mousedown", (e) => {
      e.preventDefault();
      field.focus({ preventScroll: true });
      calculator.select(at(e), at(e));
    });
    field.addEventListener("click", (e) => { if (e.detail < 2 && calculator.entry.start === calculator.entry.end) calculator.select(at(e), at(e)); });
    field.addEventListener("dblclick", () => calculator.select(0, calculator.entry.text.length));
    /** What was put before the letters that are about to come. */
    let ahead: string | null = null;
    /** It has to be there already when they come: into a text that changes while a word is composed the browser puts the whole word once more. */
    const prepare = (data: string): void => {
      const word = this.#word ?? "";
      if (!word) this.#follow();
      ahead = data === "=" ? null : calculator.entry.ahead(data.startsWith(word) ? data.slice(word.length) : data);
      if (ahead !== null) field.value = ahead.slice(0, ahead.length - word.length);
    };
    const take = (): void => calculator.edit(field.value, field.selectionEnd ?? 0);
    field.addEventListener("beforeinput", (e) => {
      if (this.#writes) return;
      const { inputType } = e, data = e.data ?? "";
      if (this.#word === null) prepare(data);
      // The browser only knows what it has put in itself, and would bring old letters into a new text.
      if (/^history/.test(inputType)) calculator.undo(inputType === "historyUndo" ? -1 : 1);
      // WebKit puts nothing into a text that has just changed. And what is pasted, dropped or put in by a phone's keyboard loses its line breaks in the field, or keeps one space for each, and two numbers would become one.
      else if (e.cancelable && (ahead !== null || /\p{Cc}/u.test(data))) calculator.type(data);
      else return;
      e.preventDefault();
    });
    field.addEventListener("input", (e) => {
      if (this.#writes) return;
      const { data, inputType } = e as InputEvent, { length } = field.value;
      if (this.#word !== null) this.#word = data ?? "";
      // Chrome counts from where the word would have begun.
      if (ahead !== null && field.selectionEnd !== length) field.setSelectionRange(length, length);
      ahead = null;
      // WebKit takes away what was selected before a word begins, and the word before it puts in what became of it.
      if (!/^delete.*Compo/.test(inputType)) take();
    });
    field.addEventListener("compositionstart", () => { this.#word = ""; });
    field.addEventListener("compositionupdate", (e) => prepare(e.data));
    field.addEventListener("compositionend", () => { this.#word = null; if (field.value !== calculator.entry.text) take(); });
    document.addEventListener("selectionchange", () => this.#follow());
    // The browser tells of a moved caret a moment later, and by then the focus may have gone to a key.
    field.addEventListener("blur", () => this.#follow(true));
  }

  /** The caret of the calculator goes where that of the text field is. */
  #follow(here = document.activeElement === this.#entry): void {
    const field = this.#entry, { entry } = this.#calculator;
    if (here && field.value === entry.text) this.#calculator.select(field.selectionStart ?? 0, field.selectionEnd ?? 0);
  }

  /** The lower line: a tap turns the answer to its other form, and its digits are drawn along by hand, wheel or keyboard. */
  #answerLine(): void {
    const line = this.#answer, calculator = this.#calculator, place = () => ANSWER.width * this.#unit;
    let from: { x: number; moved: number; drawn: boolean } | null = null, seen: { x: number; t: number }[] = [], turned = 0, drawn = false;
    line.addEventListener("pointerdown", (e) => {
      if (e.button) return;
      this.#catch();
      line.setPointerCapture(e.pointerId);
      from = { x: e.clientX, moved: 0, drawn: false };
      seen = [{ x: e.clientX, t: e.timeStamp }];
      drawn = false;
    });
    line.addEventListener("pointermove", (e) => {
      if (!from) return;
      seen = [...seen.filter(({ t }) => e.timeStamp - t < GLANCE), { x: e.clientX, t: e.timeStamp }];
      if (Math.abs(e.clientX - from.x) > STILL) from.drawn = drawn = true;
      if (!from.drawn) return;
      const to = Math.round((from.x - e.clientX) / place());
      if (to !== from.moved) calculator.slide(to - from.moved);
      from.moved = to;
    });
    line.addEventListener("pointerup", (e) => {
      const first = seen.find(({ t }) => e.timeStamp - t < GLANCE);
      if (from?.drawn && first && e.timeStamp > first.t) this.#fling((first.x - e.clientX) / (e.timeStamp - first.t) / place());
      from = null;
    });
    line.addEventListener("pointercancel", () => { from = null; });
    line.addEventListener("click", () => { if (!drawn) calculator.turn(); drawn = false; });
    line.addEventListener("wheel", (e) => {
      e.preventDefault();
      this.#catch();
      turned += (Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY) * (e.deltaMode ? WHEEL_LINE : 1) / place();
      const by = Math.trunc(turned);
      turned -= by;
      if (by) calculator.slide(by);
    }, { passive: false });
  }

  /** Lets the digits run on with this speed, in places a millisecond. */
  #fling(speed: number): void {
    if (this.#calm) return;
    const began = performance.now(), { text } = this.#calculator.entry;
    let gone = 0;
    const run = (now: number): void => {
      const time = Math.max(now - began, 0), to = Math.round(speed * RUN * (1 - Math.exp(-time / RUN)));
      const moved = to === gone || this.#calculator.slide(to - gone);
      gone = to;
      this.#throw = moved && text === this.#calculator.entry.text && Math.abs(speed) * Math.exp(-time / RUN) > SLOW ? requestAnimationFrame(run) : 0;
    };
    this.#throw = requestAnimationFrame(run);
  }

  #catch(): void {
    cancelAnimationFrame(this.#throw);
    this.#throw = 0;
  }

  /** A solar calculator whose cells are covered fades. */
  #cells(): void {
    const cells = element("cells"), cover = (covered: number) => () => { if (covered !== this.covered) { this.covered = covered; this.#changed(); } };
    for (const come of ["pointerenter", "pointerdown"] as const) cells.addEventListener(come, cover(1));
    for (const go of ["pointerleave", "pointercancel"] as const) cells.addEventListener(go, cover(0));
    cells.addEventListener("pointerup", (e) => { if (e.pointerType !== "mouse") cover(0)(); });
  }

  /** The eye goes with a mouse. A finger covers what it touches, and the eye stays where it is. */
  #eye(): void {
    const go = (to: Spot) => () => { this.lean = to; this.#changed(); };
    document.addEventListener("pointermove", (e) => { if (e.pointerType === "mouse") go([e.clientX / innerWidth * 2 - 1, 1 - e.clientY / innerHeight * 2])(); });
    document.documentElement.addEventListener("pointerleave", go([0, 0]));
  }

  /** Typing works everywhere on the page. In the text field the browser types by itself, and elsewhere this does. */
  #keyboard(): void {
    const field = this.#entry, calculator = this.#calculator, struck = new Map<string, KeyName>();
    const free = (code: string): void => {
      const key = struck.get(code);
      if (key && struck.delete(code) && this.down.delete(key)) this.#changed();
    };
    /** What a key does here. Gives whether the browser shall leave it alone. */
    const act = (e: KeyboardEvent): boolean => {
      // The browser tells of a moved caret a moment later, and the next key may come before.
      this.#follow();
      const { key, code, target } = e, inside = target === field, control = target instanceof HTMLButtonElement;
      const { text, start, end } = calculator.entry, letter = [...key].length === 1;
      if (control && (key === "Enter" || key === " ")) return false;
      if (key === "Enter" || code === "NumpadEqual") calculator.equals();
      else if (key === "Escape" || key === "Delete" && (!inside || start === end && end === text.length)) calculator.clear();
      else if (key === "ArrowUp" || key === "ArrowDown") calculator.recall(key === "ArrowUp" ? -1 : 1);
      // Whatever sign the number pad sends, its key is the decimal key.
      else if (code === "NumpadDecimal" && letter) calculator.press(".");
      else if (target === this.#answer && /^(?:Arrow|Home|End|Page)/.test(key)) this.#along(key);
      else if (inside) return false;
      else if (key === "Backspace") calculator.remove();
      else if (letter) calculator.type(key);
      else return false;
      return true;
    };
    document.addEventListener("keydown", (e) => {
      const altGr = e.getModifierState("AltGraph") || e.ctrlKey && e.altKey;
      if (e.key === "Tab") this.#tabbed = true;
      if (e.isComposing) return;
      // The calculator knows its steps wherever the focus is. By the number of the key, which is the same where Z and Y write letters of another alphabet.
      const by = (e.ctrlKey || e.metaKey) && !e.altKey && { 90: e.shiftKey ? 1 : -1, 89: e.ctrlKey ? 1 : 0 }[e.keyCode];
      if (by) { e.preventDefault(); calculator.undo(by as -1 | 1); return; }
      if (e.metaKey || (e.ctrlKey || e.altKey) && !altGr) return;
      const key = e.code === "NumpadDecimal" && e.key.length === 1 ? "." : like(e.key), before = calculator.entry.text;
      if (act(e)) e.preventDefault();
      const cleared = e.key !== "Delete" || before !== "" && calculator.entry.text === "";
      if (!key || e.repeat || !cleared || e.target instanceof HTMLButtonElement && e.key === "Enter") return;
      struck.set(e.code, key);
      this.down.set(key, somewhere());
      this.#changed();
    });
    document.addEventListener("keyup", (e) => free(e.code));
    // Who leaves the page lifts its keys elsewhere.
    addEventListener("blur", () => { for (const code of [...struck.keys()]) free(code); });
    document.addEventListener("paste", (e) => {
      const text = e.clipboardData?.getData("text/plain");
      if (e.target === field || !text) return;
      e.preventDefault();
      calculator.type(text);
    });
    document.addEventListener("mousedown", (e) => { if (e.target !== field) e.preventDefault(); });
    document.addEventListener("pointerdown", (e) => {
      this.#tabbed = false;
      this.#circle();
      // The keyboard of a phone goes when a finger comes to the calculator itself.
      if (e.pointerType !== "mouse" && e.target !== field) field.blur();
    }, true);
    // Without the focus the text field may have been left with another caret.
    for (const moved of ["focusin", "focusout"] as const) document.addEventListener(moved, () => { this.#changed(); queueMicrotask(() => this.#circle()); });
  }

  /** The keys of a keyboard that draw the answer along. */
  #along(key: string): void {
    const by: Record<string, number> = { ArrowLeft: -1, ArrowRight: 1, PageUp: -ANSWER.cells, PageDown: ANSWER.cells, Home: -Infinity, End: Infinity };
    this.#calculator.slide(by[key] ?? 0);
  }

  /** The ring around what has the focus, for who moves it with the keyboard. */
  #circle(): void {
    const ring = this.#ring, at = document.activeElement;
    ring.hidden = !this.#tabbed || !(at instanceof HTMLElement) || !this.#sheet.contains(at);
    if (ring.hidden || !(at instanceof HTMLElement)) return;
    let left = 0, top = 0;
    for (let e: HTMLElement | null = at; e && e !== this.#sheet; e = e.offsetParent as HTMLElement | null) { left += e.offsetLeft; top += e.offsetTop; }
    Object.assign(ring.style, { left: `${left}px`, top: `${top}px`, width: `${at.offsetWidth}px`, height: `${at.offsetHeight}px` });
  }
}
