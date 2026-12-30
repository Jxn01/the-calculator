import assert from "node:assert/strict";
import { test } from "node:test";
import { Address } from "../src/address.ts";

test("the address follows the entry once typing pauses, and only ever replaces", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const calls: unknown[][] = [];
  const history = {
    replaceState: (...call: unknown[]) => void calls.push(call),
    pushState: () => assert.ok(false, "an entry was added to the browser's history"),
  };
  const address = new Address(history, { pathname: "/calc/", hash: "" });
  for (const link of ["#1", "#1+", "#1+1"]) {
    address.follow(link);
    t.mock.timers.tick(100);
  }
  assert.deepEqual(calls, []);
  t.mock.timers.tick(1000);
  assert.deepEqual(calls, [[null, "", "#1+1"]]);
  address.follow("");
  t.mock.timers.tick(1000);
  assert.deepEqual(calls[1], [null, "", "/calc/"]);
  address.follow(null);
  t.mock.timers.tick(1000);
  assert.equal(calls.length, 2);
});

test("while nobody knows the link of an entry the address names no earlier one", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const page = { pathname: "/", hash: "" }, history = { replaceState: (_: unknown, __: string, url: string) => { page.hash = url.startsWith("#") ? url : ""; } };
  const address = new Address(history, page);
  // The one before is still waiting to be written.
  address.follow("#1");
  address.follow(null);
  t.mock.timers.tick(1000);
  assert.equal(page.hash, "");
  // It stands there already.
  address.follow("#1");
  t.mock.timers.tick(1000);
  assert.equal(page.hash, "#1");
  address.follow(null);
  t.mock.timers.tick(1000);
  assert.equal(page.hash, "");
  // A link that was opened is the entry's own, and nothing else would name it if the engine never came.
  page.hash = "#20!";
  address.follow(null);
  t.mock.timers.tick(1000);
  assert.equal(page.hash, "#20!");
});

test("an address that somebody else has changed in the meantime is not written over", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const calls: unknown[][] = [], page = { pathname: "/", hash: "#1+1" };
  const address = new Address({ replaceState: (...call: unknown[]) => void calls.push(call) }, page);
  address.follow("#1+12");
  page.hash = "#20!";
  t.mock.timers.tick(1000);
  assert.deepEqual(calls, []);
  address.follow("#20!+1");
  t.mock.timers.tick(1000);
  assert.deepEqual(calls, [[null, "", "#20!+1"]]);
});
