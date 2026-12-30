// What becomes of text from elsewhere on its way through the entry line, which has no line breaks and no tabs, into the engine, to which they mean something.
import assert from "node:assert/strict";
import { test } from "node:test";
import { Entry } from "../../../web/src/entry.ts";
import { start } from "./engine.mjs";

const engine = start();
/** The answer after each of these was pasted or typed, one after the other. */
function answer(...parts) {
  const entry = new Entry("en");
  for (const part of parts) entry.insert(part);
  const { kind, sign = "", int, frac } = engine.ask(entry.question);
  return kind === "number" ? sign + int + (frac ? `.${frac}` : "") : kind;
}

test("two numbers with a line break or a tab between them do not become one", () => {
  // A fraction as Chrome copies it from a page, two cells of a table, a column, and cells that hold groups of digits.
  for (const text of ["7\n100", "12\t345", "7\r\n100", "7 \n100", "7\n 100", "7\v100", "7\f100", "7\u0085100", "1\n000\n000", "1 234\t567", "1.5\t250", "1+7\n100"]) {
    assert.equal(answer(text), "pardon", JSON.stringify(text));
    assert.equal(engine.ask(text).kind, "pardon", `${JSON.stringify(text)}, by the engine alone`);
  }
  // The other way round: a space does group digits.
  assert.equal(answer("7 100"), "7100");
});

test("a line break or a tab anywhere else does no harm", () => {
  const same = { "12 +\n3": "15", "12\n+ 3": "15", "12\n+\n3": "15", "7\nmod\n3": "1", "sin\n0": "0", "(\n2\n)\t× 3": "6", "2\n^3": "8", "5\n!": "120" };
  for (const [text, value] of Object.entries(same)) assert.equal(answer(text), value, JSON.stringify(text));
});

test("one at the end of what is pasted, as a copied cell has it, parts nothing", () => {
  assert.equal(answer("345\n"), "345");
  assert.equal(answer("\r\n345\t"), "345");
  assert.equal(answer("345\r\n", "6"), "3456");
  assert.equal(answer("12+", "345\n", "×2"), "702");
  assert.equal(answer("1 234\n", "+1"), "1235");
});
