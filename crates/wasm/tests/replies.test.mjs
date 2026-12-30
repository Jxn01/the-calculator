// What the engine answers, and that it goes on after everything.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { PAGE, WORKER, module, start, works } from "./engine.mjs";

test("the module needs nothing from outside and offers only what the page uses", () => {
  assert.deepEqual(WebAssembly.Module.imports(module), []);
  const names = WebAssembly.Module.exports(module).map(({ name }) => name);
  assert.deepEqual(names.sort(), ["alloc", "eval", "memory", "out_len", "reset"]);
});

test("whole replies", () => {
  const engines = { en: start("en"), hu: start("hu") };
  const lines = readFileSync(new URL("../../calc/tests/replies.tsv", import.meta.url), "utf8").split("\n");
  const cases = lines.filter((line) => line && !line.startsWith("#")).map((line) => line.split("\t"));
  assert.ok(cases.length > 100);
  for (const [locale, digits, entry, reply] of cases) {
    assert.deepEqual(engines[locale].ask(entry, Number(digits), WORKER), JSON.parse(reply), `${locale} ${entry}`);
  }
});

test("long and deep entries", () => {
  const engine = start();
  assert.equal(engine.ask("1+".repeat(4999) + "1", 20, WORKER).int, "5000");
  assert.equal(engine.ask("9".repeat(10_000)).int, "9".repeat(10_000));
  assert.equal(engine.ask("9^".repeat(150) + "9", 20, WORKER).kind, "number");
  for (const open of ["(", "√", "-", "sin(", "2^(", "(1+", "|"]) {
    for (const text of [open.repeat(5000), `${open.repeat(5000)}1${")".repeat(5000)}`, open.repeat(100_000)]) {
      assert.ok(engine.ask(text).kind, `${text.length} of ${open}`);
      works(engine);
    }
  }
});

test("text that is no text", () => {
  const { exports } = new WebAssembly.Instance(module);
  for (const bytes of [[0xff, 0xfe, 0x31], [0xe2, 0x88], [0], [0xf0, 0x9f, 0x98, 0x80], []]) {
    const at = exports.alloc(bytes.length);
    new Uint8Array(exports.memory.buffer, at, bytes.length).set(bytes);
    const out = exports.eval(at, bytes.length, 0, 20, PAGE);
    const reply = new TextDecoder("utf-8", { fatal: true }).decode(new Uint8Array(exports.memory.buffer, out, exports.out_len()));
    assert.ok(["pardon", "unfinished"].includes(JSON.parse(reply).kind), reply);
  }
});

// Many a search ends for want of budget. That must not look as if there were nothing to find, or the page would not ask its worker.
test("with a larger budget an answer stays the same", () => {
  const sums = ["e+√(π+1)", "√(1/3+ln 3)+ln 5", "2-√(ln 7+1)", "8+ln 30"];
  const writings = [
    (x) => `(${x})^4*(${x})^5/(${x})^3=(${x})^6`,
    (x) => `√((${x})^10)>=-(${x})^5`,
    (x) => `exp((${x})^6/(${x})^3)<=exp((${x})^3)`,
    (x) => `1/(${x})-1/(${x}+1)-1/((${x})*(${x}+1))`,
    (x) => `tan((${x})^2*(${x}))=tan((${x})^3+10^(-1100))`,
  ];
  const others = [
    "sin((30*(tan(π/8)/(√2-1)))°)",
    "tan(tan(π/8)/(√2-1)*(π/2))",
    "cosh(∛(7+5√2)-(1+√2))>1",
    "√2/((9^9)!-5)<(9^9^9+1-2^(10^9))/(9^9^9+2)-1",
    "1/exp(7427580262755)=ln π",
    "(π+(-10^(-1083)))^2-π^2",
    "1/(1-9^9^9/(9^9^9+1))",
  ];
  const entries = [...sums.flatMap((x) => writings.map((write) => write(x))), ...others];
  const engine = start();
  let over = 0;
  for (const entry of entries) {
    const ask = (budget) => {
      engine.reset();
      return engine.ask(entry, 30, budget);
    };
    const last = ask(WORKER);
    assert.ok(!["over", "cant"].includes(last.kind), `${entry}: ${last.kind}`);
    for (let budget = 1e5; budget < 3e8; budget *= 1.5) {
      const reply = ask(budget);
      if (reply.kind === "over") over++;
      else assert.deepEqual(reply, last, `${entry} with ${budget.toFixed()} units`);
    }
  }
  assert.ok(over > 100, `the budgets were too large to test anything: ${over}`);
});

test("an answer after every kind of failure", () => {
  const engine = start();
  const failures = {
    "": "unfinished", "2+": "unfinished", "2 2 ? 2": "pardon", "1/0": "no", "ln(-1)": "notyet", "sin(9^9^9)": "much", "99999!": "over", "2=3": "false",
  };
  for (const [entry, kind] of Object.entries(failures)) {
    assert.equal(engine.ask(entry).kind, kind, entry);
    works(engine);
  }
});
