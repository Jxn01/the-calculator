// What happens when an entry wants more memory than any may have.
import assert from "node:assert/strict";
import { test } from "node:test";
import { WORKER, roots, start, works } from "./engine.mjs";

test("at the limit of a gigabyte there is an answer, and one to the next entry", () => {
  const engine = start();
  // Every bracket becomes a sum of 64 roots, each with a factor of 400 kB, and all have to wait for the innermost one.
  const parts = Array.from({ length: 45 }, (_, k) => `tanh(3^${1_999_910 + k}*(${roots(0, 8)})*(${roots(8, 16)}))`);
  const { kind } = engine.ask(parts.join("+(") + ")".repeat(44), 20, WORKER);
  assert.ok(["number", "much"].includes(kind), kind);
  works(engine);
  const size = engine.memory.buffer.byteLength / 2 ** 20;
  assert.ok(size > 1200, `the entry was no test, it took only ${size} MB`);
  assert.ok(size < 1500, `${size} MB`);
});
