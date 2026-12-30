import assert from "node:assert/strict";
import { cpuUsage } from "node:process";
import { test } from "node:test";
import { CELLS, LETTERS, answerLine, answerRows, entryLine, entryRows } from "../src/display.ts";
import { ANSWER, ENTRY, TAPE } from "../src/picture/layout.ts";
import { LEFT, RIGHT, segments } from "../src/picture/letters.ts";
import type { Locale, Reply } from "../src/reply.ts";

const number = (int: string, frac = "", rest: Partial<Reply> = {}): Reply => ({
  kind: "number", entry: "x", link: "x", sign: "", int, frac, more: false, ...rest,
});
const shown = (reply: Reply | null, at = 0, exact = false, locale: Locale = "en") => answerLine(reply, exact, at, locale).text;
const DIGITS = "14159265358979323846264338327950288419716939937510582097494459230781640628620899862803482534211706798214808651";
const pi = number("3", DIGITS, { more: true, exact: "π" });
const nines: Reply = {
  ...number("", "", {}),
  huge: { count: "369693100", first: "42812477317574704803", last: "99359681422627177289" },
};

test("the display is as wide as the picture's", () => {
  assert.deepEqual([CELLS, LETTERS], [ANSWER.cells, ENTRY.letters]);
});

test("a number that fits is written out, with the mark of the language", () => {
  assert.equal(shown(number("896")), "896");
  assert.equal(shown(number("0", "3")), "0.3");
  assert.equal(shown(number("0", "3"), 0, false, "hu"), "0,3");
  assert.equal(shown(number("5", "", { sign: "−" })), "−5");
  assert.equal(shown(number("1234567890", "1")), "1234567890.1");
  for (const reply of [number("896"), number("1234567890", "1")]) assert.equal(answerLine(reply, false, 0, "en").most, 0);
});

test("an empty display shows a zero, as calculators do", () => {
  assert.equal(shown(null), "0");
});

test("a longer number begins at its beginning and goes along by whole places", () => {
  assert.equal(shown(pi), "3.1415926535…");
  assert.equal(shown(pi, 1), "◂4159265358…");
  assert.equal(shown(pi, 0, false, "hu"), "3,1415926535…");
  const long = number("12345678901234", "", { sign: "−" });
  assert.deepEqual([shown(long), shown(long, 1), shown(long, 4)], ["−123456789▸", "◂234567890▸", "◂5678901234"]);
  assert.equal(answerLine(long, false, 0, "en").most, 4);
  assert.deepEqual([shown(long, 99), shown(long, -3)], ["◂5678901234", "−123456789▸"], "there is no way past either end");
  const mark = number("262537412640768743", "999999999999250072597198185688", { more: true });
  assert.equal(shown(mark, 9), "◂40768743.99…");
  assert.equal(shown(mark, 7), "◂2640768743.…", "the mark belongs to the digit before it");
});

test("digits before the mark never look like the whole number when some of them are out of sight", () => {
  assert.equal(shown(number("933262154439441")), "9332621544▸");
  assert.equal(shown(number("262537412640768743", "9999", { more: true })), "2625374126▸");
  assert.equal(shown(number("12345678901")), "12345678901", "all of them are there");
  assert.equal(shown(number("12345678901", "5")), "12345678901.…", "and so are these: the mark is seen");
  assert.equal(shown(number("123456789012")), "1234567890▸");
  assert.equal(shown(number("123456789012"), 1), "◂3456789012");
  // Whatever place it is drawn to, the number of cells stays the same.
  const long = number("1234567890123456789", "25");
  for (let at = 0; at <= 10; at++) assert.equal([...shown(long, at)].filter((c) => !".…".includes(c)).length, CELLS, `at ${at}`);
});

test("what goes on without end is cut before the last digit that is known only when there is one more", () => {
  const { most } = answerLine(pi, false, 0, "en");
  assert.equal(most, 1 + DIGITS.length - CELLS);
  assert.ok(shown(pi, most).endsWith("8651…"));
});

test("every digit the display is given can be written in its segments", () => {
  for (const reply of [number("896"), pi, number("12345678901234", "", { sign: "−" })]) {
    for (const locale of ["en", "hu"] as const) assert.ok(segments(shown(reply, 0, false, locale).replace(/[◂▸]/g, " "), CELLS));
  }
});

