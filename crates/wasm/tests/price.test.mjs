// How long the engine takes for what it is allowed to spend.
import assert from "node:assert/strict";
import { test } from "node:test";
import { start, works } from "./engine.mjs";

/** The milliseconds that the processor worked, so that it does not matter what else the computer has to do, and the kind of reply. */
function time(entry, budget) {
  const engine = start();
  works(engine);
  const before = process.cpuUsage();
  const { kind } = engine.ask(entry, 20, budget);
  const { user, system } = process.cpuUsage(before);
  return [(user + system) / 1000, kind];
}

const many = (count, sign, one) => Array.from({ length: count }, (_, index) => one(index)).join(sign);
/** Factorials of numbers of so many digits that differ in the last ones only, in turns above the line and below it. */
const long = (count, digits, below = "/") => `1${Array.from({ length: count }, (_, index) => `${index % 2 ? below : "*"}(10^${digits}+${index * 10 ** 5 + 1})!`).join("")}`;

test("a unit is worth about the same whatever it is spent on", () => {
  const budget = 2e7;
  // Each of these uses up the budget, in steps that are small beside it.
  const kinds = {
    "long numbers": "sin(10^999999)",
    "numbers of a few limbs": "(12!)! mod 347502517455024787050129344604",
    "machine words": "500000000! mod 1000000007",
    "common factors": many(4000, "+", (index) => `1/${2 * index + 3}`),
    "short sums": many(20000, "+", (index) => index % 10),
    "short functions": many(4000, "+", (index) => `sin ${index}`),
    "short roots": many(2000, "+", (index) => `√${10 ** 15 + index}`),
    "forms": "((ln 0.3/ln 10)^20+π)^40/((ln 0.7/ln 10)^20+e)^30",
    "powers of sums": many(1000, "+", (index) => `(sin 1+cos ${index + 2})^9`),
    "powers of powers": many(2000, "*", (index) => `${2 * index + 3}^(10^9+${index})`),
    "long factorials": long(200, 9999),
  };
  const nanoseconds = Object.entries(kinds).map(([name, entry]) => {
    const tries = Array.from({ length: 5 }, () => time(entry, budget));
    for (const [, kind] of tries) assert.equal(kind, "over", name);
    return [name, (Math.min(...tries.map(([taken]) => taken)) * 1e6) / budget];
  });
  const said = nanoseconds.map(([name, each]) => `${name}: ${each.toFixed(2)} ns`).join(", ");
  const each = nanoseconds.map(([, each]) => each);
  assert.ok(Math.max(...each) < 4 * Math.min(...each), said);
  if (process.env.SAY) console.log(said);
});

test("no reply takes much longer than its budget is worth", () => {
  const budget = 4e8;
  const [worth, kind] = time("sin(10^999999)", budget);
  assert.equal(kind, "over");
  // No two of them are near each other, so that there is nothing to divide.
  const factorials = Array.from({ length: 1700 }, (_, index) => `${10 ** 9 + index * 10 ** 5}!`);
  const entries = [
    factorials.join("*"),
    factorials.map((factorial, index) => (index % 2 ? "/" : "*") + factorial).join("").slice(1),
    long(100, 99999, "*") + "*9^9^9".repeat(1000),
    long(100, 99999) + "*9^9^9".repeat(1000),
    // Bases that are alike but for the first digits.
    `(${many(100, "*", (index) => `(${2 * index + 257}*2^33000+1)^(9^9^9)`)}+1)^16`,
  ];
  for (const entry of entries) {
    const [taken] = time(entry, budget);
    if (process.env.SAY) console.log(`${(taken / worth).toFixed(1)} budgets: ${entry.slice(0, 40)}`);
    assert.ok(taken < 3 * worth, `${taken.toFixed()} ms, and the budget is worth ${worth.toFixed()} ms: ${entry.slice(0, 40)}`);
  }
});
