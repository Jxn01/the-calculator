import assert from "node:assert/strict";
import { test } from "node:test";
import { Entry } from "../src/entry.ts";
import type { Locale, Reply } from "../src/reply.ts";

const typed = (text: string, locale: Locale = "en"): Entry => {
  const entry = new Entry(locale);
  entry.insert(text);
  return entry;
};
const number = (entry: string, int: string, frac = "", rest: Partial<Reply> = {}): Reply => ({
  kind: "number",
  entry,
  link: entry,
  sign: "",
  int,
  frac,
  more: false,
  ...rest,
});
/** An entry the engine has read, and found to be link notation already. */
const read = (text: string): Entry => {
  const entry = typed(text);
  entry.understood({ kind: "number", entry: text, link: text });
  return entry;
};
/** What the page says for the engine before it has read anything. */
const waiting = (entry: string): Reply => ({ kind: "over", entry, link: "" });
const third = number("1 ÷ 3", "0", "33333", { more: true, exact: "1/3" });
const sayings: Reply["kind"][] = ["true", "false", "no", "none", "open", "cant", "much", "pardon", "offline", "notyet"];

/** What stands in the entry when `next` is typed after "=". */
function after(reply: Reply, next: string, locale: Locale = "en"): string {
  const entry = typed("whatever", locale);
  entry.commit(reply);
  entry.insert(next);
  return entry.text;
}

test("typing goes in at the caret, or over the selection", () => {
  const entry = typed("12");
  entry.select(1, 1);
  entry.insert("+");
  assert.deepEqual([entry.text, entry.start, entry.end], ["1+2", 2, 2]);
  entry.insert("sin(");
  assert.equal(entry.text, "1+sin(2");
  entry.select(6, 1);
  assert.deepEqual([entry.start, entry.end], [1, 6]);
  entry.insert("×");
  assert.deepEqual([entry.text, entry.start, entry.end], ["1×2", 2, 2]);
  entry.select(-5, 99);
  assert.deepEqual([entry.start, entry.end], [0, 3]);
});

test("removing takes one character before the caret, or the selection", () => {
  const entry = typed("12𝜋3");
  entry.remove();
  entry.remove();
  assert.equal(entry.text, "12");
  entry.select(1, 1);
  entry.remove();
  entry.remove();
  assert.deepEqual([entry.text, entry.start], ["2", 0]);
  entry.insert("1+");
  entry.select(0, 2);
  entry.remove();
  assert.deepEqual([entry.text, entry.start, entry.end], ["2", 0, 0]);
});

test("clearing leaves nothing", () => {
  const entry = typed("1+2");
  entry.clear();
  assert.deepEqual([entry.text, entry.start, entry.end, entry.toLink()], ["", 0, 0, ""]);
});

test("the entry stays one line", () => {
  // Two spaces, since a single one may group the digits of a number.
  assert.equal(typed("1\r\n+\t2\u00003").text, "1  +  2  3");
  assert.equal(typed("\r\n12 + 3\t\n").text, "12 + 3");
  const entry = typed("12");
  entry.select(0, 2);
  entry.insert("\n");
  assert.deepEqual([entry.text, entry.start, entry.end], ["12", 0, 2]);
});

test("after = the entry reads as it was understood", () => {
  const entry = typed("2sin x");
  entry.commit({ kind: "notyet", entry: "2 sin(x)", link: "2 sin(x)" });
  assert.deepEqual([entry.text, entry.start, entry.end], ["2 sin(x)", 8, 8]);
});

test("after = a digit starts a new entry", () => {
  for (const start of ["7", ".", "0,", "(", "√", "π", "e", "ln(", "sin(", "|", "x", "12+3", "mode", "[", "{", "x+1", "xy", "of 50"]) {
    assert.equal(after(number("2 + 3", "5"), start), start);
    assert.equal(after(third, start), start);
  }
  for (const kind of sayings) assert.equal(after({ kind, entry: "1 ÷ 0", link: "1 ÷ 0" }, "7"), "7");
});