test("a scientific number keeps its power of ten in sight while its digits go along", () => {
  assert.equal(shown(number("1", "", { e: -20 })), "1×10^−20");
  assert.equal(shown(number("9", "094947", { e: -13, sign: "−" })), "−9.094947×10^−13");
  const root = number("1", "41421356237309504880", { more: true, e: -20 });
  assert.equal(shown(root), "1.414213562373…×10^−20");
  assert.equal([...shown(root)].length, LETTERS);
  assert.equal(shown(root, 1), "…4142135623730…×10^−20");
  assert.equal(shown(root, 0, false, "hu"), "1,414213562373…×10^−20");
  assert.equal(shown(number("2", "335767660867164369", { more: true, e: -369693100 })), "2.33576…×10^−369693100");
});

test("a number too long to write out shows its beginning, its size and its end", () => {
  const { text, most } = answerLine(nines, false, 0, "en");
  assert.equal(text, "4.281247…×10^369693099");
  assert.equal([...text].length, LETTERS);
  assert.equal(shown(nines, most), "…27177289×10^369693099");
  assert.equal(shown({ ...nines, sign: "−" }), "−4.28124…×10^369693099");
  assert.equal(shown({ ...nines, huge: { last: "40828233401045865289" } }), "…40828233401045865289");
  // Where the size alone fills the line, all of it goes along.
  const tower: Reply = { ...nines, huge: { count: "381600854690147056244358827361", first: "22853676942295137030", last: "82488460983335387136" } };
  assert.equal(shown(tower), "2.2853676942295137030…");
  assert.ok(shown(tower, 1e9).endsWith("358827360"));
});

test("an exact form is written in letters, and goes along when it is longer than the line", () => {
  assert.equal(shown(number("0", "333", { more: true, exact: "1/3" }), 0, true), "1/3");
  assert.equal(shown(number("2", "414", { more: true, exact: "1 + √2" }), 0, true), "1 + √2");
  const long = number("0", "426", { sign: "−", more: true, exact: "(21 + 9 √2 − 35 √3) ÷ 63" });
  assert.equal(shown(long, 0, true), "(21+9 √2−35 √3)÷63", "without the air when that makes it fit");
  const longer = { ...long, exact: `π ÷ 1${"0".repeat(40)}` };
  assert.equal(shown(longer, 0, true), `π÷1${"0".repeat(18)}…`);
  assert.equal(shown(longer, 1e9, true), `…${"0".repeat(21)}`);
  assert.equal(shown(number("896"), 0, true), "896", "where there is none the digits stay");
});

test("words are said in the language", () => {
  assert.equal(shown({ kind: "no", entry: "1 ÷ 0", link: "1 ÷ 0" }), "no.");
  assert.equal(shown({ kind: "pardon", entry: "foo", link: "foo" }, 5, true, "hu"), "tessék?");
});

test("an entry shows its end, or the part around the caret", () => {
  const show = (text: string, start: number, end = start, first = 0) => {
    const line = entryLine(text, start, end, first);
    return [line.text, line.mark, line.first];
  };
  assert.deepEqual(show("128×7", 5), ["128×7", null, 0]);
  assert.deepEqual(show("128×7", 1), ["128×7", [1, 1], 0]);
  assert.deepEqual(show("128×7", 0, 5), ["128×7", [0, 4], 0]);
  assert.deepEqual(show("128×7", 1, 3), ["128×7", [1, 2], 0]);
  assert.deepEqual(show("", 0), ["", null, 0]);
  const long = "abcdefghijklmnopqrstuvwxyz";
  assert.deepEqual(show(long, 26), ["…fghijklmnopqrstuvwxyz", null, 4]);
  assert.deepEqual(show(long, 25, 25, 4), ["…fghijklmnopqrstuvwxyz", [21, 21], 4], "one step back moves nothing");
  assert.deepEqual(show(long, 5, 5, 4), ["…fghijklmnopqrstuvwxyz", [1, 1], 4]);
  assert.deepEqual(show(long, 4, 4, 4), ["…efghijklmnopqrstuvwx…", [1, 1], 3]);
  assert.deepEqual(show(long, 0, 0, 3), ["abcdefghijklmnopqrstu…", [0, 0], 0]);
  assert.deepEqual(show(long, 0, 26, 0), ["…fghijklmnopqrstuvwxyz", [0, 21], 4]);
  // Letters of two units are one letter here.
  assert.deepEqual(show("𝜋𝜋1", 4), ["𝜋𝜋1", [2, 2], 0]);
});

