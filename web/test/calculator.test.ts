import assert from "node:assert/strict";
import { test } from "node:test";
import { Calculator, FINISH_MS, FIRST_DIGITS, REST_MS } from "../src/calculator.ts";
import type { Locale, Reply } from "../src/reply.ts";

/** Answers the test knows. Everything else is `over` until the test says more. */
const KNOWN: Record<string, Partial<Reply>> = {
  "": { kind: "unfinished", link: "" },
  "128×7": { kind: "number", entry: "128 × 7", int: "896" },
  "128×": { kind: "unfinished" },
  "2+2": { kind: "number", entry: "2 + 2", int: "4" },
  "2+": { kind: "unfinished" },
  "2+2=5": { kind: "false", entry: "2 + 2 = 5" },
  "1÷0": { kind: "no", entry: "1 ÷ 0" },
  "1÷": { kind: "unfinished" },
  "1÷3": { kind: "number", entry: "1 ÷ 3", int: "0", frac: "3", more: true, exact: "1/3" },
  "1÷3+": { kind: "unfinished" },
  "sin(": { kind: "unfinished" },
  "foo": { kind: "pardon" },
};
const answer = (text: string, digits = FIRST_DIGITS): Reply => {
  const known = KNOWN[text] ?? (/^\d+$/.test(text) ? { kind: "number" as const, int: text } : { kind: "over" as const });
  const reply = { kind: "over", entry: text, link: text, sign: "", int: "", frac: "", more: false, ...known } as Reply;
  return reply.more ? { ...reply, frac: reply.frac!.repeat(digits) } : reply;
};

interface Asked { text: string; digits: number; say: (reply: Reply) => void }
function set(locale: Locale = "en", most = Infinity) {
  const asked: Asked[] = [];
  let changes = 0;
  const engine = { flowing: false, ask: (text: string, digits: number, say: Asked["say"]) => {
    asked.push({ text, digits, say });
    const reply = answer(text, Math.min(digits, most));
    engine.flowing = reply.kind === "over";
    say(reply);
  } };
  const calculator = new Calculator(locale, engine, () => { changes++; });
  const shown = () => { const { entry, answer, dim } = calculator.sight; return [entry, answer, dim]; };
  return { calculator, engine, asked, shown, changes: () => changes, tape: () => [...calculator.sight.tape] };
}
const keys = (calculator: Calculator, text: string) => { for (const key of text) calculator.press(key as "1"); };

test("the answer is there with the key, and every key tells once that something changed", () => {
  const { calculator, asked, shown, changes } = set();
  assert.deepEqual(shown(), ["", "0", false]);
  keys(calculator, "128×7");
  assert.deepEqual(shown(), ["128×7", "896", false]);
  assert.deepEqual(asked.map(({ text }) => text), ["1", "12", "128", "128×", "128×7"]);
  assert.equal(changes(), 5);
});

test("an entry that is not complete keeps the last answer, dimmed", () => {
  const { calculator, shown } = set();
  keys(calculator, "128×");
  assert.deepEqual(shown(), ["128×", "128", true]);
  calculator.clear();
  assert.deepEqual(shown(), ["", "0", false]);
});

test("words that are no answer wait until the entry has rested, and numbers and statements do not", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const { calculator, shown, changes } = set();
  keys(calculator, "1÷0");
  assert.deepEqual(shown(), ["1÷0", "1", true]);
  t.mock.timers.tick(REST_MS - 1);
  assert.deepEqual(shown(), ["1÷0", "1", true]);
  const before = changes();
  t.mock.timers.tick(1);
  assert.deepEqual(shown(), ["1÷0", "no.", false]);
  assert.equal(changes(), before + 1);
  calculator.clear();
  calculator.type("2+2=5");
  assert.deepEqual(shown(), ["2+2=5", "false.", false]);
  // Each letter begins the rest anew.
  calculator.clear();
  calculator.type("fo");
  t.mock.timers.tick(REST_MS - 1);
  calculator.type("o");
  t.mock.timers.tick(REST_MS - 1);
  assert.equal(shown()[2], true);
  t.mock.timers.tick(1);
  assert.deepEqual(shown(), ["foo", "pardon?", false]);
});

test("words come at once after =, in the language, and with a link", () => {
  const { calculator, shown, tape } = set("hu");
  keys(calculator, "1÷0");
  calculator.equals();
  assert.deepEqual(shown(), ["1÷0", "nem.", false]);
  assert.deepEqual(tape(), ["1÷0", "nem.", ""]);
  calculator.open("foo");
  assert.deepEqual(shown(), ["foo", "tessék?", false]);
});

