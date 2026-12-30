import assert from "node:assert/strict";
import { test } from "node:test";
import { Core, type Exports } from "../src/wasm.ts";
import { echo } from "./echo.ts";

test("text goes in and comes out as UTF-8, through memory that moves on every call", () => {
  const core = new Core(new WebAssembly.Instance(echo()).exports, "en");
  for (const entry of ["2 ÷ 3", "√2 + π", "𝜋 — tessék?", "x".repeat(10_000)]) {
    const reply = { kind: "pardon", entry, link: entry };
    assert.deepEqual(core.eval(JSON.stringify(reply), 10, 1000), reply);
  }
});

test("the language, the digits and the budget reach the engine", () => {
  const seen: unknown[] = [];
  const memory = new WebAssembly.Memory({ initial: 1 });
  const answer = new TextEncoder().encode('{"kind":"no","entry":"","link":""}');
  const exports: Exports = {
    memory,
    alloc: (len) => {
      seen.push(len);
      return 8;
    },
    eval: (...asked) => {
      seen.push(asked);
      new Uint8Array(memory.buffer, 1024).set(answer);
      return 1024;
    },
    out_len: () => answer.length,
    reset: () => seen.push("reset"),
  };
  const core = new Core({ ...exports }, "hu");
  core.eval("1÷0", 50, 1e6);
  core.reset();
  new Core({ ...exports }, "en").eval("1", 7, 2e10);
  assert.deepEqual(seen, [4, [8, 4, 1, 50, 1e6], "reset", 1, [8, 1, 0, 7, 2e10]]);
});
