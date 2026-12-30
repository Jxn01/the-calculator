import assert from "node:assert/strict";
import { test } from "node:test";
import { Pace, type Waiting } from "../src/picture/pace.ts";

/** A card that takes so many milliseconds for a million samples, on a screen with a frame every so many. Gives the last plans and how many frames were late. */
function play(pace: Pace, { each, beat, pixels, moving, everywhere, frames, timed }: { each: number; beat: number; pixels: number; moving: number; everywhere: boolean; frames: number; timed: boolean }, from = 0): { late: number; plan: ReturnType<Pace["plan"]>; now: number; scales: number[] } {
  let now = from, late = 0, plan = pace.plan(pixels, moving, everywhere, everywhere);
  const scales: number[] = [];
  for (let i = 0; i < frames; i++) {
    plan = pace.plan(pixels, moving, everywhere, everywhere);
    scales.push(plan.scale);
    const size = pixels * plan.scale ** 2, samples = size * (plan.whole / plan.strips + plan.part * moving), merged = size * (everywhere ? 1 : moving), ms = each * (samples + 0.15 * merged + 0.06 * pixels);
    if (timed || pace.asks(false, moving > 0)) pace.spent(ms, [size * plan.whole / plan.strips, merged, pixels, 0, size * plan.part * moving]);
    const gap = Math.ceil(ms / beat - 0.02) * beat;
    if (gap > beat * 1.5) late++;
    now += Math.max(beat, gap);
    pace.tick(now, true);
  }
  return { late, plan, now, scales };
}
const listening = (beat: number): Pace => { const p = new Pace(); p.listen(Array.from({ length: 6 }, () => beat)); return p; };
const UHD = 3840 * 2160 / 1e6, PHONE = 1170 * 2532 / 1e6;

test("a fast card at 240 frames a second: two samples everywhere, or many where something moves", () => {
  const card = { each: 0.12, beat: 1000 / 240, pixels: UHD, timed: true };
  const pace = listening(card.beat);
  play(pace, { ...card, moving: 0, everywhere: true, frames: 200 });
  const all = play(pace, { ...card, moving: 0, everywhere: true, frames: 400 }, 1000), part = play(pace, { ...card, moving: 0.04, everywhere: false, frames: 400 }, 4000);
  assert.deepEqual([all.plan.whole, all.plan.scale, all.late], [2, 1, 0]);
  assert.ok(part.plan.part >= 16 && part.plan.whole === 0 && part.late === 0, `${part.plan.part}`);
});

test("a card that gets slower gives up samples before resolution, and gets them back", () => {
  const card = { beat: 1000 / 120, pixels: PHONE, moving: 0, everywhere: true, timed: true }, pace = listening(card.beat);
  const fast = play(pace, { ...card, each: 0.8, frames: 300 });
  assert.ok(fast.plan.whole >= 2 && fast.plan.scale === 1);
  const slower = play(pace, { ...card, each: 1.5, frames: 300 }, fast.now);
  assert.deepEqual([slower.plan.whole, slower.plan.scale], [1, 1], "samples first");
  const strips = play(pace, { ...card, each: 3, frames: 300 }, slower.now);
  assert.ok(strips.plan.strips > 1 && strips.plan.strips <= 4 && strips.plan.scale === 1, "then a pass takes several frames");
  const slow = play(pace, { ...card, each: 9, frames: 300 }, strips.now);
  assert.ok(slow.plan.whole === 1 && slow.plan.scale < 1 && slow.plan.scale >= 0.5, "then resolution");
  assert.ok(new Set(slow.scales.slice(150)).size === 1, "and it stays there");
  const worst = play(pace, { ...card, each: 40, frames: 300 }, slow.now);
  assert.equal(worst.plan.scale, 0.5, "never below half");
  const again = play(pace, { ...card, each: 0.8, frames: 1500 }, worst.now);
  assert.ok(again.plan.whole >= 2 && again.plan.scale === 1, "and back");
});

test("without a timer on the card a few frames that are waited for tell the pace", () => {
  const card = { each: 3.4, beat: 1000 / 60, pixels: PHONE, moving: 0, everywhere: true, timed: false }, pace = listening(card.beat);
  const first = play(pace, { ...card, frames: 240 }), then = play(pace, { ...card, frames: 1200 }, first.now);
  assert.ok(first.late <= 2, `${first.late} late at first`);
  assert.equal(then.late, 0);
  assert.equal(then.plan.scale, 1);
});

