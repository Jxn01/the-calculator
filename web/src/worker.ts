// The background worker. It is given the engine, then one entry, sends replies for it, and ends.
import type { Locale, Reply } from "./reply.ts";
import { Core, type Evaluator } from "./wasm.ts";

/** Work units for one reply. More than this is "too much". */
export const WORKER_BUDGET = 20_000_000_000;
/** Digits stop coming here by themselves. */
export const MOST_DIGITS = 1_000_000;

export interface Setup {
  module: WebAssembly.Module;
  locale: Locale;
}

export interface Job {
  entry: string;
  digits: number;
}

/** What a worker sends: `ready` once it has its engine, and then replies. */
export type Message = Reply | "ready";

/** Sends the first digits, then twice as many each time, until there are no more to be had. */
export function stream(core: Evaluator, { entry, digits }: Job, send: (reply: Reply) => void): void {
  for (let wanted = digits; ; wanted = Math.min(Math.max(2 * wanted, 1), MOST_DIGITS)) {
    const reply = core.eval(entry, wanted, WORKER_BUDGET);
    // There is no larger budget to ask again with, so running out of this one is an answer.
    send(reply.kind === "over" ? { ...reply, kind: "much" } : reply);
    if (!reply.more || wanted >= MOST_DIGITS) return;
  }
}

const send = (message: Message) => self.postMessage(message);
let core: Core;

self.onmessage = ({ data }: MessageEvent<Setup | Job>) => {
  if ("module" in data) {
    core = new Core(new WebAssembly.Instance(data.module).exports, data.locale);
    send("ready");
    return;
  }
  try {
    stream(core, data, send);
  } catch {
    // The engine only stops halfway when memory runs out.
    send({ kind: "much", entry: data.entry, link: "" });
  }
  self.close();
};

self.onmessageerror = () => {
  // Uncaught, so that the page sees a worker that did not start.
  throw new Error("The engine did not arrive.");
};
