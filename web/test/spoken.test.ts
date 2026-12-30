import assert from "node:assert/strict";
import { test } from "node:test";
import type { Reply } from "../src/reply.ts";
import { spoken } from "../src/spoken.ts";

const number = (rest: Partial<Reply>): Reply => ({ kind: "number", entry: "x", link: "x", sign: "", int: "0", frac: "", more: false, ...rest });
const both = (reply: Reply, exact = false): string[] => [spoken(reply, exact, "en"), spoken(reply, exact, "hu")];

test("a number is said with the mark and the minus of its language", () => {
  assert.deepEqual(both(number({ int: "896" })), ["896", "896"]);
  assert.deepEqual(both(number({ sign: "−", int: "3", frac: "25" })), ["minus 3.25", "mínusz 3,25"]);
});

test("after twenty digits it goes on without being said", () => {
  assert.deepEqual(both(number({ int: "0", frac: "3".repeat(200), more: true })), [`0.${"3".repeat(19)} and so on`, `0,${"3".repeat(19)} és így tovább`]);
  assert.deepEqual(both(number({ int: "0", frac: "3333", more: true })), ["0.3333 and so on", "0,3333 és így tovább"]);
  assert.equal(spoken(number({ int: "1", frac: "2".repeat(19) }), false, "en"), `1.${"2".repeat(19)}`);
  assert.equal(spoken(number({ int: "1", frac: "2".repeat(20) }), false, "en"), `1.${"2".repeat(19)} and so on`);
  assert.equal(spoken(number({ int: "1".repeat(20) }), false, "en"), "1".repeat(20));
  // No mark is left over at the end.
  assert.equal(spoken(number({ int: "1".repeat(20), frac: "5" }), false, "en"), `${"1".repeat(20)} and so on`);
});

test("a whole number that is not said to its end is not taken for a smaller one", () => {
  assert.deepEqual(both(number({ int: "7".repeat(21) })), [`${"7".repeat(20)} and so on, 21 digits`, `${"7".repeat(20)} és így tovább, 21 számjegy`]);
  assert.deepEqual(both(number({ int: undefined, frac: undefined, more: undefined, huge: { count: "369693100", first: "42812477317574704803", last: "24178922637889045865" } } as Partial<Reply>)),
    ["42812477317574704803 and so on, 369693100 digits", "42812477317574704803 és így tovább, 369693100 számjegy"]);
  assert.deepEqual(both(number({ sign: "−", huge: { last: "24178922637889045865" } })), ["a negative number that ends in 24178922637889045865", "egy negatív szám, amelynek a vége 24178922637889045865"]);
});

test("a power of ten is said as one", () => {
  assert.deepEqual(both(number({ int: "2", frac: "5", e: -13 })), ["2.5 times ten to the power of minus 13", "2,5 szorozva tíz hatványával, a kitevő mínusz 13"]);
  assert.equal(spoken(number({ int: "1", frac: "3".repeat(30), more: true, e: 40 }), false, "en"), `1.${"3".repeat(19)} and so on, times ten to the power of 40`);
});

test("the exact form is said when it is the one that is shown, and not beyond its twentieth digit", () => {
  assert.deepEqual(both(number({ int: "0", frac: "4142", more: true, exact: "√2 − 1" }), true), ["√2 minus 1", "√2 mínusz 1"]);
  assert.equal(spoken(number({ exact: `1/${"3".repeat(25)}` }), true, "en"), `1/${"3".repeat(19)} and so on`);
  assert.equal(spoken(number({ int: "7" }), true, "en"), "7");
});

test("words are said as they stand on the display", () => {
  assert.deepEqual(both({ kind: "no", entry: "1÷0", link: "1/0" }), ["no.", "nem."]);
});
