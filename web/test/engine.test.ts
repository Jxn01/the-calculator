import assert from "node:assert/strict";
import { test } from "node:test";
import { browser, Engine, type Helper, OWN_BUDGET } from "../src/engine.ts";
import type { Kind, Reply } from "../src/reply.ts";
import { type Shown, show } from "../src/voice.ts";
import type { Evaluator } from "../src/wasm.ts";
import { ECHO } from "./echo.ts";

const reply = (kind: Kind, entry: string, frac = ""): Reply =>
  kind === "number" ? { kind, entry, link: entry, sign: "", int: "0", frac, more: true } : { kind, entry, link: entry };

/** A worker that says something only when the test makes it. */
class FakeHelper implements Helper {
  onmessage: Helper["onmessage"] = null;
  onerror: Helper["onerror"] = null;
  onmessageerror: Helper["onmessageerror"] = null;
  jobs: { entry: string; digits: number }[] = [];
  ended = false;
  postMessage(job: { entry: string; digits: number }) {
    this.jobs.push(job);
  }
  terminate() {
    this.ended = true;
  }
  says(data: Reply | "ready") {
    this.onmessage?.call(this as never, { data } as MessageEvent);
  }
  dies() {
    this.onerror?.call(this as never, { message: "unreachable" } as ErrorEvent);
  }
  /** Its file did not come: browsers tell of that without a message. */
  misses() {
    this.onerror?.call(this as never, {} as ErrorEvent);
  }
  garbles() {
    this.onmessageerror?.call(this as never, {} as MessageEvent);
  }
}

/** An engine whose own thread finds an entry with "!" too heavy, trips over one with "~", and over one with "≈" when many digits are wanted. */
class Bench {
  helpers: FakeHelper[] = [];
  resting: (() => void)[] = [];
  evaluated: [string, number, number][] = [];
  loads = 0;
  resets = 0;
  noWorkers = false;
  offline: boolean;
  noMemory = false;
  core: Evaluator = {
    eval: (entry, digits, budget) => {
      this.evaluated.push([entry, digits, budget]);
      if (entry.includes("~") || (entry.includes("≈") && digits > 5)) throw new Error("unreachable");
      return entry.includes("!") ? reply("over", entry) : reply("number", entry, "3".repeat(digits));
    },
    reset: () => void this.resets++,
  };
  engine: Engine;

  constructor(offline = false) {
    this.offline = offline;
    this.engine = new Engine({
      fetch: async () => {
        this.loads++;
        return !this.offline;
      },
      start: async () => {
        if (this.noMemory) throw new Error("out of memory");
        return this.core;
      },
      spawn: () => {
        if (this.noWorkers) throw new Error("no workers here");
        const helper = new FakeHelper();
        this.helpers.push(helper);
        return helper;
      },
      idle: (work) => void this.resting.push(work),
    });
  }

  static async ready(): Promise<Bench> {
    const bench = new Bench();
    await settle();
    bench.rest();
    return bench;
  }
  rest() {
    for (const work of this.resting.splice(0)) work();
  }
  ask(entry: string, digits = 5): string[] {
    const heard: string[] = [];
    this.engine.ask(entry, digits, (r) => heard.push(`${r.kind} ${r.entry} ${r.frac ?? ""}`.trim()));
    return heard;
  }
  helper(n: number): FakeHelper {
    const helper = this.helpers[n];
    if (!helper) throw new Error(`there is no worker ${n}`);
    return helper;
  }
}

const settle = () => new Promise<void>((done) => void setTimeout(done, 0));

test("a light entry is answered at once, on the page's own thread", async () => {
  const bench = await Bench.ready();
  assert.deepEqual(bench.ask("1÷3"), ["number 1÷3 33333"]);
  assert.deepEqual(bench.evaluated, [["1÷3", 5, OWN_BUDGET]]);
  assert.deepEqual(bench.helper(0).jobs, []);
});

test("a heavy entry goes to the waiting worker, and its digits stream in", async () => {
  const bench = await Bench.ready();
  const heard = bench.ask("9!", 50);
  assert.deepEqual(heard, ["over 9!"]);
  assert.equal(bench.helpers.length, 1);
  assert.deepEqual(bench.helper(0).jobs, [{ entry: "9!", digits: 50 }]);
  assert.equal(bench.resets, 1);
  bench.helper(0).says(reply("number", "9!", "12"));
  bench.helper(0).says(reply("number", "9!", "1234"));
  assert.deepEqual(heard, ["over 9!", "number 9! 12", "number 9! 1234"]);
});

