import assert from "node:assert/strict";
import { test } from "node:test";
import type { Reply } from "../src/reply.ts";
import { echo } from "./echo.ts";

const sent: unknown[] = [];
const scope = {
  onmessage: (_: { data: unknown }): void => assert.ok(false, "the worker does not listen"),
  onmessageerror: (): void => {},
  postMessage: (reply: unknown) => void sent.push(reply),
  close: () => void sent.push("closed"),
};
Object.assign(globalThis, { self: scope });
const { MOST_DIGITS, WORKER_BUDGET, stream } = await import("../src/worker.ts");

const number = (more: boolean): Reply => ({ kind: "number", entry: "x", link: "x", sign: "", int: "1", frac: "", more });

/** What the worker sends for one entry, and what it asked the engine for. */
function run(digits: number, answer: (digits: number) => Reply) {
  const asked: number[] = [];
  const replies: Reply[] = [];
  const core = {
    eval(entry: string, wanted: number, budget: number) {
      assert.equal(entry, "x");
      assert.equal(budget, WORKER_BUDGET);
      asked.push(wanted);
      return answer(wanted);
    },
    reset() {},
  };
  stream(core, { entry: "x", digits }, (reply) => replies.push(reply));
  return { asked, replies };
}

test("digits keep coming, twice as many each time, until there are no more", () => {
  const { asked, replies } = run(50, (digits) => number(digits < 400));
  assert.deepEqual(asked, [50, 100, 200, 400]);
  assert.equal(replies.length, 4);
});

test("endless digits end at a set number, also when none were asked for", () => {
  for (const digits of [0, 1, 50, MOST_DIGITS, 2 * MOST_DIGITS]) {
    const { asked } = run(digits, () => number(true));
    assert.equal(asked[0], digits);
    assert.equal(asked.at(-1), Math.max(digits, MOST_DIGITS));
    assert.ok(asked.length < 40);
  }
});

test("anything but a number is said once", () => {
  const no: Reply = { kind: "no", entry: "x", link: "x" };
  assert.deepEqual(run(50, () => no), { asked: [50], replies: [no] });
});

test("a budget that runs out here is too much", () => {
  assert.deepEqual(run(50, () => ({ kind: "over", entry: "x", link: "x" })).replies, [{ kind: "much", entry: "x", link: "x" }]);
});

test("the worker takes the engine, then an entry, answers, and ends", () => {
  scope.onmessage({ data: { module: echo(), locale: "hu" } });
  assert.deepEqual(sent.splice(0), ["ready"]);
  const reply = { kind: "true", entry: "2 + 2 = 4", link: "2 + 2 = 4" };
  scope.onmessage({ data: { entry: JSON.stringify(reply), digits: 50 } });
  assert.deepEqual(sent.splice(0), [reply, "closed"]);
});

test("an engine that trips over the entry finds it too much", () => {
  scope.onmessage({ data: { module: echo(), locale: "hu" } });
  scope.onmessage({ data: { entry: "not a reply", digits: 50 } });
  assert.deepEqual(sent.splice(0), ["ready", { kind: "much", entry: "not a reply", link: "" }, "closed"]);
});

test("an engine that fails to start is an error the page can see", () => {
  scope.onmessage({ data: { module: echo(), locale: "en" } });
  sent.length = 0;
  assert.throws(() => scope.onmessage({ data: { module: "not a module", locale: "en" } }));
  assert.throws(() => scope.onmessageerror());
  assert.deepEqual(sent, []);
});