test("after = an operator goes on with the answer when it is short and complete", () => {
  const operators = [
    "+", "-", "−", "×", "*", "÷", "/", "^", "!", "%", "²", "°", " mod ", "mod 3", " + 3", " ",
    "=", "<", "≤", ">", "≥", "≠", " < 6", "<=", "x3", "X 3",
  ];
  for (const operator of operators) {
    assert.equal(after(number("2 + 3", "5"), operator), `5${operator}`);
  }
  assert.equal(after(number("1 ÷ 8", "0", "125"), "×"), "0.125×");
  assert.equal(after(number("1 ÷ 8", "0", "125"), "×", "hu"), "0,125×");
  assert.equal(after(number("x", "1".repeat(20), "2".repeat(10)), "+"), `${"1".repeat(20)}.${"2".repeat(10)}+`);
});

test("after = an operator goes on with the bracketed source of any other answer", () => {
  assert.equal(after(third, "×"), "(1÷3)×");
  assert.equal(after(number("0,5 ÷ 3", "0", "16", { more: true, link: "0.5 ÷ 3" }), "×", "hu"), "(0,5÷3)×");
  assert.equal(after(number("x", "1".repeat(20), "2".repeat(11)), "+"), "(x)+");
  assert.equal(after(number("10^(−30)", "1", "", { e: -30 }), "+"), "(10^(−30))+");
  assert.equal(after({ kind: "number", entry: "9^9^9", link: "9^(9^9)", sign: "", huge: { last: "9" } }, " mod "), "(9^9^9) mod ");
  assert.equal(after({ kind: "over", entry: "9999999!", link: "9999999!" }, "+"), "(9999999!)+");
  for (const kind of sayings) assert.equal(after({ kind, entry: "1 ÷ 0", link: "1 ÷ 0" }, "+"), "(1÷0)+");
});

test("a negative answer keeps its sign under what binds tighter than a minus", () => {
  const minus = number("2 − 7", "5", "", { sign: "−" });
  for (const operator of ["+", "−", "×", "÷", " mod ", "<", "≠", "x3"]) assert.equal(after(minus, operator), `−5${operator}`);
  for (const operator of ["^", "**", "*", "!", "²", "%", "°", " ^2", " "]) assert.equal(after(minus, operator), `(−5)${operator}`);
});

test("one third times three, as it is typed", () => {
  const entry = typed("1÷3");
  entry.commit(third);
  entry.insert("");
  assert.equal(entry.text, "1÷3");
  entry.insert("×");
  entry.insert("3");
  assert.equal(entry.text, "(1÷3)×3");
  entry.commit(number("(1 ÷ 3) × 3", "1"));
  entry.insert("+");
  assert.equal(entry.text, "1+");
});

test("an x typed after = is a times sign once a digit follows it, and a letter otherwise", () => {
  const then = (...keys: string[]) => {
    const entry = typed("1÷3");
    entry.commit(third);
    for (const key of keys) entry.insert(key);
    return entry.text;
  };
  assert.equal(then("x", "3"), "(1÷3)x3");
  assert.equal(then("x", "3", "0"), "(1÷3)x30");
  assert.equal(then("x"), "x");
  assert.equal(then("x", "+", "3"), "x+3");
  assert.equal(then("x", "^2"), "x^2");
  assert.equal(then("7", "x", "3"), "7x3");

  const moved = typed("1÷3");
  moved.commit(third);
  moved.insert("x");
  moved.select(0, 0);
  moved.insert("3");
  assert.equal(moved.text, "3x");
});

test("a better answer to the same entry replaces the first one", () => {
  const entry = typed("20!");
  entry.commit({ kind: "over", entry: "20!", link: "20!" });
  entry.commit(number("20!", "2432902008176640000"));
  entry.insert("+");
  assert.equal(entry.text, "2432902008176640000+");
  entry.recall(-1);
  entry.recall(-1);
  assert.equal(entry.text, "20!");
});

