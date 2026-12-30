// The page: puts engine, calculator and face together.
import { Address } from "./address.ts";
import { beside } from "./beside.ts";
import { Calculator } from "./calculator.ts";
import { Engine, browser } from "./engine.ts";
import { Entry } from "./entry.ts";
import { Face, element } from "./face.ts";
import { hourly } from "./hour.ts";
import type { Cover, Tape } from "./later.ts";
import { TOP } from "./picture/layout.ts";
import { type Locale, MARK, type Reply } from "./reply.ts";

// Who comes with an old browser has been told so, and it ends here.
if (element("old")) await new Promise(() => undefined);

/** So often the clock is looked at. */
const CLOCK = 300_000;

const wished = navigator.languages.map((language) => language.slice(0, 2).toLowerCase()).find((language) => language === "hu" || language === "en");
const locale: Locale = wished === "hu" ? "hu" : "en";
/** What is left of the light of the desk in the shadow: by day, and at night, when there is no other light than the lamp. */
const SHADE = 0.37, NIGHT = 0.24;
/** The paper lets more of it through, and it comes around it. */
const SHEER = 0.6;
const calm = matchMedia("(prefers-reduced-motion: reduce)").matches;
const main = document.querySelector("main")!, theme = document.querySelector<HTMLMetaElement>("meta[name=theme-color]")!;

const address = new Address(history, location);
const engine = new Engine(browser("calc.wasm", "worker.js", locale));
const calculator = new Calculator(locale, engine, () => {
  address.follow(calculator.entry.toLink());
  changed();
});
const face = new Face(calculator, calm, () => changed());
let cover: Cover | null = null, roll: Tape | null = null, hour = 0;
/** Tells a screen reader of an answer, once there is somebody who can. */
let tell: ((reply: Reply | null, exact: boolean) => void) | null = null;

let waiting = false;
/** Shows once what has changed, however much it was. */
function changed(): void {
  if (waiting) return;
  waiting = true;
  queueMicrotask(() => {
    waiting = false;
    const { sight } = calculator, { entry, mark: caret, answer, dim, tape, printed } = sight;
    face.show(sight, !!cover?.over);
    roll?.show(tape, !!cover?.over);
    tell?.(calculator.settled, calculator.exact);
    cover?.show({ entry, caret, answer, dim, tape, printed, mark: MARK[locale], down: new Map(face.down), covered: face.covered, lean: face.lean, hour });
  });
}

/** What the device keeps for itself at the bottom of the window. */
const probe = document.createElement("div");
Object.assign(probe.style, { position: "fixed", visibility: "hidden", height: "env(safe-area-inset-bottom)" });
document.body.append(probe);

function fit(): void {
  const size = [main.clientWidth, main.clientHeight, devicePixelRatio, probe.offsetHeight] as const;
  face.fit(...size);
  roll?.fit(...size);
  cover?.resize(...size);
  changed();
}

/** The desk has the colour of the hour, and the calculator throws its shadow away from the light. */
function shine(): void {
  const now = new Date();
  hour = now.getHours() + now.getMinutes() / 60;
  const { desk, shadow, light, lamp } = hourly(hour), dark = (left: number): string => `rgb(${desk.map((value) => Math.round(value * left)).join()})`;
  document.documentElement.style.background = document.body.style.background = theme.content = `rgb(${(cover?.brow?.(hour) ?? desk).join()})`;
  main.style.setProperty("--light", `rgb(${light.join()})`);
  main.style.setProperty("--shade", dark(lamp ? NIGHT : SHADE));
  main.classList.toggle("lamp", lamp);
  // The rounded edge of the body takes a little off its own shadow, but not off that of the paper.
  const [aside, down] = [(shadow[0]! + 9 * Math.sign(shadow[0]!)) / TOP, (shadow[1]! + 3) / TOP];
  roll?.shine(light, { falls: (x, y, high) => [x + aside * high, y + down * high], desk: dark(SHEER), body: "#8c8173" });
  (["--sx", "--sy"] as const).forEach((name, i) => main.style.setProperty(name, shadow[i]!.toFixed(1)));
}

shine();
const look = (): void => { if (!document.hidden) { shine(); changed(); } };
setInterval(look, CLOCK);
document.addEventListener("visibilitychange", look);
fit();
addEventListener("resize", fit);

// Who wants it on a home screen knows how to put it there. Nobody is asked.
addEventListener("beforeinstallprompt", (e) => e.preventDefault());

/** An address without a link, or with one that is not followed, is that of an empty calculator. */
const open = (): void => calculator.open(Entry.fromLink(location.hash, locale)?.text ?? "");
if (location.hash) open();
addEventListener("hashchange", open);

// Everything else comes when the calculator already answers, and it does without.
async function adorn(): Promise<void> {
  await engine.here;
  const { Cover, Speaker, Tape, spoken } = await import(beside("later.js")) as typeof import("./later.ts");
  roll = new Tape(element("paper"), element("shade"), calm);
  cover = new Cover(element("picture"), calm, () => { shine(); changed(); });
  const speaker = new Speaker();
  tell = (reply, exact) => speaker.tell(reply ? spoken(reply, exact, locale) : "");
  shine();
  fit();
  await cover.open();
}
adorn().catch(() => undefined);
