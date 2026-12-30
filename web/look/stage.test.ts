// In which order the graphics card gets its programs, and what becomes of them when it is taken away, tried on a card that is not there.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test, type Context } from "node:test";
import { Stage } from "../src/picture/stage.ts";
import { fetchSurfaces } from "../src/picture/surfaces.ts";
import { Card, KEPT, type Made } from "./card.ts";

/** Longer than this nobody shall wait who begins to press keys in the middle of it. All large programs in one go would take 1180. */
const LONGEST = 800;
/** So long whoever presses keys all the time is left alone between two silences. */
const BREATH = 600;

/** Lets a stage make the programs of the whole picture ready. From some moment on somebody may be pressing keys all the time. */
async function grow(t: Context, { parallel = true, typing = Infinity, kept = false, until = Infinity } = {}): Promise<{ stage: Stage; made: Made[]; silences: number[]; /** The longest that whoever is pressing keys waits. */ waits: number; took: number }> {
  const card = new Card(t, { parallel, kept });
  assert.ok(Stage.fits(card.gl));
  const stage = new Stage(card.gl, 16, 0, () => fetchSurfaces("./"));
  await card.run(() => card.made.length === 1 && card.now >= card.made[0]!.to);
  card.made.length = card.silent.length = 0;
  const from = card.now;
  let ended = false;
  const all = stage.grow(async () => {
    const now = card.now - from, late = now >= typing;
    await new Promise<void>((go) => { card.at(card.now + (late ? BREATH : 0), go); });
    return card.now - from < until && (late ? "late" : "calm");
  }).finally(() => { ended = true; });
  await card.run(() => ended);
  await all;
  assert.deepEqual(card.forced, []);
  assert.equal(card.filled.includes("RGBA32F"), stage.grown, "the picture has no chance");
  const silences = card.silences();
  return { stage, made: card.made, silences: silences.map(([a, b]) => b - a), waits: Math.max(...silences.map(([a, b]) => b - Math.max(a, from + typing))), took: card.now - from };
}

const at = (made: Made[], name: string): Made => made.find((m) => m.name === name)!;
/** How many were being made at most at the same time. */
const most = (made: Made[]): number => Math.max(...made.map((m) => made.filter((o) => o.from <= m.from && o.to > m.from).length));

test("the card's driver gets two large programs at the same time, but not all, for its silences would be one", async (t) => {
  const { stage, made, silences, took } = await grow(t), [film, sample, merge] = ["film", "sample", "merge"].map((name) => at(made, name)) as [Made, Made, Made];
  assert.ok(stage.grown);
  assert.ok(film.from < sample.to && sample.from < film.to, "film and sample one after the other");
  assert.ok(took < 2700, `${took} ms`);
  assert.ok(merge.from >= sample.to);
  assert.ok(Math.max(...silences) <= LONGEST, `silent for ${silences.join(", ")} ms`);
});

test("a driver that cannot work aside gets one program at a time", async (t) => {
  const { stage, made } = await grow(t, { parallel: false });
  assert.ok(stage.grown);
  assert.equal(made.length, 3);
  assert.equal(most(made), 1);
});

test("who is pressing keys gets the silences one at a time, with a breath between them, and waits for nothing else", async (t) => {
  const { stage, made, silences, took } = await grow(t, { typing: 0 }), [sample, merge] = ["sample", "merge"].map((name) => at(made, name)) as [Made, Made];
  assert.ok(stage.grown);
  assert.ok(merge.from >= sample.to + BREATH, "without a breath between them");
  assert.deepEqual(silences.filter((ms) => ms > 100).map(Math.round), [380, 300]);
  const least = [sample, merge].reduce((sum, m) => sum + m.to - m.from + BREATH, 0);
  assert.ok(took <= least + 100, `${took} ms, and ${least} would do`);
});