test("a word that comes after the rest is over is said when it comes", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const { calculator, asked, shown } = set();
  calculator.type("9");
  calculator.type("!!");
  t.mock.timers.tick(REST_MS);
  assert.deepEqual(shown(), ["9!!", "9", true]);
  asked.at(-1)!.say({ kind: "much", entry: "9!!", link: "9!!" });
  assert.deepEqual(shown(), ["9!!", "too much.", false]);
});

test("= prints the entry and its answer, once", () => {
  const { calculator, shown, tape, asked } = set();
  keys(calculator, "128×7");
  const before = asked.length;
  calculator.equals();
  calculator.equals();
  assert.deepEqual(shown(), ["128×7", "896", false]);
  assert.deepEqual(tape(), ["128×7", "896", ""]);
  assert.equal(asked.length, before, "it is the same entry, so it is not asked for again");
  keys(calculator, "2+2");
  calculator.equals();
  assert.deepEqual(tape(), ["128×7", "896", "", "2+2", "4", ""]);
});

test("= on nothing and on an entry that is not complete does nothing", () => {
  const { calculator, tape, shown } = set();
  calculator.equals();
  keys(calculator, "2+");
  calculator.equals();
  assert.deepEqual(tape(), []);
  assert.deepEqual(shown(), ["2+", "2", true]);
});

test("= over an answer that is still on its way keeps the entry, and prints the answer when it comes", () => {
  const { calculator, asked, shown, tape } = set();
  keys(calculator, "128×7");
  calculator.type("!");
  assert.deepEqual(shown(), ["128×7!", "896", true]);
  calculator.equals();
  assert.deepEqual(shown(), ["128×7!", "896", true], "never the older entry");
  assert.deepEqual(tape(), ["128×7!"]);
  const { say } = asked.at(-1)!;
  say({ ...answer("128×7"), entry: "128 × 7!", link: "128 × 7!", int: "645120" });
  assert.deepEqual(shown(), ["128×7!", "645120", false]);
  assert.deepEqual(tape(), ["128×7!", "645,120", ""]);
  say({ ...answer("128×7"), entry: "128 × 7!", link: "128 × 7!", int: "645120" });
  assert.equal(tape().length, 3, "more of its digits are not printed again");
});

test("a word that is late after = is said, also when the caret has been moved meanwhile", () => {
  const { calculator, asked, shown, tape } = set();
  keys(calculator, "8");
  calculator.type("!!");
  calculator.equals();
  calculator.select(1, 1);
  assert.deepEqual(shown(), ["8!!", "8", true]);
  asked.at(-1)!.say({ kind: "much", entry: "8!!", link: "8!!" });
  assert.deepEqual(shown(), ["8!!", "too much.", false]);
  assert.deepEqual(tape(), ["8!!", "too much.", ""]);
  assert.equal(calculator.settled?.kind, "much", "for who hears it as well");
});

test("= again while the answer is still on its way prints nothing twice, also when the caret has been moved meanwhile", () => {
  const { calculator, asked, tape } = set();
  calculator.type("9!!");
  calculator.equals();
  calculator.select(1, 1);
  calculator.equals();
  assert.deepEqual(tape(), ["9!!"]);
  assert.equal(calculator.entry.finished, true);
  asked.at(-1)!.say({ ...answer("9"), entry: "9!!", link: "9!!", int: "945" });
  assert.deepEqual(tape(), ["9!!", "945", ""]);
  calculator.type("9!!");
  calculator.equals();
  assert.deepEqual(tape().slice(3), ["9!!"], "the same once more is a calculation of its own");
});

test("a late answer is not printed when something new has been begun", () => {
  const { calculator, asked, tape } = set();
  calculator.type("9!!");
  calculator.equals();
  const { say } = asked.at(-1)!;
  calculator.press("5");
  say(answer("5"));
  assert.deepEqual(tape(), ["9!!", ""], "but the paper moves on, and the entry comes out");
  calculator.equals();
  assert.deepEqual(tape(), ["9!!", "", "5", "5", ""]);
});