test("a new entry ends the worker's job, the spare takes over and a third is prepared", async () => {
  const bench = await Bench.ready();
  bench.ask("1!");
  bench.rest();
  assert.equal(bench.helpers.length, 2);
  assert.deepEqual(bench.helper(1).jobs, []);

  bench.ask("2!");
  assert.ok(bench.helper(0).ended);
  assert.deepEqual(bench.helper(1).jobs, [{ entry: "2!", digits: 5 }]);
  assert.equal(bench.helpers.length, 2);
  bench.rest();
  assert.equal(bench.helpers.length, 3);
  assert.ok(!bench.helper(1).ended);

  bench.ask("3");
  assert.ok(bench.helper(1).ended);
  assert.ok(!bench.helper(2).ended);
});

test("typing faster than a spare can be prepared still reaches a worker", async () => {
  const bench = await Bench.ready();
  for (const entry of ["1!", "2!", "3!"]) bench.ask(entry);
  bench.helper(2).says(reply("number", "3!", "6"));
  assert.deepEqual(bench.helpers.map((helper) => helper.ended), [true, true, false]);
  bench.rest();
  assert.equal(bench.helpers.length, 4);
});

test("late replies, and replies nobody asked for, are dropped", async () => {
  const bench = await Bench.ready();
  bench.helper(0).says(reply("number", "early"));
  const first = bench.ask("1!");
  bench.rest();
  bench.helper(1).says(reply("number", "early"));
  const second = bench.ask("2!");
  bench.helper(0).says(reply("number", "1!", "1"));
  assert.deepEqual(first, ["over 1!"]);
  assert.deepEqual(second, ["over 2!"]);
  bench.helper(1).says(reply("number", "2!", "2"));
  const third = bench.ask("3");
  bench.helper(1).says(reply("number", "2!", "22"));
  assert.deepEqual(second, ["over 2!", "number 2! 2"]);
  assert.deepEqual(third, ["number 3 33333"]);
});

test("whatever happens, and in whatever order, what is shown belongs to the newest entry", async () => {
  let seed = 1;
  const random = (below: number) => (seed = (seed * 48271) % 2147483647) % below;
  const seen = { answers: 0, waits: 0 };
  for (let round = 0; round < 300; round++) {
    const bench = new Bench();
    let shown: Shown = { reply: null, dimmed: false };
    let newest = "";
    for (let step = 0; step < 40; step++) {
      const helper = bench.helpers[random(bench.helpers.length || 1)];
      const what = random(13);
      if (what < 4) {
        newest = `${random(3)}${["", "!", "~", "≈"][random(4)]}`;
        bench.engine.ask(newest, random(2) ? 5 : 5000, (r) => (shown = show(shown, r)));
      } else if (what === 4) bench.rest();
      else if (what === 5) await settle();
      else if (what === 6) bench.offline = !random(3);
      else if (what === 7) bench.noWorkers = !random(3);
      else if (what === 8) helper?.says("ready");
      else if (what === 12) bench.noMemory = !random(3);
      else if (what === 9) random(3) ? helper?.dies() : helper?.garbles();
      else {
        // Any worker, ended or not, says its piece once or twice.
        for (let times = random(2); times >= 0; times--) helper?.says(reply(random(5) ? "number" : "much", helper.jobs[0]?.entry ?? "early"));
      }
      if (shown.reply && !shown.dimmed) {
        assert.equal(shown.reply.entry, newest);
        seen.answers++;
      }
    }
    // Once nothing more is on its way, the newest entry has its answer or a worker that is still on it.
    await settle();
    if (newest && (!shown.reply || shown.dimmed)) {
      assert.ok(bench.helpers.some((helper) => !helper.ended && helper.jobs[0]?.entry === newest), `nobody works on ${newest}`);
      seen.waits++;
    }
  }
  assert.ok(seen.answers > 1000 && seen.waits > 20, JSON.stringify(seen));
});

test("an entry asked from inside a reply is the newest one", async () => {
  const bench = await Bench.ready();
  let inner: string[] = [];
  bench.engine.ask("1!", 5, () => (inner = bench.ask("2!")));
  assert.deepEqual(bench.helper(0).jobs, [{ entry: "2!", digits: 5 }]);
  assert.equal(bench.helpers.length, 1);
  bench.helper(0).says(reply("number", "2!", "2"));
  assert.deepEqual(inner, ["over 2!", "number 2! 2"]);
});

test("more digits that cannot be had do not take away the ones there are", async () => {
  const bench = await Bench.ready();
  bench.core.eval = (entry, digits) => (digits > 5 ? reply("over", entry) : reply("number", entry, "14159"));
  assert.deepEqual(bench.ask("π", 5), ["number π 14159"]);
  const more = bench.ask("π", 5000);
  bench.helper(0).says(reply("much", "π"));
  assert.deepEqual(more, ["over π"]);
  bench.helper(0).says(reply("number", "π", "1415926535"));
  assert.deepEqual(more, ["over π", "number π 1415926535"]);
  bench.ask("e", 5);
  const afresh = bench.ask("π", 5000);
  bench.helper(1).says(reply("much", "π"));
  assert.deepEqual(afresh, ["over π", "much π"]);
});

