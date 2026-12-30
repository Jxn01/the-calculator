// What happens where there is little memory.
import assert from "node:assert/strict";
import { test } from "node:test";
import { entries, limited, roots, start, works } from "./engine.mjs";

test("a device with less memory gets answers too", () => {
  const kinds = {};
  for (const megabytes of [20, 40, 100, 300, 4096]) {
    const engine = start("en", limited(megabytes * 16));
    works(engine);
    for (const digits of [1000, 200_000]) {
      for (const entry of ["2^3000000", "205022!", "3^1999999*√2*√3", "π", "sin 1", "(√2)^(10^9)*√2-√3", "9^9^9", `3^1999999*(${roots(0, 20)})*(${roots(20, 40)})/3^1999999`]) {
        const { kind } = engine.ask(entry, digits, 3e8);
        assert.ok(["much", "number", "over"].includes(kind), `${megabytes} MB, ${digits} digits of ${entry}: ${kind}`);
        (kinds[megabytes] ??= []).push(kind);
        works(engine);
      }
    }
  }
  const count = (megabytes) => kinds[megabytes].filter((kind) => kind === "number").length;
  assert.ok(0 < count(20) && count(20) < count(4096), JSON.stringify(kinds));
});

test("little memory is no danger, whatever is asked", () => {
  const engine = start("en", limited(18 * 16));
  for (const entry of entries(10_000, 7)) assert.ok(engine.ask(entry, 20, 1e5).kind, entry);
  works(engine);
});