test("after = moving the caret or removing goes back to the entry itself", () => {
  const entry = typed("2+3");
  entry.commit(number("2 + 3", "5"));
  entry.select(5, 5);
  entry.insert("+");
  assert.equal(entry.text, "5+", "a caret that did not move changes nothing");
  entry.clear();
  entry.insert("2+3");
  entry.commit(number("2 + 3", "5"));
  entry.select(1, 1);
  entry.insert("0");
  assert.equal(entry.text, "20+3");
  entry.commit(number("20 + 3", "23"));
  entry.remove();
  entry.insert("4");
  assert.equal(entry.text, "20+4");
});

test("a better reply refreshes the held answer, and leaves a moved caret alone", () => {
  const entry = typed("20!+1");
  const over: Reply = { kind: "over", entry: "20! + 1", link: "20! + 1" };
  const better = number("20! + 1", "2432902008176640001");
  entry.commit(over);
  entry.understood(better);
  entry.insert("−");
  assert.equal(entry.text, "2432902008176640001−");

  entry.clear();
  entry.insert("20!+1");
  entry.commit(over);
  entry.select(3, 3);
  entry.understood(better);
  assert.deepEqual([entry.text, entry.start, entry.end], ["20!+1", 3, 3]);
  entry.insert("²");
  assert.equal(entry.text, "20!²+1");
});

test("it can be asked whether the entry is still as = left it", () => {
  const changes = [(e: Entry) => e.insert("+"), (e: Entry) => e.remove(), (e: Entry) => e.clear(), (e: Entry) => e.select(0, 0), (e: Entry) => e.recall(-1)];
  for (const change of changes) {
    const entry = typed("1");
    entry.commit(number("1", "1"));
    entry.clear();
    entry.insert("1+");
    entry.commit({ kind: "unfinished", entry: "1+", link: "1+" });
    assert.equal(entry.finished, false);
    entry.insert("1");
    entry.commit(number("1 + 1", "2"));
    entry.understood(number("1 + 1", "2"));
    entry.select(5, 5);
    assert.equal(entry.finished, true);
    change(entry);
    assert.equal(entry.finished, false);
  }
});

test("= before the engine has read the entry holds until it has", () => {
  const entry = typed("0,5÷3", "hu");
  entry.commit(waiting("0,5÷3"));
  assert.equal(entry.finished, true);
  assert.equal(entry.toLink(), null);
  entry.insert("×");
  assert.equal(entry.text, "(0,5÷3)×");

  entry.clear();
  entry.insert("0,5÷3");
  entry.commit(waiting("0,5÷3"));
  entry.understood(number("0,5 ÷ 3", "0", "16", { more: true, link: "0.5 ÷ 3" }));
  assert.deepEqual([entry.text, entry.start], ["0,5÷3", 5]);
  entry.insert("×");
  assert.equal(entry.text, "(0,5÷3)×");
  entry.recall(-1);
  assert.equal(entry.text, "0,5÷3");
  entry.recall(-1);
  assert.equal(entry.text, "0,5÷3", "the entry as it was typed is not kept beside it");

  entry.clear();
  entry.insert("2+");
  entry.commit(waiting("2+"));
  entry.understood({ kind: "unfinished", entry: "2+", link: "2+" });
  entry.insert("3");
  assert.equal(entry.text, "2+3");
  entry.recall(-1);
  assert.equal(entry.text, "0,5÷3");
});

test("= on an unfinished or empty entry does nothing", () => {
  const entry = typed("2+");
  entry.commit({ kind: "unfinished", entry: "2+", link: "2+" });
  entry.insert("3");
  assert.equal(entry.text, "2+3");
  entry.commit(number("2 + 3", "5"));
  entry.clear();
  entry.commit({ kind: "pardon", entry: "", link: "" });
  entry.insert("4");
  entry.recall(-1);
  assert.equal(entry.text, "2+3");
});

