import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { cpuUsage } from "node:process";
import { test } from "node:test";
import { Entry } from "../src/entry.ts";
import { HOLD_MS, type Key, KEYS, OPENERS, Press, swipedLeft, typed } from "../src/keys.ts";
import type { Locale } from "../src/reply.ts";

const HELD: Record<Key, string> = {
  "×": "^",
  "÷": "√",
  "+": "%",
  "−": " mod ",
  ".": "(",
  "0": "°",
  "1": "!",
  "2": "²",
  "3": "π",
  "4": "e",
  "5": "|",
  "6": "ln(",
  "7": "sin(",
  "8": "cos(",
  "9": "tan(",
};
const written = (text: string, locale: Locale = "en"): Entry => {
  const entry = new Entry(locale);
  entry.insert(text);
  return entry;
};

test("a tap types the key, a hold its deeper relative", () => {
  assert.deepEqual(Object.keys(KEYS).sort(), Object.keys(HELD).sort());
  for (const key of Object.keys(HELD) as Key[]) {
    assert.deepEqual(KEYS[key], { tap: key, hold: HELD[key] });
    assert.equal(typed(key, false, written("1")), key);
    assert.equal(typed(key, true, written("")), HELD[key]);
  }
});

test("the decimal key types the mark of the language, and the zero it needs", () => {
  assert.equal(typed(".", false, written("1", "hu")), ",");
  for (const before of ["", "1+", "√"]) {
    assert.equal(typed(".", false, written(before)), "0.");
    assert.equal(typed(".", false, written(before, "hu")), "0,");
  }
  const answered = written("1+1");
  answered.commit({ kind: "number", entry: "1 + 1", link: "1 + 1", sign: "", int: "2", frac: "", more: false });
  assert.equal(typed(".", false, answered), "0.");
  assert.equal(typed(".", true, answered), "(");
});

test("a word typed after a letter keeps its distance, since letters in a row read as one word", () => {
  assert.equal(typed("6", true, written("e")), " ln(");
  assert.equal(typed("4", true, written("2x")), " e");
  for (const before of ["", "2", "π", "sin(", "e "]) assert.equal(typed("6", true, written(before)), "ln(");
  assert.equal(typed("−", true, written("e")), " mod ");
  assert.equal(typed("3", true, written("e")), "π");
});

test("plus keeps its distance from a number with e stuck to it, which would read as a power of ten", () => {
  for (const before of ["2e", "0,5e", "12e", "1+2e"]) assert.equal(typed("+", false, written(before)), " + ", before);
  for (const before of ["", "2", "πe", "(1+1)e", "e", "2 e", "2e3", "2e "]) assert.equal(typed("+", false, written(before)), "+", before);
  assert.equal(typed("+", true, written("2e")), "%");
  assert.equal(typed("−", false, written("2e")), "−");
  const inside = written("2e3");
  inside.select(2, 2);
  assert.equal(typed("+", false, inside), " + ");
});

test("holding the decimal key gives the bracket that fits", () => {
  const closing = [
    "(2", "(2+3", "(π", "(x", "2 + ((1)", "(5!", "(5%", "(30°", "(x²", "(|x|", "sin(2 ", "(2x", "(πe", "(ee", "(2πe", "(xy", "(pi", "(sinx", "(sinπ",
    "(sine", "(lnx",
  ];
  const opening = [
    "", "2", "2×", "(", "(2+", "(2)", "(2 mod ", "(sin", "(ln", "(πln", "(2Sin ", "(arcsin", "(gyök", "(gyok", "(tg", "(gcd", "(cot", "(ctg", "(cotg",
    "(sec", "(csc", "(cosec", "(max", "(Min", "(floor", "(felső", "(coth", "(|", "(|x|+|", ")2", "(1))2",
  ];
  for (const before of closing) assert.equal(typed(".", true, written(before)), ")", before);
  for (const before of opening) assert.equal(typed(".", true, written(before)), "(", before);
  const inside = written("(2");
  inside.select(1, 1);
  assert.equal(typed(".", true, inside), "(");
  // The number in `log_2` is the base, so the argument is still to come.
  for (const before of ["(log_2", "(log₂", "(log_", "(20% of ", "(2<", "(2 ≥ "]) assert.equal(typed(".", true, written(before)), "(", before);
  for (const before of ["(log2", "(log_2(8)", "(20% of 50", "(3x4"]) assert.equal(typed(".", true, written(before)), ")", before);
});

test("each kind of bracket is closed by its own", () => {
  const closing = [["[2", "]"], ["{2", "}"], ["([2", "]"], ["([2]", ")"], ["[(2)", "]"], ["{[2]+(3)", "}"], ["(2]", ")"]] as const;
  for (const [before, close] of closing) assert.equal(typed(".", true, written(before)), close, before);
  for (const before of ["[", "{2+", "[2]", "{2}", "]2"]) assert.equal(typed(".", true, written(before)), "(", before);
});

/** The words of the reader that want something after them: all but its constants. */
function readersWords(source: string): Set<string> {
  const list = /const WORDS: [^=]*= &\[\n(.*?)\n\];/s.exec(source)?.[1] ?? "";
  const words = new Set<string>();
  for (const line of list.split("\n")) {
    const [, word, meaning] = /^ *\("([a-z]+)", (.+)\),$/.exec(line) ?? [];
    assert.ok(word && meaning, `a line of the reader's list that this test cannot read: ${line}`);
    if (word && !meaning?.startsWith("Known::Const")) words.add(word);
  }
  return words;
}
/** What only one of the two has. */
const apart = (one: Set<string>, other: Set<string>) => [...one, ...other].filter((word) => !(one.has(word) && other.has(word)));

