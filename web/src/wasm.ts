// The one place that talks to the WebAssembly module: UTF-8 in, a JSON reply out.
import type { Locale, Reply } from "./reply.ts";

/** What the module offers. Pointers and lengths are bytes in `memory`. */
export interface Exports {
  memory: WebAssembly.Memory;
  alloc(len: number): number;
  eval(ptr: number, len: number, locale: number, digits: number, budget: number): number;
  out_len(): number;
  reset(): void;
}

export interface Evaluator {
  eval(entry: string, digits: number, budget: number): Reply;
  /** Lets go of the last value, which is otherwise kept so that more of its digits come cheaply. */
  reset(): void;
}

export class Core implements Evaluator {
  #wasm: Exports;
  #locale: number;

  constructor(exports: WebAssembly.Exports, locale: Locale) {
    this.#wasm = exports as unknown as Exports;
    this.#locale = locale === "hu" ? 1 : 0;
  }

  eval(entry: string, digits: number, budget: number): Reply {
    const { memory, alloc, eval: evaluate, out_len } = this.#wasm;
    const text = new TextEncoder().encode(entry);
    const at = alloc(text.length);
    // Any call may grow the memory, which detaches its buffer, so the buffer is looked up again each time.
    new Uint8Array(memory.buffer, at, text.length).set(text);
    const out = evaluate(at, text.length, this.#locale, digits, budget);
    return JSON.parse(new TextDecoder().decode(new Uint8Array(memory.buffer, out, out_len())));
  }

  reset(): void {
    this.#wasm.reset();
  }
}