test("the arrows walk through earlier entries and back to the one being typed", () => {
  const entry = new Entry("en");
  entry.recall(-1);
  entry.recall(1);
  assert.equal(entry.text, "");
  for (const text of ["1", "2", "3", "3"]) {
    entry.clear();
    entry.insert(text);
    entry.commit(number(text, text));
  }
  entry.recall(1);
  assert.equal(entry.text, "3");
  entry.recall(-1);
  assert.equal(entry.text, "2");
  entry.clear();
  entry.insert("4+");
  const seen = ([-1, -1, -1, -1, 1, 1, 1, 1] as const).map((step) => {
    entry.recall(step);
    return entry.text;
  });
  assert.deepEqual(seen, ["3", "2", "1", "1", "2", "3", "4+", "4+"]);
  assert.equal(entry.end, 2);
});

test("a recalled entry that is changed is the one being typed", () => {
  const entry = typed("1+1");
  entry.commit(number("1+1", "2"));
  entry.clear();
  entry.recall(-1);
  entry.insert("0");
  entry.recall(-1);
  assert.equal(entry.text, "1+1");
  entry.recall(1);
  assert.equal(entry.text, "1+10");
});

test("a link carries the entry in link notation", () => {
  const entry = typed("0,5+1", "hu");
  assert.equal(entry.toLink(), null, "nobody has said yet what the commas mean");
  entry.understood(waiting("0,5+1"));
  assert.equal(entry.toLink(), null);
  entry.understood({ kind: "number", entry: "0,5 + 1", link: "0.5 + 1" });
  assert.equal(entry.text, "0,5+1");
  assert.equal(entry.toLink(), "#0.5%20+%201");
  entry.insert("0");
  assert.equal(entry.toLink(), null);
  entry.clear();
  assert.equal(entry.toLink(), "");
  assert.equal(read("2^1000").toLink(), "#2^1000");
});

test("every entry comes back from its own link", () => {
  for (const text of ["2^1000", "100 + 10%", "50%25", "log(2; 5)", "log_2(8) ≥ 3", "[1+2]{3} < 4", "|√2 − π|", "#1&2=3?", '"<b>', "𝜋", "a\ud800b"]) {
    assert.equal(Entry.fromLink(read(text).toLink() ?? "", "en")?.text, text.replace("\ud800", "\ufffd"));
  }
});

test("a link written by hand may hold a bare percent sign", () => {
  assert.equal(Entry.fromLink("#100+10%", "en")?.text, "100+10%");
  assert.equal(Entry.fromLink("#10%+%E2%88%9A2", "en")?.text, "10%+√2");
  assert.equal(Entry.fromLink("#%ff", "en")?.text, "%ff");
});

test("a link that holds markup is only ever text", () => {
  const markup = "<script>alert(1)</script>";
  assert.equal(Entry.fromLink(`#${markup}`, "en")?.text, markup);
  assert.equal(Entry.fromLink(`#${encodeURIComponent(markup)}`, "en")?.text, markup);
  assert.equal(read(markup).toLink(), "#%3Cscript%3Ealert(1)%3C/script%3E");
});

test("a link that is empty or longer than 2,000 characters is no link", () => {
  for (const hash of ["", "#", "#%20", `#${"1".repeat(2001)}`, `#${"1".repeat(100_000)}`]) assert.equal(Entry.fromLink(hash, "en"), null);
  assert.equal(Entry.fromLink(`#${"√".repeat(2000)}`, "en")?.text.length, 2000);
  assert.equal(Entry.fromLink(`#${encodeURIComponent("√".repeat(2000))}`, "en")?.text.length, 2000);
  assert.equal(read("1".repeat(2000)).toLink()?.length, 2001);
  assert.equal(read("1".repeat(2001)).toLink(), "");
});

test("a = typed at the end only says that the entry is finished, and is not asked for", () => {
  for (const [text, question] of [
    ["2+2=", "2+2"], ["2+2 = ", "2+2"], ["2+2=4=", "2+2=4"], ["2+2=5", "2+2=5"], ["1<=", "1<="], ["1>=", "1>="], ["1!=", "1!="], ["2==", "2=="],
    ["=", "="], [" = ", " = "], ["2+2", "2+2"], ["", ""], ["2+2 ", "2+2 "],
  ] as const) {
    const entry = new Entry("en");
    entry.insert(text);
    assert.equal(entry.question, question, text);
  }
});