test("signs of a keyboard look like those of the keys", () => {
  assert.equal(entryLine("2*3-4–5·6", 9, 9, 0).text, "2×3−4−5×6");
  assert.equal(entryLine("2**3", 4, 4, 0).text, "2**3", "two of them are a power");
});

test("the tape prints rows of its own width, seven at most", () => {
  assert.deepEqual(entryRows("128 × 7"), ["128×7"]);
  assert.deepEqual(entryRows("5 mod 3"), ["5 mod 3"]);
  const rows = entryRows("1 + ".repeat(100) + "1");
  assert.equal(rows.length, 7);
  for (const row of rows) assert.equal([...row].length, TAPE.letters);
  assert.ok(rows.at(-1)!.endsWith("…"));
});

test("the tape groups the digits of what fits in a row", () => {
  const rows = (reply: Reply, locale: Locale = "en", exact = false) => answerRows(reply, exact, locale);
  assert.deepEqual(rows(number("896")), ["896"]);
  assert.deepEqual(rows(number("1234", "5678")), ["1,234.5678"]);
  assert.deepEqual(rows(number("1234", "5678"), "hu"), ["1234,5678"], "a Hungarian groups from five digits on");
  assert.deepEqual(rows(number("9999999800000001", "", { sign: "−" })), ["−9,999,999,800,000,001"]);
  assert.deepEqual(rows(number("9999999800000001"), "hu"), ["9 999 999 800 000 001"]);
  assert.deepEqual(rows(number("1".repeat(30))), ["1".repeat(25), "1".repeat(5)]);
});

test("the tape prints an endless number on seven rows, and a fraction on one, since it only repeats itself", () => {
  const long = number("3", DIGITS.repeat(3), { more: true, exact: "π" });
  const rows = answerRows(long, false, "en");
  assert.equal(rows.length, 7);
  assert.equal(rows[0], "3.14159265358979323846264");
  assert.equal(rows.join("").length, 7 * TAPE.letters);
  assert.ok(rows.join("").startsWith(`3.${DIGITS}`) && rows.at(-1)!.endsWith("…"));
  assert.deepEqual(answerRows(number("0", "3".repeat(200), { more: true, exact: "1/3" }), false, "en"), [`0.${"3".repeat(22)}…`]);
  assert.deepEqual(answerRows(number("0", "3".repeat(200), { more: true, exact: "1/3" }), true, "en"), ["1/3"]);
});

test("the tape prints everything else as well", () => {
  assert.deepEqual(answerRows({ kind: "no", entry: "1 ÷ 0", link: "" }, false, "hu"), ["nem."]);
  assert.deepEqual(answerRows(nines, false, "en"), ["42812477317574704803…", "…99359681422627177289", "369,693,100 digits"]);
  assert.deepEqual(answerRows({ ...nines, sign: "−" }, false, "hu"), ["−42812477317574704803…", "…99359681422627177289", "369 693 100 számjegy"]);
  assert.deepEqual(answerRows({ ...nines, huge: { last: "40828233401045865289" } }, false, "en"), ["…40828233401045865289"]);
  assert.deepEqual(answerRows(number("1", "5", { e: -20 }), false, "hu"), ["1,5×10^−20"]);
  const small = answerRows(number("1", "4142".repeat(60), { e: -20, more: true }), false, "en");
  assert.equal(small.length, 7);
  assert.ok(small.join("").endsWith("…×10^−20"));
  assert.equal(small.join("").length, 7 * TAPE.letters);
});

test("a million digits are as quick to show as ten", () => {
  const long = number("1", "4142135623".repeat(100_000), { more: true });
  const start = cpuUsage();
  for (let i = 0; i < 1000; i++) answerLine(long, false, i * 999, "en");
  const { user, system } = cpuUsage(start);
  assert.ok((user + system) / 1000 < 100, `${(user + system) / 1000} ms`);
});

test("the arrows of a number and its digits have a cell each", () => {
  const digits = "123456789012345678901234567890", reply = number(digits);
  for (const [at, ends] of [[0, [segments("1", 1)!.cells[0], RIGHT]], [5, [LEFT, RIGHT]], [99, [LEFT, segments("0", 1)!.cells[0]]]] as const) {
    const { text } = answerLine(reply, false, at, "en"), { cells, more } = segments(text, CELLS)!;
    assert.deepEqual([cells[0], cells.at(-1)], ends, text);
    assert.equal(more, false, "nothing has fallen off the end");
  }
});
