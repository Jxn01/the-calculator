// Asking the engine: first on the page's own thread, and in a worker when that would take too long.
import type { Kind, Locale, Reply } from "./reply.ts";
import { Core, type Evaluator } from "./wasm.ts";
import type { Job, Message, Setup } from "./worker.ts";

/** Work units the page's own thread may spend on one entry before a worker takes over. */
export const OWN_BUDGET = 2_000_000;

export type Helper = Pick<Worker, "postMessage" | "terminate" | "onmessage" | "onerror" | "onmessageerror">;

/** What the engine needs from the browser. */
export interface Parts {
  /** Brings the engine's code here. The answer is whether it arrived. */
  fetch(): Promise<boolean>;
  /** Starts a fresh engine from it, on the page's own thread. */
  start(): Promise<Evaluator>;
  /** Starts a worker that will answer one entry. */
  spawn(): Helper;
  /** Runs something once the page has nothing better to do. */
  idle(work: () => void): void;
}

interface Question extends Job {
  onReply: (reply: Reply) => void;
  /** Whether the engine has been given this question. */
  put: boolean;
  /** Whether a worker has failed to start on it. */
  failed: boolean;
  /** What was answered so far. `over` is no answer. */
  said: Kind | null;
  /** How the engine read the entry, or the entry as typed until it has. */
  read: Pick<Reply, "entry" | "link">;
}

/** A worker, and whether it has shown a sign of life. */
interface Hand {
  helper: Helper;
  started: boolean;
}

export class Engine {
  /** Resolves when the engine has arrived, or cannot be had for now. */
  readonly here: Promise<void>;
  #parts: Parts;
  #core: Evaluator | null = null;
  #loading = false;
  #newest: Question | null = null;
  /** The worker busy with the newest question. */
  #running: Hand | null = null;
  #waiting: Hand | null = null;

  constructor(parts: Parts) {
    this.#parts = parts;
    this.here = this.#load();
  }

  /**
   * Asks for an entry and drops every earlier question. A first reply always comes before this returns.
   * If it is `over`, the answer follows by itself, and as long as it is `flowing` ever more of its digits. Otherwise ask again to get more digits.
   * When more digits of a number cannot be had, nothing more is said, so that the number stays.
   */
  ask(entry: string, digits: number, onReply: (reply: Reply) => void): void {
    this.#running?.helper.terminate();
    this.#running = null;
    const same = this.#newest?.entry === entry ? this.#newest : null;
    const said = same?.said === "number" ? "number" : null;
    const read = same?.read ?? { entry, link: "" };
    const question: Question = { entry, digits, onReply, put: false, failed: false, said, read };
    this.#newest = question;
    if (this.#core) {
      this.#put(this.#core, question);
    } else {
      void this.#load();
      this.#say("over");
    }
  }

  /** Whether the newest question is still being answered, so that more comes by itself and asking again would only begin anew. */
  get flowing(): boolean {
    return !this.#core || this.#running !== null;
  }

  async #load(): Promise<void> {
    if (this.#loading) return;
    this.#loading = true;
    const here = await this.#parts.fetch().catch(() => false);
    this.#core = here ? await this.#parts.start().catch(() => null) : null;
    this.#loading = false;
    if (this.#core) this.#parts.idle(() => this.#prepare());
    if (!this.#newest || this.#newest.put) return;
    if (this.#core) this.#put(this.#core, this.#newest);
    else this.#say(here ? "much" : "offline");
  }

  #put(core: Evaluator, question: Question): void {
    question.put = true;
    let reply: Reply | null = null;
    try {
      reply = core.eval(question.entry, question.digits, OWN_BUDGET);
      if (reply.kind === "over") core.reset();
    } catch {
      // An engine that stopped halfway cannot be trusted with the next entry.
      this.#core = null;
      void this.#load();
    }
    if (reply) this.#tell(reply);
    else this.#say("over");
    if (!reply || reply.kind === "over") this.#hand(question);
  }

  /** Passes a reply on to whoever asked the newest question. */
  #tell(reply: Reply): void {
    const question = this.#newest;
    if (!question) return;
    if (reply.link) question.read = { entry: reply.entry, link: reply.link };
    if (reply.kind !== "over") {
      // A failure that comes after an answer does not take it back.
      if (question.said && reply.kind !== "number") return;
      question.said = reply.kind;
    }
    question.onReply(reply.link ? reply : { ...reply, ...question.read });
  }

  /** Answers in the engine's place. */
  #say(kind: "over" | "much" | "offline"): void {
    if (this.#newest) this.#tell({ kind, entry: this.#newest.entry, link: "" });
  }

  #hand(question: Question): void {
    // The reply before this may have led to a new question.
    if (question !== this.#newest) return;
    this.#running = this.#waiting ?? this.#spawn();
    this.#waiting = null;
    if (!this.#running) return this.#retry(question, "much");
    this.#running.helper.postMessage({ entry: question.entry, digits: question.digits } satisfies Job);
    this.#parts.idle(() => this.#prepare());
  }

  /** After a worker that did not start: one more, and then the entry is too much for this device, or the worker's file cannot be had. */
  #retry(question: Question, why: "much" | "offline"): void {
    if (question.failed) return this.#say(why);
    question.failed = true;
    this.#hand(question);
  }

  #prepare(): void {
    this.#waiting ??= this.#spawn();
  }

  #spawn(): Hand | null {
    let helper: Helper;
    try {
      helper = this.#parts.spawn();
    } catch {
      return null;
    }
    const hand: Hand = { helper, started: false };
    helper.onmessage = ({ data }: MessageEvent<Message>) => {
      hand.started = true;
      if (hand === this.#running && data !== "ready") this.#tell(data);
    };
    // An error in a worker that runs comes with a message, and one that nothing could be fetched for has none.
    helper.onerror = ({ message }) => this.#lose(hand, message === undefined ? "offline" : "much");
    helper.onmessageerror = () => { hand.started = false; this.#lose(hand, "much"); };
    return hand;
  }

  /** A worker is gone, or cannot be understood. */
  #lose(hand: Hand, why: "much" | "offline"): void {
    hand.helper.terminate();
    if (hand === this.#waiting) this.#waiting = null;
    if (hand !== this.#running || !this.#newest) return;
    this.#running = null;
    if (hand.started) this.#say(why);
    else this.#retry(this.#newest, why);
  }
}

/** The real parts. Every worker gets the module the page itself loaded, so the two never differ. */
export function browser(wasmUrl: string, workerUrl: string, locale: Locale): Parts {
  let module: WebAssembly.Module;
  return {
    async fetch() {
      try {
        // The page has asked for it ahead of everything else. All browsers take that one, and do not fetch it again, only when it is asked for in just this way.
        module ??= await WebAssembly.compileStreaming(fetch(wasmUrl, { mode: "no-cors", credentials: "include" }));
        return true;
      } catch (error) {
        // A connection that fails or breaks is a TypeError. Any other error means that the code is here and does not compile, which `start` reports.
        return !(error instanceof TypeError);
      }
    },
    async start() {
      return new Core((await WebAssembly.instantiate(module)).exports, locale);
    },
    spawn() {
      const helper = new Worker(workerUrl, { type: "module" });
      helper.postMessage({ module, locale } satisfies Setup);
      return helper;
    },
    idle(work) {
      if (typeof requestIdleCallback === "function") requestIdleCallback(work);
      else setTimeout(work, 200);
    },
  };
}