test("a key that is held takes back what it typed", () => {
  const { calculator, shown } = set();
  keys(calculator, "12");
  calculator.press("6")(true);
  assert.equal(calculator.entry.text, "12ln(");
  calculator.clear();
  calculator.press("7")(true);
  assert.deepEqual(shown(), ["sin(", "0", true], "the answer of the 7 that was taken back is gone as well");
  calculator.clear();
  // After = a digit has begun a new entry; what is held goes on with the answer all the same.
  keys(calculator, "2+2");
  calculator.equals();
  const deeper = calculator.press("1");
  assert.equal(calculator.entry.text, "1");
  deeper(true);
  assert.equal(calculator.entry.text, "4!");
  // And back again, when it turns out that the finger was up in time.
  deeper(false);
  assert.deepEqual(shown(), ["1", "1", false]);
  const over = set().calculator;
  keys(over, "2+2");
  over.equals();
  over.press("7")(true);
  assert.deepEqual([over.sight.entry, over.sight.answer, over.sight.dim], ["sin(", "4", true]);
});

test("a hold takes nothing back when something else has happened since", () => {
  const { calculator } = set();
  const deeper = calculator.press("1");
  calculator.press("2");
  deeper(true);
  assert.equal(calculator.entry.text, "12");
  const other = calculator.press("3");
  calculator.clear();
  other(true);
  other(false);
  assert.equal(calculator.entry.text, "");
});

test("the answer turns to its exact form and back, and keeps it as long as it stands", () => {
  const { calculator, shown, tape } = set();
  calculator.turn();
  assert.deepEqual(shown(), ["", "0", false]);
  keys(calculator, "1÷3");
  assert.equal(shown()[1], "0.3333333333…");
  calculator.turn();
  assert.equal(shown()[1], "1/3");
  calculator.turn();
  assert.equal(shown()[1], "0.3333333333…");
  calculator.turn();
  calculator.equals();
  assert.deepEqual(tape(), ["1÷3", "1/3", ""], "what stands there is printed");
  calculator.clear();
  keys(calculator, "1÷3");
  calculator.turn();
  calculator.press("+");
  assert.deepEqual(shown(), ["1÷3+", "1/3", true]);
  calculator.clear();
  keys(calculator, "128×7");
  assert.equal(shown()[1], "896");
  calculator.turn();
  assert.equal(shown()[1], "896");
});

test("the digits go along, and more are asked for long before the edge", () => {
  const { calculator, asked, shown } = set();
  keys(calculator, "1÷3");
  const before = asked.length;
  assert.equal(calculator.slide(-1), false);
  assert.equal(calculator.slide(1), true);
  assert.equal(shown()[1], "◂3333333333…");
  assert.equal(asked.length, before);
  calculator.slide(FIRST_DIGITS / 2);
  assert.deepEqual(asked.slice(before).map(({ text, digits }) => [text, digits]), [["1÷3", 2 * FIRST_DIGITS]]);
  calculator.slide(1);
  assert.equal(asked.length, before + 1);
  for (let i = 0; i < 1000; i++) assert.ok(calculator.slide(90), "a hand never meets the end");
  assert.ok(asked.length < before + 12);
  // = and a new entry go back to the beginning.
  calculator.equals();
  assert.equal(shown()[1], "0.3333333333…");
  calculator.slide(5);
  calculator.press("1");
  assert.equal(shown()[1], "1");
});

test("where there are no more digits they are asked for once", () => {
  const { calculator, asked } = set("en", FIRST_DIGITS);
  keys(calculator, "1÷3");
  const before = asked.length;
  while (calculator.slide(7));
  assert.equal(asked.length, before + 1);
});

test("after `over` more digits come by themselves, so they are not asked for", () => {
  const { calculator, asked, shown } = set();
  calculator.type("√√2");
  const { say } = asked.at(-1)!, before = asked.length;
  say({ ...answer("1÷3"), entry: "√√2", link: "√√2" });
  assert.deepEqual(shown(), ["√√2", "0.3333333333…", false]);
  calculator.slide(1e9);
  calculator.slide(1);
  assert.equal(asked.length, before);
  const at = shown()[1];
  say({ ...answer("1÷3", 1000), entry: "√√2", link: "√√2" });
  assert.equal(shown()[1], at, "the place stays when more comes");
  assert.equal(calculator.slide(1), true);
});

test("a = that is typed is text as long as typing goes on, and finishes the entry when nothing follows", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const { calculator, shown, tape } = set();
  for (const letter of "2+2=") calculator.type(letter);
  assert.deepEqual(shown(), ["2+2=", "4", false], "the answer stands as after =");
  calculator.type("5");
  assert.deepEqual(shown(), ["2+2=5", "false.", false]);
  t.mock.timers.tick(10 * FINISH_MS);
  assert.deepEqual(tape(), [], "nobody has finished this one");

  calculator.clear();
  for (const letter of "2+2=") calculator.type(letter);
  t.mock.timers.tick(FINISH_MS - 1);
  assert.deepEqual(tape(), []);
  t.mock.timers.tick(1);
  assert.deepEqual([...shown(), ...tape()], ["2+2", "4", false, "2+2", "4", ""]);
  calculator.type("7");
  assert.equal(calculator.entry.text, "7", "and the next digit begins afresh");
});