/** A still picture that finishes, on a card that takes so many milliseconds for a pass over all of it, while something else holds up a frame every so often. */
function finish({ pass, timed, every = 0, long = 40, seconds }: { pass: number; timed: boolean; every?: number; long?: number; seconds: number }): { samples: number; late: number; asked: number } {
  const beat = 1000 / 60, pace = listening(beat), each = pass / PHONE / 1.21;
  let now = 0, samples = 0, late = 0, asked = 0, next = every;
  while (now < seconds * 1000) {
    const { whole, strips } = pace.plan(PHONE, 0, false, true), n = whole / strips, merged = Math.min(1, n), ms = each * PHONE * (n + 0.15 * merged + 0.06);
    samples += n;
    if (timed || pace.asks(false, false)) { asked++; pace.spent(ms, [n * PHONE, merged * PHONE, PHONE, 0, 0]); }
    let gap = Math.max(1, Math.ceil(ms / beat - 0.02)) * beat;
    if (gap > beat * 1.5) late++;
    if (every && now >= next) { gap += Math.ceil(long / beat) * beat; next += every; }
    now += gap; pace.tick(now, true);
  }
  return { samples, late, asked };
}

test("a phone that takes a whole frame for a pass has a finished picture within half a minute", () => {
  for (const pass of [14, 17]) {
    const { samples, late, asked } = finish({ pass, timed: false, seconds: 10 });
    assert.ok(samples > 270, `${samples} samples in ten seconds with ${pass} ms a pass`);
    assert.ok(late <= 2, `${late} late`);
    assert.ok(asked < 60, `${asked} of 600 frames were waited for`);
  }
});

test("a phone keeps the pace of its screen while somebody types, and has every key finished soon after", () => {
  // Five keys, one after another, each a twentieth of the picture, with digits and paper that move for a while; samples there take half as long again.
  const beat = 1000 / 60, pace = listening(beat), each = 15 / PHONE / 1.21, parts = new Map<string, Waiting>();
  let now = 0, late = 0, whole = 60;
  const frame = (moving: Record<string, number>): void => {
    for (const [name, size] of Object.entries(moving)) parts.set(name, { size, need: 512 });
    const of = Object.values(moving).reduce((n, x) => n + x, 0), waiting = [...parts].filter(([name]) => !(name in moving)).map(([, p]) => p).sort((x, y) => y.need - x.need);
    const plan = pace.plan(PHONE, of, false, whole < 512, false, waiting), close = of * plan.part + waiting.reduce((n, p, i) => n + p.size * plan.later[i]![0] * plan.later[i]![1], 0), n = plan.whole / plan.strips;
    const merged = Math.min(1, of + waiting.reduce((m, p, i) => m + p.size * plan.later[i]![1], 0) + n), ms = each * PHONE * (n + 1.5 * close + 0.15 * merged + 0.06);
    if (pace.asks(false, of > 0)) pace.spent(ms, [n * PHONE, merged * PHONE, PHONE, 0, close * PHONE]);
    whole += n;
    for (const name of Object.keys(moving)) parts.get(name)!.need -= plan.part;
    waiting.forEach((p, i) => { p.need -= plan.later[i]![0] * plan.later[i]![1]; });
    for (const [name, p] of parts) if (512 - p.need >= whole) parts.delete(name);
    const gap = Math.max(1, Math.ceil(ms / beat - 0.02)) * beat;
    if (gap > beat * 1.5) late++;
    now += gap; pace.tick(now, true);
  };
  for (let i = 0; i < 60; i++) frame({});
  late = 0;
  for (let key = 0; key < 5; key++) { for (let i = 0; i < 9; i++) frame({ [`key ${key}`]: 0.05, digits: 0.1 }); for (let i = 0; i < 3; i++) frame({ [`key ${key}`]: 0.05 }); }
  for (let i = 0; i < 30; i++) frame({ tape: 0.2 });
  assert.ok(late <= 4, `${late} of 90 frames late`);
  const { size } = parts;
  let frames = 0;
  while (parts.size) { frame({}); assert.ok(++frames < 240, `${parts.size} of ${size} parts still wait`); }
});

test("frames that come late because of somebody else take nothing from the picture", () => {
  for (const timed of [true, false]) for (const pass of [3, 15]) for (const every of [700, 350]) {
    const alone = finish({ pass, timed, seconds: 10 }).samples, among = finish({ pass, timed, every, seconds: 10 }).samples;
    assert.ok(among > alone * 0.75, `${among} instead of ${alone}, every ${every} ms, ${pass} ms a pass`);
  }
});