test("an entry asked while there is no engine dims the answer before it", async () => {
  const bench = await Bench.ready();
  let shown: Shown = { reply: null, dimmed: false };
  const ask = (entry: string, digits: number) => bench.engine.ask(entry, digits, (r) => (shown = show(shown, r)));
  ask("≈", 5);
  ask("≈", 5000);
  assert.deepEqual([shown.reply?.entry, shown.dimmed], ["≈", false]);
  ask("2+2", 5);
  assert.deepEqual([shown.reply?.entry, shown.dimmed], ["≈", true]);
  await settle();
  assert.deepEqual([shown.reply?.entry, shown.dimmed], ["2+2", false]);
});

test("a reply the page makes up says how the engine read the entry, or that it did not", async () => {
  const bench = await Bench.ready();
  const read = { entry: "log(2,5)", link: "log(2.5)" };
  bench.core.eval = () => ({ kind: "over", ...read });
  const heard: Reply[] = [];
  bench.engine.ask("log 2,5", 5, (r) => heard.push(r));
  bench.helper(0).says("ready");
  bench.helper(0).says({ kind: "much", entry: "log 2,5", link: "" });
  bench.core.eval = () => {
    throw new Error("unreachable");
  };
  bench.engine.ask("log 2,5!", 5, (r) => heard.push(r));
  bench.engine.ask("log 2,5", 5, (r) => heard.push(r));
  const typed = { entry: "log 2,5!", link: "" };
  assert.deepEqual(heard, [
    { kind: "over", ...read },
    { kind: "much", ...read },
    { kind: "over", ...typed },
    { kind: "over", entry: "log 2,5", link: "" },
  ]);

  await settle();
  bench.core.eval = () => ({ kind: "over", ...read });
  bench.engine.ask("log 2,5", 5, () => {});
  bench.core.eval = () => {
    throw new Error("unreachable");
  };
  const again: Reply[] = [];
  bench.engine.ask("log 2,5", 5000, (r) => again.push(r));
  assert.deepEqual(again, [{ kind: "over", ...read }]);
});

test("a worker that dies over an entry finds it too much, and the next entry gets another", async () => {
  const bench = await Bench.ready();
  bench.helper(0).says("ready");
  const heard = bench.ask("1!");
  bench.rest();
  bench.helper(0).dies();
  assert.ok(bench.helper(0).ended);
  bench.helper(0).says(reply("number", "1!", "1"));
  assert.deepEqual(heard, ["over 1!", "much 1!"]);
  const next = bench.ask("2!");
  bench.helper(1).says(reply("number", "2!", "2"));
  assert.deepEqual(next, ["over 2!", "number 2! 2"]);
  bench.helper(1).dies();
  assert.deepEqual(next, ["over 2!", "number 2! 2"], "a number stays");
});

test("a worker that dies after its answer does not change it", async () => {
  const bench = await Bench.ready();
  const heard = bench.ask("1!");
  bench.helper(0).says(reply("no", "1!"));
  bench.helper(0).dies();
  assert.deepEqual(heard, ["over 1!", "no 1!"]);
});

test("a worker that fails to start is replaced once", async () => {
  for (const fails of ["dies", "garbles"] as const) {
    const bench = await Bench.ready();
    const saved = bench.ask("1!", 50);
    bench.helper(0)[fails]();
    assert.ok(bench.helper(0).ended);
    assert.deepEqual(bench.helper(1).jobs, [{ entry: "1!", digits: 50 }]);
    bench.helper(1).says(reply("number", "1!", "1"));
    assert.deepEqual(saved, ["over 1!", "number 1! 1"]);

    const lost = bench.ask("2!");
    bench.helper(2)[fails]();
    assert.deepEqual(lost, ["over 2!"]);
    bench.helper(3)[fails]();
    assert.deepEqual(lost, ["over 2!", "much 2!"]);
    bench.rest();
    assert.equal(bench.helpers.length, 5, "only a spare is made after that");
  }
});

test("a worker that cannot be fetched is said to be offline, and fetched again at the next entry", async () => {
  const bench = await Bench.ready();
  bench.helper(0).misses();
  const lost = bench.ask("1!");
  bench.helper(1).misses();
  assert.deepEqual(lost, ["over 1!"], "once more");
  bench.helper(2).misses();
  assert.deepEqual(lost, ["over 1!", "offline 1!"]);
  assert.deepEqual(bench.ask("2"), ["number 2 33333"], "what is light needs none");
  const heard = bench.ask("3!");
  bench.helper(3).says("ready");
  bench.helper(3).says(reply("number", "3!", "6"));
  assert.deepEqual(heard, ["over 3!", "number 3! 6"]);
});