test("a = that is typed finishes nothing any more when the caret is moved after it", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const { calculator, shown, tape } = set();
  calculator.type("1÷0=");
  t.mock.timers.tick(FINISH_MS / 3);
  calculator.select(1, 1);
  t.mock.timers.tick(10 * FINISH_MS);
  assert.deepEqual([tape(), calculator.entry.text, calculator.entry.start], [[], "1÷0=", 1], "somebody mends something");
  assert.deepEqual(shown(), ["1÷0=", "no.", false], "but the entry has rested all the same");
  calculator.type("0");
  assert.equal(calculator.entry.text, "10÷0=", "and what is typed goes where the caret is");
  // Enter, or the key itself, finishes it wherever the caret is.
  calculator.select(5, 5);
  calculator.remove();
  calculator.type("=");
  calculator.select(0, 0);
  calculator.equals();
  assert.equal(tape()[0], "10÷0");
});

test("a second =, or Enter, finishes at once", () => {
  const { calculator, tape } = set();
  for (const letter of "2+2==") calculator.type(letter);
  assert.deepEqual([calculator.entry.text, tape()], ["2+2", ["2+2", "4", ""]]);
  calculator.type("=");
  assert.deepEqual([calculator.entry.text, tape().length], ["2+2", 3], "once is enough");
  for (const letter of "128×7=") calculator.type(letter);
  calculator.equals();
  assert.deepEqual(tape().slice(3), ["128×7", "896", ""]);
});

test("the text field's own changes go the same way", () => {
  const { calculator, tape } = set();
  calculator.edit("2+2", 3);
  calculator.edit("2+2=", 4);
  assert.equal(calculator.sight.answer, "4");
  calculator.edit("2+2==", 5);
  assert.deepEqual([calculator.entry.text, tape()], ["2+2", ["2+2", "4", ""]]);
  calculator.edit("2+2=", 4);
  assert.deepEqual([calculator.entry.text, calculator.entry.finished], ["2+2", true]);
  calculator.edit("7", 1);
  assert.equal(calculator.entry.text, "7");
});

test("every step can be undone and done again, with the caret where it was", () => {
  const { calculator, asked } = set(), { entry } = calculator;
  const undo = (by: -1 | 1): unknown => { calculator.undo(by); return [entry.text, entry.start, entry.end]; };
  assert.deepEqual([undo(-1), undo(1)], [["", 0, 0], ["", 0, 0]]);
  keys(calculator, "12");
  calculator.select(0, 1);
  calculator.edit("72", 1);
  calculator.clear();
  calculator.clear();
  assert.deepEqual([undo(-1), undo(-1), undo(-1), undo(-1), undo(-1)], [["72", 1, 1], ["12", 0, 1], ["1", 1, 1], ["", 0, 0], ["", 0, 0]]);
  assert.deepEqual([undo(1), undo(1), undo(1), asked.at(-1)!.text], [["1", 1, 1], ["12", 0, 1], ["72", 1, 1], "72"]);
  // What is done after that is the new way on.
  calculator.type("5");
  assert.deepEqual([undo(1), undo(-1), undo(-1)], [["752", 2, 2], ["72", 1, 1], ["12", 0, 1]]);
});

test("a key that was held is one step", () => {
  const { calculator } = set();
  keys(calculator, "2");
  const turn = calculator.press("7");
  turn(true);
  turn(false);
  turn(true);
  assert.equal(calculator.entry.text, "2sin(");
  calculator.undo(-1);
  assert.equal(calculator.entry.text, "2");
  calculator.undo(1);
  assert.equal(calculator.entry.text, "2sin(");
});

test("a finished entry that comes back is not finished, and a = that comes back finishes nothing", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const { calculator, tape } = set();
  keys(calculator, "2+2");
  calculator.equals();
  calculator.type("7");
  calculator.undo(-1);
  assert.deepEqual([calculator.entry.text, calculator.entry.finished], ["2+2", false]);
  calculator.type("=");
  calculator.type("5");
  calculator.undo(-1);
  t.mock.timers.tick(10 * FINISH_MS);
  assert.deepEqual([calculator.entry.text, calculator.entry.finished, tape().length], ["2+2=", false, 3], "or nobody could go back any further");
});