test("frames that keep coming late make the picture smaller, but not for good", () => {
  // Somebody else needs nine milliseconds of every frame, which no clock of the picture's own can see.
  const beat = 1000 / 60, pace = listening(beat), each = 0.8;
  const run = (frames: number, others: number): { late: number; samples: number } => {
    let late = 0, samples = 0;
    for (let i = 0; i < frames; i++) {
      const { whole, strips } = pace.plan(PHONE, 0, false, true), n = whole / strips, merged = Math.min(1, n), ms = each * PHONE * (n + 0.15 * merged + 0.06);
      pace.spent(ms, [n * PHONE, merged * PHONE, PHONE, 0, 0]);
      const gap = Math.max(1, Math.ceil((ms + others) / beat - 0.02)) * beat;
      if (gap > beat * 1.5) late++;
      samples += n; time += gap; pace.tick(time, true);
    }
    return { late, samples: samples / frames };
  };
  let time = 0;
  const free = run(300, 0), first = run(300, 9), then = run(500, 9);
  assert.ok(first.late < 30, `${first.late} late`);
  assert.ok(then.late <= 3, `${then.late} late once it is known`);
  assert.ok(then.samples > 0.3 * free.samples, `${then.samples} of ${free.samples}`);
  run(900, 0);
  assert.ok(run(60, 0).samples > 0.95 * free.samples, "and all of it when the other one is gone");
});

test("when all of it is at rest it is drawn in full resolution", () => {
  const card = { each: 20, beat: 1000 / 60, pixels: PHONE, timed: true }, pace = listening(card.beat);
  const moved = play(pace, { ...card, moving: 0, everywhere: true, frames: 200 });
  assert.ok(moved.plan.scale < 1);
  assert.deepEqual([pace.plan(PHONE, 0, false, true).scale, pace.plan(PHONE, 0, false, true).whole], [1, 1]);
});

test("a screen that turns out slower than it was is not taken for late frames for ever", () => {
  const pace = listening(1000 / 120);
  let now = 0;
  for (let i = 0; i < 200; i++) { now += 1000 / 60; pace.spent(2, [1, 1, 1, 0, 0]); pace.tick(now, true); }
  assert.ok(Math.abs(pace.beat - 1000 / 60) < 1, `${pace.beat}`);
  assert.ok(pace.plan(1, 0, true, true).whole >= 1);
});

test("the first frames after a rest ask for little, for a card that rests runs slowly", () => {
  const pace = listening(1000 / 60), card = { each: 0.8, beat: 1000 / 60, pixels: PHONE, moving: 0.05, everywhere: false, timed: true };
  const before = play(pace, { ...card, frames: 200 }), usual = before.plan.part;
  pace.tick(before.now + 9000, false);
  const first = pace.plan(PHONE, 0.05, false, false).part, after = play(pace, { ...card, frames: 40 }, before.now + 9000);
  assert.ok(first <= usual / 3 && first >= 2, `${first} of ${usual}`);
  assert.equal(after.plan.part, usual, "and all of it soon after");
  assert.equal(after.late, 0, "and a rest is not a late frame");
});

test("leaves move only where the card has time for them", () => {
  const card = { pixels: PHONE, moving: 0.05, everywhere: false, frames: 300, timed: true }, quick = listening(1000 / 60), slow = listening(1000 / 120);
  play(quick, { ...card, each: 0.8, beat: 1000 / 60 }); play(slow, { ...card, each: 10, beat: 1000 / 120 });
  assert.equal(quick.roomForLeaves(PHONE), true);
  assert.equal(slow.roomForLeaves(PHONE), false);
  assert.ok(quick.plan(PHONE, 0.05, false, true, true).whole <= quick.plan(PHONE, 0.05, false, true).whole);
});

test("a picture that finishes on a slow card never makes a press wait for a whole pass", () => {
  // A pass takes forty milliseconds here, two and a half frames.
  const pace = listening(1000 / 60), each = 40 / PHONE;
  let now = 0, late = 0;
  for (let i = 0; i < 900; i++) {
    const { whole, strips, scale } = pace.plan(PHONE, 0, false, true), merged = Math.min(1, whole / strips), ms = each * PHONE * (whole / strips + 0.15 * merged + 0.02);
    assert.equal(scale, 1);
    assert.ok(whole >= 1, "it goes on");
    const gap = Math.ceil(ms / (1000 / 60) - 0.02) * 1000 / 60;
    if (pace.asks(false, false)) pace.spent(ms, [whole / strips * PHONE, merged * PHONE, PHONE, 0, 0]);
    if (gap > 17) late++;
    now += Math.max(1000 / 60, gap); pace.tick(now, true);
  }
  assert.ok(late <= 3, `${late} late frames in fifteen seconds`);
});

