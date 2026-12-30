// The engine the page has, asked the way the page asks it, with the command line of calc-cli.
import { readFileSync } from "node:fs";
import { Core } from "../../web/src/wasm.ts";

const [file, locale = "en", digits = 50, budget = 2e10] = process.argv.slice(2);
const core = new Core(new WebAssembly.Instance(new WebAssembly.Module(readFileSync(file))).exports, locale);
// `readline` would end a line at more characters than the line feed.
const entries = readFileSync(0, "utf8").split("\n").slice(0, -1);
try {
  for (const entry of entries) process.stdout.write(`${JSON.stringify(core.eval(entry, Number(digits), Number(budget)))}\n`);
} catch (error) {
  console.error(String(error)); // without the trace, which is longer than what is kept of it
  process.exitCode = 1;
}
