// The command line of crates/num/examples/bench.rs, for its WebAssembly form: node bench.mjs bench.wasm time mul 1000
import { readFileSync, writeSync } from "node:fs";

const [file, command, name, digits] = process.argv.slice(2);
const engine = new WebAssembly.Instance(new WebAssembly.Module(readFileSync(file))).exports;

function give(bytes) {
  const address = engine.text(bytes.length);
  new Uint8Array(engine.memory.buffer, address >>> 0, bytes.length).set(bytes);
}

if (command === "answer") {
  give(readFileSync(0));
  const address = engine.answer_text() >>> 0;
  const answer = new Uint8Array(engine.memory.buffer, address, engine.text_length());
  for (let written = 0; written < answer.length;) written += writeSync(1, answer, written);
} else if (command === "time") {
  give(new TextEncoder().encode(name));
  engine.prepare_text(Number(digits));
  let fuel = 0;
  const time = (times) => {
    const start = process.hrtime.bigint();
    fuel = engine.run_times(times);
    return Number(process.hrtime.bigint() - start);
  };
  // The first calls run unoptimised code and pay for its optimisation.
  let first = time(1);
  for (let spent = first; spent < 1e8 && first < 1e8; spent += first) first = time(1);
  const times = Math.max(1, Math.ceil(5e6 / first));
  const rounds = Math.min(40, Math.max(3, Math.floor(4e8 / (first * times))));
  let best = Infinity;
  for (let round = 0; round < rounds; round++) best = Math.min(best, time(times));
  console.log(best / times, fuel);
}