test("programs out of the browser's cache are not finished in one go either while somebody presses keys", async (t) => {
  // Whoever starts in the middle is not left waiting for all that are ready by then.
  for (let typing = 0; typing < 1500; typing += 50) {
    const { stage, waits } = await grow(t, { typing, kept: true });
    assert.ok(stage.grown);
    assert.ok(waits < KEPT + 50, `pressing from ${typing} ms on: ${waits} ms`);
  }
});

test("nothing more is made for a picture that nobody wants any longer", async (t) => {
  const { stage, made } = await grow(t, { until: 500 });
  assert.equal(stage.grown, false);
  assert.ok(!at(made, "merge"));
});

/** Makes a stage ready from beginning to end, and another whenever the card comes back, as the picture does. */
function whole(card: Card, pressing: boolean): { stages: Stage[]; wrong: unknown[] } {
  const stages: Stage[] = [], wrong: unknown[] = [];
  const begin = (): void => {
    assert.ok(Stage.fits(card.gl));
    const stage = new Stage(card.gl, 16, 0, () => fetchSurfaces("./")), asked = async (): Promise<"calm" | "late"> => { if (pressing) await new Promise((r) => { setTimeout(r, 20); }); return pressing ? "late" : "calm"; };
    stages.push(stage);
    (async () => { await stage.open(); await stage.dim(); await stage.grow(asked); await stage.sway(async () => !!await asked()); })().catch((error: unknown) => { wrong.push(error); });
  };
  card.canvas.addEventListener("webglcontextrestored", begin);
  begin();
  return { stages, wrong };
}

test("whenever the card is taken away and however soon it is back, the next stage stands whole, and nothing of the old one counts", async (t) => {
  for (const pressing of [false, true]) {
    const undisturbed = new Card(t, { quick: 60 });
    whole(undisturbed, pressing);
    await undisturbed.run();
    assert.ok(undisturbed.waits > 15);
    // Before the next question, between that and the one after it, later, and never.
    for (const back of pressing ? [0, 30, Infinity] : [0, 5, 30, Infinity]) for (let when = 1; when <= undisturbed.waits; when++) {
      const card = new Card(t, { quick: 60 }), told = `${pressing ? "pressing, " : ""}taken at wait ${when}, back after ${back} ms`;
      card.waited = (waits) => { if (waits === when) card.lose(back); };
      const { stages, wrong } = whole(card, pressing);
      await card.run();
      assert.ok(card.waits >= when);
      assert.deepEqual([wrong.map(String), card.dead, card.forced], [[], [], []], told);
      assert.equal(stages.length, back < Infinity ? 2 : 1, told);
      assert.ok(!stages[0]!.lives && !stages[0]!.airy, `${told}: the old one says that it is ready`);
      if (back === Infinity) continue;
      assert.ok(stages[1]!.grown && stages[1]!.airy, `${told}: the new one is not whole`);
      assert.deepEqual(card.made.filter((m) => m.card === 1).map((m) => m.name).join(), "first,shade,film,sample,merge,sway", told);
    }
  }
});

test("a program that the card refuses is told of once, and nothing is made after it", async (t) => {
  for (const [refused, last] of [["film", "sample"], ["sample", "sample"], ["merge", "merge"]] as const) {
    const card = new Card(t, { quick: 60, refused }), { stages, wrong } = whole(card, false);
    await card.run();
    assert.deepEqual(wrong.map(String), [`Error: ${refused} is refused`]);
    assert.deepEqual([stages.length, stages[0]!.grown, card.made.at(-1)!.name, card.forced], [1, false, last, []]);
  }
});

test("in one place only it is asked whether the card is lost, and in one it is waited", () => {
  const text = readFileSync(new URL("../src/picture/stage.ts", import.meta.url), "utf8");
  // A card that is back says no, and all that a stage held is gone: so the stage is asked, and it knows.
  for (const once of ["isContextLost", "setTimeout"]) assert.equal(text.split(once).length - 1, 1, once);
});