test("a screen whose frames come unevenly is not taken for a faster one, a faster one is", () => {
  const uneven = listening(1000 / 60), faster = listening(1000 / 60);
  let a = 0, b = 0;
  for (let i = 0; i < 400; i++) { a += i % 3 ? 1000 / 60 + 2 : 1000 / 60 - 4; uneven.tick(a, true); b += 1000 / 120; faster.tick(b, true); }
  assert.ok(Math.abs(uneven.beat - 1000 / 60) < 2.1, `${uneven.beat}`);
  assert.ok(Math.abs(faster.beat - 1000 / 120) < 0.5, `${faster.beat}`);
});

/** What a timer said, in milliseconds, for frames that took a twentieth of one: it also counted how long the end of the work waited to be sent. */
const WAITED = [0.05, 2.31, 12.97, 9.08, 19.43, 0.05, 19.99, 10.9, 15.33, 10.94, 10.47, 0.04, 0.32, 2.34, 12.98, 9.26, 12.98, 10.7, 17.66, 13, 0.04, 2.33, 9.37, 2.33, 12.89, 16.21, 13, 0.04, 2.36, 8.74];

/** Frames until a still picture has its 512 samples, and how many of them were late, on a card that takes so long for a pass and says what it likes about it. */
function rest({ pass, timed, says = (ms) => ms }: { pass: number; timed: boolean; says?: (ms: number, i: number) => number }): { frames: number; late: number } {
  const beat = 1000 / 60, pace = listening(beat), each = pass / PHONE / 1.21;
  let now = 0, samples = 0, late = 0, frames = 0, told = 0;
  for (; samples < 512 && frames < 20000; frames++) {
    const { whole, strips } = pace.plan(PHONE, 0, false, true), n = whole / strips, merged = Math.min(1, n), ms = each * PHONE * (n + 0.15 * merged + 0.06);
    samples += n;
    if (timed || pace.asks(false, false)) pace.spent(says(ms, told++), [n * PHONE, merged * PHONE, PHONE, 0, 0]);
    const gap = Math.max(1, Math.ceil(ms / beat - 0.02)) * beat;
    if (gap > beat * 1.5) late++;
    now += gap; pace.tick(now, true);
  }
  return { frames, late };
}

for (const timed of [true, false]) {
  const how = timed ? "with a timer" : "without a timer";
  test(`a price that was taken for eight times too high at first is found again, ${how}`, () => {
    for (const pass of [0.3, 5, 14]) {
      const right = rest({ pass, timed }), wrong = rest({ pass, timed, says: (ms, i) => i < 6 ? 8 * ms : ms });
      assert.ok(wrong.frames < right.frames + 120, `${wrong.frames} frames instead of ${right.frames}, ${pass} ms a pass`);
      assert.ok(wrong.late <= right.late + 2, `${wrong.late} late instead of ${right.late}`);
    }
  });
  test(`a card that says a whole frame for whatever is less than that has a finished picture soon, ${how}`, () => {
    for (const pass of [0.3, 5]) for (const least of [12, 14.5, 16.2, 17.5]) {
      const { frames, late } = rest({ pass, timed, says: (ms) => ms < 6 ? least : ms });
      assert.ok(frames < 900, `${frames} frames, ${pass} ms a pass, never less than ${least} ms`);
      assert.ok(late <= 3, `${late} late`);
    }
  });
  test(`a card that also counts how long the work waited has a finished picture soon, ${how}`, () => {
    for (const pass of [0.3, 5]) {
      const { frames, late } = rest({ pass, timed, says: (ms, i) => ms + WAITED[i % WAITED.length]! });
      assert.ok(frames < 900, `${frames} frames, ${pass} ms a pass`);
      assert.ok(late <= 3, `${late} late`);
    }
  });
  test(`a card that really is slow is not driven into late frames, ${how}`, () => {
    for (const pass of [40, 90, 120]) {
      const { frames, late } = rest({ pass, timed });
      assert.ok(late <= 3 + frames / 1000, `${late} of ${frames} frames late, ${pass} ms a pass`);
    }
  });
}