test("of the steps the last few hundred are kept", () => {
  const { calculator } = set();
  for (let i = 0; i < 1000; i++) calculator.type("1");
  let steps = 0;
  for (let last = ""; last !== calculator.entry.text; steps++) { last = calculator.entry.text; calculator.undo(-1); }
  assert.ok(steps > 200 && steps < 500, `${steps}`);
});

test("every change of the text field is told of, also one that changes nothing here: the field has to be put right", () => {
  const { calculator, tape, changes } = set();
  for (const text of ["2", "2+", "2+2", "2+2=", "2+2=="]) calculator.edit(text, text.length);
  assert.deepEqual([calculator.entry.text, tape().length], ["2+2", 3]);
  const before = changes();
  calculator.edit("2+2=", 4);
  assert.equal(calculator.entry.text, "2+2");
  assert.equal(changes(), before + 1);
});

test("the tape keeps its newest 60 rows", () => {
  const { calculator, tape } = set();
  for (let i = 0; i < 40; i++) { calculator.type(String(100 + i)); calculator.equals(); }
  assert.equal(tape().length, 60);
  assert.deepEqual(tape().slice(-4), ["", "139", "139", ""]);
});

test("moving the caret and walking through the past ask only for what is new", () => {
  const { calculator, asked, shown, changes } = set();
  keys(calculator, "2+2");
  calculator.equals();
  const before = [asked.length, changes()];
  calculator.select(5, 5);
  assert.deepEqual([asked.length, changes()], before);
  calculator.select(1, 1);
  assert.deepEqual([asked.length, changes()], [before[0], before[1]! + 1]);
  assert.deepEqual(calculator.sight.mark, [1, 1]);
  calculator.recall(1);
  assert.equal(asked.length, before[0]);
  keys(calculator, "7");
  calculator.recall(-1);
  assert.deepEqual([shown()[0], asked.at(-1)!.text], ["2+2", "2+2"]);
});

test("a place on the line is a place in the entry", () => {
  const { calculator } = set();
  calculator.type("128×7");
  assert.deepEqual([-1, 0, 0.4, 0.6, 3, 5, 9].map((back) => calculator.caret(back)), [5, 5, 5, 4, 2, 0, 0]);
  calculator.clear();
  calculator.type("abcdefghijklmnopqrstuvwxyz");
  assert.deepEqual([0, 1, 22].map((back) => calculator.caret(back)), [26, 25, 4]);
  calculator.clear();
  calculator.type("𝜋𝜋1");
  assert.deepEqual([0, 1, 2, 3].map((back) => calculator.caret(back)), [5, 4, 2, 0]);
});

test("when the engine was only late to arrive, more digits are asked for", () => {
  const { calculator, engine, asked } = set();
  calculator.type("foo2");
  const late = asked.at(-1)!;
  engine.flowing = false;
  late.say(answer("1÷3"));
  const { length } = asked;
  calculator.slide(FIRST_DIGITS);
  assert.ok(asked.length > length, "nobody asked");
});

test("the tape knows how many rows it ever had, also when the oldest are gone", () => {
  const { calculator, tape } = set();
  assert.equal(calculator.sight.printed, 0);
  for (let i = 1; i <= 40; i++) {
    keys(calculator, "2+2");
    calculator.equals();
    calculator.clear();
    assert.equal(calculator.sight.printed, 3 * i);
  }
  assert.equal(tape().length, 60);
});

test("an answer is settled after = or after a rest, until the entry goes on", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const { calculator, asked } = set(), settled = () => calculator.settled?.entry ?? null;
  assert.equal(settled(), null, "nobody has typed anything");
  calculator.type("7");
  assert.equal(settled(), null, "it could go on");
  t.mock.timers.tick(REST_MS);
  assert.equal(settled(), "7");
  calculator.type("8");
  assert.equal(settled(), null);
  calculator.equals();
  assert.equal(settled(), "78");
  // While an answer is late the older one still stands there, but it is not the answer to this.
  calculator.type("9!");
  t.mock.timers.tick(REST_MS);
  assert.equal(calculator.sight.answer, "78");
  assert.equal(settled(), null);
  asked.at(-1)!.say({ kind: "number", entry: "9!", link: "9!", sign: "", int: "362880", frac: "", more: false });
  assert.equal(settled(), "9!");
  calculator.clear();
  t.mock.timers.tick(REST_MS);
  assert.equal(settled(), null, "nothing has no answer");
});