test("the bracket key knows the words the reader knows", () => {
  const source = readFileSync(new URL("../../crates/lang/src/words.rs", import.meta.url), "utf8");
  const words = readersWords(source);
  for (const word of ["sin", "max", "mod", "gyok"]) assert.ok(words.has(word), word);
  assert.ok(!words.has("pi"));
  assert.deepEqual(apart(words, OPENERS), []);

  // The comparison sees a word that is missing on either side.
  const more = readersWords(source.replace('    ("sin", ', '    ("newname", Known::Later(Word::Max)),\n    ("sin", '));
  assert.deepEqual(apart(more, OPENERS), ["newname"]);
  const fewer = readersWords(source.replace(/ {4}\("sin", .*\n/, ""));
  assert.deepEqual(apart(fewer, OPENERS), ["sin"]);
  assert.throws(() => readersWords("const NAMES: &[&str] = &[];"));
});

test("a very long paste does not slow the keys down", () => {
  const letters = "x".repeat(100_000);
  for (const before of [letters, `${letters}+`, `(${letters} `, `${letters}1`.repeat(3), "1".repeat(100_000), " ".repeat(100_000)]) {
    const entry = written(before);
    // The best of three, in time of the processor and not of the clock, so that a busy machine does not count.
    const times = [1, 2, 3].map(() => {
      const start = cpuUsage();
      typed("6", true, entry);
      typed(".", true, entry);
      typed(".", false, entry);
      typed("+", false, entry);
      const { user, system } = cpuUsage(start);
      return (user + system) / 1000;
    });
    assert.ok(Math.min(...times) < 50, `${Math.min(...times)} ms after ${before.slice(-3)}`);
  }
});

/** A key, and a clock that goes on as the test says. Tells what the key has typed by now. */
function pressed(t: { mock: { timers: { enable(what: object): void; tick(ms: number): void } } }) {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  let now = 1000, stood = 0;
  const done: string[] = [], press = new Press(() => { done.push("typed"); return (held) => void done.push(held ? "deeper" : "typed again"); }, () => now);
  return {
    press,
    /** What has been typed since somebody asked last. */
    typed: () => done.splice(0),
    pass: (ms: number) => { for (; ms > 0; ms--) { now++; t.mock.timers.tick(1); } },
    /** The page stands still for so long, and hears neither of fingers nor of the time. */
    stand: (ms: number) => { now += ms; stood += ms; },
    /** After that it hears of the time. */
    timers: () => { t.mock.timers.tick(stood); stood = 0; },
    now: () => now,
  };
}

test("a key types when it goes down, and its deeper relative takes the place of that after 400 ms", (t) => {
  const { press, typed, pass, now } = pressed(t);
  assert.equal(HOLD_MS, 400);
  press.down(now());
  assert.deepEqual(typed(), ["typed"], "without waiting for anything");
  pass(399);
  press.up(now());
  pass(1000);
  assert.deepEqual(typed(), [], "lifted in time");
  press.down(now());
  pass(399);
  assert.deepEqual(typed(), ["typed"]);
  pass(1);
  assert.deepEqual(typed(), ["deeper"], "not a moment later");
  press.up(now());
  pass(1000);
  assert.deepEqual(typed(), []);
  press.down(now());
  press.down(now());
  pass(1000);
  assert.deepEqual(typed(), ["typed", "typed", "deeper"], "one finger, one hold");
});

test("where the events have no times, what counts is when they are heard of", (t) => {
  const { press, typed, pass } = pressed(t);
  press.down(0);
  pass(399);
  press.up(0);
  assert.deepEqual(typed(), ["typed"]);
  press.down(0);
  pass(400);
  press.up(0);
  pass(1000);
  assert.deepEqual(typed(), ["typed", "deeper"], "the lift takes nothing back");
});

test("a tap stays a tap when the page stands still: what counts is when the finger came and when it went", (t) => {
  const { press, typed, pass, stand, timers, now } = pressed(t), landed = now();
  press.down(landed);
  // The timer and the lift both wait for the page. The timer lets the lift go first.
  stand(700);
  timers();
  assert.deepEqual(typed(), ["typed"]);
  press.up(landed + 60);
  pass(1000);
  assert.deepEqual(typed(), []);
  // The lift is heard of even later, when the timer has given up waiting: then it is put right.
  const again = now();
  press.down(again);
  stand(700);
  timers();
  pass(100);
  assert.deepEqual(typed(), ["typed", "deeper"]);
  press.up(again + 60);
  pass(1000);
  assert.deepEqual(typed(), ["typed again"]);
});

test("a hold stays a hold when the page stands still", (t) => {
  const { press, typed, pass, stand, timers, now } = pressed(t), landed = now();
  press.down(landed);
  stand(700);
  press.up(landed + 400);
  timers();
  pass(1000);
  assert.deepEqual(typed(), ["typed", "deeper"], "lifted before the timer was heard of");
  press.down(now());
  stand(700);
  timers();
  pass(100);
  assert.deepEqual(typed(), ["typed", "deeper"], "still down");
  press.up(now());
  pass(1000);
  press.up(now());
  assert.deepEqual(typed(), []);
});

test("only a clear move to the left is a swipe", () => {
  assert.ok(swipedLeft(-40, 0));
  assert.ok(swipedLeft(-60, 20));
  for (const [dx, dy] of [[0, 0], [-10, 0], [40, 0], [-40, 40], [-40, -40]] as const) assert.ok(!swipedLeft(dx, dy));
});