test("a spare that dies while waiting is never handed an entry", async () => {
  const bench = await Bench.ready();
  bench.helper(0).dies();
  const heard = bench.ask("1!");
  assert.deepEqual(bench.helper(0).jobs, []);
  bench.helper(1).says(reply("number", "1!", "1"));
  assert.deepEqual(heard, ["over 1!", "number 1! 1"]);
});

test("where no worker can be made a heavy entry is too much, and light ones go on", async () => {
  const bench = await Bench.ready();
  bench.helper(0).dies();
  bench.noWorkers = true;
  assert.deepEqual(bench.ask("1!"), ["over 1!", "much 1!"]);
  bench.rest();
  assert.deepEqual(bench.ask("2"), ["number 2 33333"]);
  bench.noWorkers = false;
  const heard = bench.ask("3!");
  bench.helper(1).says(reply("number", "3!", "6"));
  assert.deepEqual(heard, ["over 3!", "number 3! 6"]);
});

test("entries typed before the engine is here: the newest one is answered", async () => {
  const bench = new Bench();
  const first = bench.ask("1");
  const second = bench.ask("2");
  assert.deepEqual([first, second], [["over 1"], ["over 2"]]);
  await settle();
  assert.deepEqual([first, second], [["over 1"], ["over 2", "number 2 33333"]]);
  assert.equal(bench.evaluated.length, 1);
  assert.equal(bench.loads, 1);
});

test("an engine that cannot be fetched is said to be offline, and fetched again at the next entry", async () => {
  const bench = new Bench(true);
  await settle();
  const lost = bench.ask("1");
  await settle();
  assert.deepEqual(lost, ["over 1", "offline 1"]);
  assert.equal(bench.loads, 2);
  bench.offline = false;
  const heard = bench.ask("2");
  await settle();
  assert.deepEqual(lost, ["over 1", "offline 1"]);
  assert.deepEqual(heard, ["over 2", "number 2 33333"]);
});

test("an engine that is here but cannot be started again makes it too much, not offline", async () => {
  const bench = await Bench.ready();
  bench.noMemory = true;
  bench.ask("~");
  await settle();
  const heard = bench.ask("2");
  await settle();
  assert.deepEqual(heard, ["over 2", "much 2"]);
  bench.noMemory = false;
  const next = bench.ask("3");
  await settle();
  assert.deepEqual(next, ["over 3", "number 3 33333"]);
});

test("the browser's part tells an engine that did not arrive from one that does not work", async () => {
  const bytes = (base64: string) => `data:application/wasm;base64,${base64}`;
  const good = browser(bytes(ECHO), "worker.js", "en");
  assert.equal(await good.fetch(), true);
  const reply = { kind: "no", entry: "1 ÷ 0", link: "1 ÷ 0" };
  assert.deepEqual((await good.start()).eval(JSON.stringify(reply), 5, 1), reply);

  const broken = browser(bytes("AAAA"), "worker.js", "en");
  assert.equal(await broken.fetch(), true);
  assert.equal(await broken.start().catch(() => "failed"), "failed");

  // Nothing listens on this port.
  assert.equal(await browser("http://127.0.0.1:1/calc.wasm", "worker.js", "en").fetch(), false);
});

test("an entry asked from inside the news of being offline fetches the engine again", async () => {
  const bench = new Bench(true);
  let inner: string[] = [];
  bench.engine.ask("1", 5, (r) => {
    if (r.kind !== "offline") return;
    bench.offline = false;
    inner = bench.ask("2");
  });
  await settle();
  assert.deepEqual(inner, ["over 2", "number 2 33333"]);
});

test("an entry the engine trips over goes to the worker, and a fresh engine answers the next", async () => {
  const bench = await Bench.ready();
  const heard = bench.ask("~");
  assert.deepEqual(heard, ["over ~"]);
  assert.deepEqual(bench.helper(0).jobs, [{ entry: "~", digits: 5 }]);
  await settle();
  assert.equal(bench.loads, 2);
  assert.equal(bench.evaluated.length, 1);
  assert.deepEqual(bench.ask("2"), ["number 2 33333"]);
});

test("it says whether more digits come by themselves", async () => {
  const bench = new Bench();
  bench.ask("7");
  assert.equal(bench.engine.flowing, true, "the engine is not here yet, so the answer will come");
  await settle();
  assert.equal(bench.engine.flowing, false, "the page's own thread has answered, and says no more");
  bench.ask("7!");
  assert.equal(bench.engine.flowing, true, "a worker is at it");
  bench.ask("8");
  assert.equal(bench.engine.flowing, false);
});