test("what the text field holds is taken as it is", () => {
  const entry = new Entry("en");
  entry.edit("1", 1);
  entry.edit("12", 2);
  assert.deepEqual([entry.text, entry.start], ["12", 2]);
  entry.select(1, 1);
  entry.edit("1+2", 2);
  assert.deepEqual([entry.text, entry.start, entry.end], ["1+2", 2, 2]);
  // A word deleted, a letter put right by a phone.
  entry.edit("+2", 0);
  assert.deepEqual([entry.text, entry.start], ["+2", 0]);
  entry.select(0, 2);
  entry.edit("7", 1);
  assert.deepEqual([entry.text, entry.start], ["7", 1]);
  entry.select(0, 1);
  entry.edit("7", 1);
  assert.deepEqual([entry.text, entry.start, entry.end], ["7", 1, 1]);
  entry.select(0, 1);
  entry.edit("", 0);
  assert.equal(entry.text, "");
});

test("what is typed after = has nothing before it, or the answer", () => {
  const reply = { kind: "number", entry: "128 × 7", link: "128 × 7", sign: "", int: "896", frac: "", more: false } as const;
  const finished = (): Entry => { const entry = new Entry("en"); entry.insert("128×7"); entry.commit(reply); return entry; };
  for (const [typed, ahead] of [["5", ""], ["sin", ""], ["+", "896"], ["−1", "896"], ["^", "896"], ["²", "896"], ["x2", "896"], ["x", ""], ["=5", "896"], ["=", "896"]] as const) {
    const entry = finished();
    assert.equal(entry.ahead(typed), ahead, typed);
    assert.ok(entry.finished, "nothing has been typed yet");
    entry.insert(typed);
    assert.deepEqual([entry.text, entry.finished], [ahead + typed, false], "a key does the same");
  }
  const entry = finished();
  assert.equal(entry.ahead(""), null, "nothing begins nothing");
  entry.edit("128×7", 5);
  assert.deepEqual([entry.text, entry.finished], ["128×7", false], "the same has been typed anew");
  // A letter put right by a phone, or a word deleted.
  entry.edit("12×7", 2);
  assert.deepEqual([entry.text, entry.start, entry.finished, entry.ahead("5")], ["12×7", 2, false, null]);
});

test("a lone x in the text field after = becomes a times sign with the digit after it", () => {
  const entry = new Entry("en");
  entry.insert("128×7");
  entry.commit({ kind: "number", entry: "128 × 7", link: "128 × 7", sign: "", int: "896", frac: "", more: false });
  entry.edit("x", 1);
  entry.edit("x", 1);
  assert.deepEqual([entry.ahead("2"), entry.ahead("+")], ["896x", null]);
  entry.edit("x+", 2);
  assert.equal(entry.ahead("2"), null);
});

test("a key that was held takes back what it typed, and everything is as before", () => {
  const entry = new Entry("en");
  entry.insert("1+1");
  entry.commit({ kind: "number", entry: "1 + 1", link: "1 + 1", sign: "", int: "2", frac: "", more: false });
  let back = entry.save();
  entry.insert("5");
  assert.equal(entry.text, "5");
  back();
  assert.deepEqual([entry.text, entry.start, entry.finished, entry.toLink()], ["1+1", 3, true, "#1%20+%201"]);
  entry.insert("!");
  assert.equal(entry.text, "2!");

  // In the middle of a walk through the past, with something selected.
  entry.recall(-1);
  assert.equal(entry.text, "1+1");
  entry.select(0, 1);
  back = entry.save();
  entry.insert("7");
  back();
  assert.deepEqual([entry.text, entry.start, entry.end], ["1+1", 0, 1]);
  entry.insert("3");
  assert.equal(entry.text, "3+1");
});
