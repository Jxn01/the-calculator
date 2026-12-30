// What a screen reader is told of an answer.
import { type Locale, MARK, type Reply } from "./reply.ts";
import { say } from "./voice.ts";

/** Nobody listens to more digits than this. */
const DIGITS = 20;

const PHRASES = {
  en: { minus: "minus ", on: " and so on", digits: "digits", power: "times ten to the power of ", ends: "number that ends in ", a: "a ", negative: "negative " },
  hu: { minus: "mínusz ", on: " és így tovább", digits: "számjegy", power: "szorozva tíz hatványával, a kitevő ", ends: "szám, amelynek a vége ", a: "egy ", negative: "negatív " },
} as const;

/** The answer in words, in the form in which it stands on the display. */
export function spoken(reply: Reply, exact: boolean, locale: Locale): string {
  const { minus, on, digits, power, ends, a, negative } = PHRASES[locale];
  if (reply.kind !== "number") return say(reply.kind, locale) ?? "";
  if (exact && reply.exact) {
    const [begin] = new RegExp(`^(\\D*\\d){${DIGITS}}`).exec(reply.exact) ?? [reply.exact], cut = /\d/.test(reply.exact.slice(begin.length));
    return (cut ? begin + on : reply.exact).replace(/− ?/g, minus);
  }

  const { sign, int = "", frac = "", more, e = 0, huge } = reply;
  if (huge && !huge.first) return a + (sign && negative) + ends + huge.last;
  const whole = huge?.first ?? int, count = huge?.count ?? whole.length, part = frac.slice(0, Math.max(DIGITS - whole.length, 0));
  const all = !huge && whole.length <= DIGITS && part === frac && !more;
  return (sign && minus) + whole.slice(0, DIGITS) + (part && MARK[locale] + part) + (all ? "" : on)
    + (huge || whole.length > DIGITS ? `, ${count} ${digits}` : "") + (e ? `${all ? "" : ","} ${power}${e < 0 ? minus : ""}${Math.abs(e)}` : "");
}

/** Tells a screen reader what there is to say, and each thing once. */
export class Speaker {
  readonly #line = document.createElement("div");

  constructor() {
    const line = this.#line;
    line.setAttribute("role", "status");
    // Nobody sees it. Readers pass over what is hidden or has no size.
    Object.assign(line.style, { position: "absolute", width: "1px", height: "1px", overflow: "hidden", clipPath: "inset(50%)", whiteSpace: "nowrap" });
    document.body.append(line);
  }

  /** Nothing to say empties the line, so that the same answer to the next entry is said again. */
  tell(text: string): void {
    if (this.#line.textContent !== text) this.#line.textContent = text;
  }
}
