import assert from "node:assert/strict";
import { test } from "node:test";
import type { Kind, Reply } from "../src/reply.ts";
import { say, show } from "../src/voice.ts";

const TEXTS: Record<Kind, [en: string | null, hu: string | null]> = {
  number: [null, null],
  true: ["true.", "igaz."],
  false: ["false.", "hamis."],
  no: ["no.", "nem."],
  none: ["there isn't one.", "ilyen nincs."],
  open: ["nobody knows.", "senki sem tudja."],
  cant: ["can't tell.", "nem tudom."],
  much: ["too much.", "ez sok."],
  pardon: ["pardon?", "tessék?"],
  offline: ["not offline.", "net nélkül nem."],
  notyet: ["not yet.", "még nem."],
  unfinished: [null, null],
  over: [null, null],
};
const kinds = Object.keys(TEXTS) as Kind[];
const reply = (kind: Kind): Reply => ({ kind, entry: kind, link: kind });

test("every kind of reply has its words in both languages, or none", () => {
  for (const kind of kinds) assert.deepEqual([say(kind, "en"), say(kind, "hu")], TEXTS[kind]);
});

test("no two kinds say the same", () => {
  for (const locale of ["en", "hu"] as const) {
    const said = kinds.map((kind) => say(kind, locale)).filter((text) => text !== null);
    assert.equal(new Set(said).size, 10);
  }
});

test("an unfinished or unanswered entry keeps the last answer, dimmed", () => {
  const answer = show({ reply: null, dimmed: false }, reply("number"));
  assert.deepEqual(answer, { reply: reply("number"), dimmed: false });
  for (const kind of ["unfinished", "over"] as const) {
    const kept = show(answer, reply(kind));
    assert.deepEqual(kept, { reply: reply("number"), dimmed: true });
    assert.deepEqual(show(kept, reply("unfinished")), kept);
    assert.deepEqual(show(kept, reply("no")), { reply: reply("no"), dimmed: false });
  }
  assert.equal(show({ reply: null, dimmed: false }, reply("unfinished")).reply, null);
});

test("a blank entry clears the display", () => {
  const answer = { reply: reply("number"), dimmed: false };
  for (const kind of ["unfinished", "over", "pardon"] as const) {
    for (const entry of ["", " "]) assert.deepEqual(show(answer, { kind, entry, link: "" }), { reply: null, dimmed: false });
  }
});

test("a number stays as it is while more of its own digits are fetched, or cannot be had", () => {
  const number: Reply = { kind: "number", entry: "π", link: "π" };
  for (const kind of ["over", "much", "offline"] as const) {
    const later: Reply = { kind, entry: "π", link: "π" };
    for (const dimmed of [false, true]) assert.deepEqual(show({ reply: number, dimmed }, later), { reply: number, dimmed: false });
    const other: Reply = { ...later, entry: "e" };
    assert.deepEqual(show({ reply: number, dimmed: false }, other), kind === "over" ? { reply: number, dimmed: true } : { reply: other, dimmed: false });
  }
  assert.ok(show({ reply: reply("offline"), dimmed: false }, { ...reply("offline"), kind: "over" }).dimmed);
});
