// What the tests of the built engine share. They ask it the way the page asks. ENGINE says which file it is.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { Core } from "../../../web/src/wasm.ts";

const bytes = readFileSync(process.env.ENGINE);
export const module = new WebAssembly.Module(bytes);
/** What the page spends itself, and what its worker does. */
export const PAGE = 2e6;
export const WORKER = 2e10;

export function start(locale = "en", from = module) {
  const { exports } = new WebAssembly.Instance(from);
  const core = new Core(exports, locale);
  return {
    memory: exports.memory,
    reset: () => core.reset(),
    ask: (entry, digits = 20, budget = PAGE) => core.eval(entry, digits, budget),
  };
}

export const works = (engine) => assert.equal(engine.ask("1+1").int, "2");

/** The same module with a memory that ends after so many pages. */
export function limited(pages) {
  const number = (value) => (value < 128 ? [value] : [(value % 128) + 128, ...number(value >> 7)]);
  let at = 8;
  const read = () => {
    let value = 0;
    for (let shift = 0; ; shift += 7) {
      const byte = bytes[at++];
      value |= (byte & 127) << shift;
      if (byte < 128) return value;
    }
  };
  for (;;) {
    const [begin, id] = [at, bytes[at++]];
    const length = read();
    if (id === 5) {
      const [count, flags, least] = [read(), read(), read()];
      assert.deepEqual([count, flags], [1, 0]);
      const section = [1, 1, ...number(least), ...number(pages)];
      return new WebAssembly.Module(Buffer.concat([bytes.subarray(0, begin), Buffer.from([5, section.length, ...section]), bytes.subarray(at)]));
    }
    at += length;
  }
}

/** The first prime numbers. */
export function primes(count) {
  const found = [];
  for (let n = 2; found.length < count; n++) if (found.every((prime) => n % prime)) found.push(n);
  return found;
}

export const roots = (from, to) => primes(to).slice(from).map((prime) => `√${prime}`).join("+");

/** Numbers that look random and are the same every time. */
function random(seed) {
  let state = seed;
  return (limit) => {
    state = Math.imul(state ^ (state >>> 15), 0x2c1b3c6d) + 0x6d2b79f5 | 0;
    const mixed = Math.imul(state ^ (state >>> 12), 0x297a2d39);
    return ((mixed ^ (mixed >>> 15)) >>> 0) % limit;
  };
}

const PIECES = [
  ..."0123456789", ..."0123456789", ..."+-*/^!%()()√π=<>,. |", "10^", "^2", "^9^9", "sin(", "cos ", "tan(", "asin(", "atan ", "ln(", "lg ", "log(", "exp(", "abs ",
  "sqrt(", "root(", " mod ", "e", "pi", "°", "×", "÷", "−", "≤", "≠", "≈", "(1+√5)/2", "!!", "0.1", "999999", "x", "?", "é", "\u{1f600}",
];

export function entries(count, seed) {
  const pick = random(seed);
  const pieces = () => Array.from({ length: 1 + pick(12) }, () => PIECES[pick(PIECES.length)]).join("");
  // Most jumbled entries are not understood; put together by rule they are.
  const whole = (depth) => {
    if (depth === 0) return ["7", "2", "0.5", "π", "e", "10", "3", "1/3", "√2", "100"][pick(10)];
    const [a, b] = [whole(depth - 1), whole(pick(depth))];
    return [`(${a}+${b})`, `(${a}-${b})`, `(${a}*${b})`, `(${a}/${b})`, `(${a})^(${b})`, `√(${a})`, `sin(${a})`, `ln(${a})`, `(${a})!`, `(${a}) mod (${b})`, `atan(${a})`,
      `exp(${a})`][pick(12)];
  };
  return Array.from({ length: count }, () => (pick(2) ? pieces() : whole(1 + pick(3))));
}

/** Asks all of them twice, on one instance. */
export function leavesNothingBehind(asked) {
  const engine = start();
  const seen = {};
  const sizes = [];
  for (let round = 0; round < 2; round++) {
    for (const entry of asked) {
      let reply;
      try {
        reply = engine.ask(entry, 20, 1e5);
      } catch (error) {
        throw new Error(`${JSON.stringify(entry)}: ${error}`);
      }
      seen[reply.kind] = (seen[reply.kind] ?? 0) + 1;
    }
    sizes.push(engine.memory.buffer.byteLength);
  }
  // The same entries again fit into the same memory.
  assert.equal(sizes[1], sizes[0]);
  for (const kind of ["number", "pardon", "unfinished", "no", "notyet", "much", "over", "true", "false"]) assert.ok(seen[kind] > 0, `${kind} never came: ${JSON.stringify(seen)}`);
  works(engine);
}
