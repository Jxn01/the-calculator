import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test, type Context } from "node:test";
import { Key } from "../src/picture/dome.ts";
import type { KeyName } from "../src/picture/layout.ts";
import { LEANS } from "../src/picture/measures.ts";
import { FEEL } from "../src/picture/motion.ts";
import { ahead } from "../src/sound/ahead.ts";
import type { KeyTakes } from "../src/sound/keys.ts";
import { Sound } from "../src/sound/sound.ts";
import type { PrinterTakes } from "../src/sound/printer.ts";
import { RATE, told } from "../src/sound/takes.ts";

/** Milliseconds: from one frame to the next, to make a sound in a browser that does not know yet what the machine plays with, in one that does, and until it runs. */
const FRAME = 16, COLD = 35, WARM = 1, WAKES = 10;
/** The events of a press from which on, or in which alone, a page may be heard. */
const DOWN = ["pointerdown"], UP = ["pointerup", "touchend", "click"] as const;
type Finger = "" | typeof UP[number];
/** A mouse, and a finger to every browser there could be. */
const FINGERS: readonly Finger[] = ["", ...UP];

interface Rules {
  /** Finger: to the browser it has touched the page only when it comes up, from this event on; without one it is a mouse. Only: a page is heard only when it is made or woken in this event itself. */
  finger?: Finger; only?: string;
  /** Asks: whether it can be asked for what the machine plays with, and what it answers. Awake: what is made runs already, and does not first have to be woken. Refuses: it has no sound to give. */
  asks?: "yes" | "no" | "wrong"; awake?: boolean; refuses?: boolean;
  /** Lags: so many milliseconds after it runs its output starts, and only then its clock. Steps: that clock goes forward by so many milliseconds at a time, for so much is made ready at once. */
  lags?: number; steps?: number;
  /** Slow: so many milliseconds go by before the sound is told of a finger, and with every recording that is made ready. */
  slow?: number;
  /** Beat: from one frame to the next, where that is not as usual. */
  beat?: number;
}
interface Blow { at: number; cut: number; lasts: number; loud: number }

/** Where a finger meets a key, in millimetres from its middle. Beside it the corners land one after the other: the first after 57 ms, the hardest up to 13 ms later. */
const MEETS = { "7": [0, 0], "8": [1, 1], "0": [3.5, 0] } as const, WIDE = 11.65, SMALL = 5.3;
type Name = keyof typeof MEETS & KeyName;

/** A browser as far as the sound knows it, with a clock of its own. */
function browser(t: Context, { finger = "", only = "", asks = "no", awake = false, refuses = false, lags = 0, steps = 0, slow = 0, beat = FRAME }: Rules) {
  let now = 1000, event = "", known = false;
  const tasks: { at: number; go: () => void }[] = [], page = Object.assign(new EventTarget(), { hidden: false }), touch = { hasBeenActive: false };
  const seen = { made: [] as { at: number; event: string }[], frames: [] as number[], /** What is heard, what was taken back before its loudest moment, and how often something was that had begun. */ blows: [] as Blow[], stopped: [] as Blow[], torn: 0, complaints: 0, asked: [] as number[] };
  const after = (ms: number, go: () => void): void => { tasks.push({ at: now + ms, go }); };
  const may = (): boolean => { if (only) return event === only; if (!touch.hasBeenActive) seen.complaints++; return touch.hasBeenActive; };

  class Heard {
    state = "suspended"; destination = {};
    /** Since when its clock goes, and what it showed then. */
    private since = 0; private shown = 0;
    get currentTime(): number {
      const ms = this.state === "running" ? Math.max(0, now - this.since) : 0;
      return this.shown + (steps ? Math.floor(ms / steps) * steps : ms) / 1000;
    }
    /** When that clock shows a time, by the page's. */
    when(time: number): number { return this.since + (time - this.shown) * 1000; }
    constructor() {
      seen.made.push({ at: now, event });
      if (refuses) throw new Error("no sound");
      now += known || only ? WARM : COLD;
      if (may()) { if (awake) this.run(); else this.begin(); }
    }
    private run(): void { if (this.state === "suspended") { this.state = "running"; this.since = now + lags; } }
    private begin(done?: () => void): void { after(WAKES, () => { this.run(); done?.(); }); }
    resume(): Promise<void> { const allowed = may(); return new Promise((done) => { if (allowed) this.begin(done); }); }
    suspend(): Promise<void> { this.shown = this.currentTime; this.state = "suspended"; return Promise.resolve(); }
  }
  class Node { connect(to: unknown): unknown { return to; } disconnect(): void { /* nothing hangs on it */ } }
  class Source extends Node {
    onended = null; private readonly context: Heard; private readonly data: Float32Array; private blow: Blow | null = null; private begins = 0; private loudest = 0;
    constructor(context: Heard, { buffer }: { buffer: { data: Float32Array } }) { super(); this.context = context; this.data = buffer.data; }
    start(when: number, from: number): void {
      assert.equal(this.context.state, "running");
      this.begins = Math.max(when, this.context.currentTime);
      this.loudest = this.begins - from + this.data.indexOf(Math.max(...this.data)) / RATE;
      this.blow = { at: this.context.when(this.loudest), cut: from * 1000, lasts: this.data.length / RATE * 1000, loud: this.data.slice(1).reduce((sum, v) => sum + v, 0) };
      seen.blows.push(this.blow);
    }
    stop(): void {
      if (this.context.currentTime > this.begins) seen.torn++;
      const at = seen.blows.indexOf(this.blow!);
      if (at >= 0 && this.loudest > this.context.currentTime) seen.stopped.push(...seen.blows.splice(at, 1));
    }
  }

  const file = (name: string): Uint8Array => readFileSync(new URL(`../sound/${name}`, import.meta.url));
  const { keys } = told<KeyTakes>(file("keys-b.mp3")), { feeds } = told<PrinterTakes>(file("printer.mp3")), sound = new Float32Array(Math.max(keys.at(-1)![5], ...feeds.flat()) + RATE);
  // A click in place of the loudest moment of every recording.
  for (const take of keys) for (const part of [1, 4] as const) sound[take[part]] = 1;
  sound[0] = 2;
  Object.defineProperty(globalThis, "navigator", { configurable: true, value: { userActivation: touch } });
  t.mock.method(performance, "now", () => now);
  t.mock.method(globalThis, "setTimeout", (go: () => void, ms = 0) => { after(ms, go); return tasks.at(-1); });
  t.mock.method(globalThis, "clearTimeout", (task: typeof tasks[number]) => { const at = tasks.indexOf(task); if (at >= 0) tasks.splice(at, 1); });
  t.mock.method(globalThis, "fetch", (name: string) => Promise.resolve({ ok: true, blob: () => Promise.resolve({}), arrayBuffer: () => Promise.resolve(file(name)) }));
  class Player { }
  if (only) Object.assign(globalThis, { GestureEvent: class { } }); else delete (globalThis as { GestureEvent?: unknown }).GestureEvent;
  if (asks !== "no") Object.assign(Player.prototype, {
    // The page stands still while the browser finds out.
    setSinkId() { seen.asked.push(now); return new Promise<void>((yes, no) => { after(0, () => { now += COLD; known = true; if (asks === "yes") yes(); else no(new Error("no such thing")); }); }); },
  });
  Object.assign(globalThis, {
    document: page, AudioContext: Heard, GainNode: Node, WaveShaperNode: Node, AudioBufferSourceNode: Source, Audio: Player,
    OfflineAudioContext: class { decodeAudioData() { return Promise.resolve({ getChannelData: () => sound.slice() }); } },
    AudioBuffer: class { data: Float32Array | null = null; copyToChannel(data: Float32Array) { this.data = data; now += slow; } },
    requestAnimationFrame(go: () => void) { after(beat - now % beat, () => { seen.frames.push(now); go(); }); return 0; },
  });

  /** Lets time go by, and with it everything come that is due. What takes long holds up the rest. */
  const wait = async (ms: number): Promise<void> => {
    for (const end = now + ms; ;) {
      for (let i = 0; i < 20; i++) await null;
      const next = tasks.sort((a, b) => a.at - b.at)[0];
      if (!next || next.at > end) { now = Math.max(now, end); return; }
      tasks.shift(); now = Math.max(now, next.at); next.go();
    }
  };
  const happens = (name: string, work: () => void = () => undefined): void => {
    if (!finger || UP.indexOf(name as typeof UP[number]) >= UP.indexOf(finger)) touch.hasBeenActive = true;
    event = name; work(); page.dispatchEvent(new Event(name)); event = "";
  };
  const all = new Map<Name, { key: Key; at: number }>(), keyNow = (name: Name) => {
    const k = all.get(name) ?? { key: new Key(name === "0" ? WIDE : SMALL, 8.3, LEANS.slope, LEANS.side), at: now };
    all.set(name, k); k.key.run(now - k.at); k.at = now;
    return k;
  };
  /** A finger comes down on a key, and leaves it. Both give when the blows should be heard that are still to come. */
  const down = (sound: Sound, name: Name = "7"): number => {
    let ground = 0;
    happens("pointerdown", () => {
      const { key } = keyNow(name); key.press(MEETS[name][0], MEETS[name][1], FEEL);
      ground = now + ahead(key).ground!.at; now += slow; sound.key(name, key, true, 0);
    });
    return ground;
  };
  const up = (sound: Sound, name: Name = "7", event = "pointerup"): { ground: number | null; top: number } => {
    let ground: number | null = null, top = 0;
    happens(event, () => {
      const { key } = keyNow(name); key.lift(0);
      const next = ahead(key); ground = next.landed ? null : now + next.ground!.at; top = now + next.top!.at; now += slow; sound.key(name, key, false, 0);
    });
    if (event === "pointerup") for (const name of finger ? ["touchend", "click"] : ["click"]) happens(name);
    return { ground, top };
  };
  /** The finger slides on the key. Gives when and how hard that lands now. */
  const slide = (sound: Sound, name: Name, x: number, y: number): { ground: number; speed: number } => {
    const { key } = keyNow(name); key.move(x, y);
    const { at, speed } = ahead(key).ground!; sound.key(name, key, false, 0);
    return { ground: now + at, speed };
  };
  /** Somebody presses a key and lets it go again. */
  const press = async (sound: Sound, held = 90, name: Name = "7"): Promise<{ ground: number; top: number; at: number; holds: number }> => {
    const at = now, ground = down(sound, name), holds = now - at;
    await wait(held - holds);
    const rest = up(sound, name);
    return { ground: rest.ground ?? ground, top: rest.top, at, holds };
  };
  return { seen, page, wait, press, down, up, slide, now: () => now };
}

/** Whether it is heard at its moment. What is made while a key is on its way may be this many milliseconds late and is still played whole. */
const near = (blow: { at: number } | undefined, when: number, late = 0): boolean => !!blow && blow.at > when - 0.1 && blow.at < when + late + 0.1;
async function ready(rules: Rules, t: Context) {
  const page = browser(t, rules), sound = new Sound("");
  await sound.fetch("keys-b.mp3");
  await page.wait(1000);
  assert.deepEqual([page.seen.made, page.seen.complaints], [[], 0], "nobody has touched anything");
  return { ...page, sound };
}

for (const awake of [false, true]) for (const asks of ["yes", "wrong"] as const) {
  test(`where the browser has found out what the machine plays with, the first press is heard whole and at its moment: ${asks}, ${awake ? "awake" : "asleep"}`, async (t) => {
    const { seen, wait, press, sound } = await ready({ asks, awake }, t);
    const { ground, top, holds } = await press(sound);
    await wait(300);
    assert.ok(holds <= WARM, `the press waits ${holds} ms`);
    assert.deepEqual([seen.asked.length, seen.made.map((made) => made.event)], [1, DOWN]);
    assert.ok(near(seen.blows[0], ground) && near(seen.blows[1], top) && seen.blows.length === 2, JSON.stringify([seen.blows, ground, top]));
    assert.deepEqual([seen.blows.every(({ cut }) => !cut), seen.made.length, seen.complaints], [true, 1, 0]);
  });
}

for (const awake of [false, true]) for (const finger of FINGERS) for (const held of [90, 5]) {
  test(`where it cannot be asked for that, the key is seen going down first: ${finger || "mouse"}, ${held} ms, ${awake ? "awake" : "asleep"}`, async (t) => {
    const { seen, wait, press, sound } = await ready({ finger, awake }, t), { ground, top, at, holds } = await press(sound, held);
    await wait(300);
    assert.equal(holds, 0, `the press waits ${holds} ms`);
    assert.equal(seen.made.length, 1);
    assert.ok(seen.frames.some((frame) => frame > at && frame <= seen.made[0]!.at), "it is made before a frame has been drawn");
    // The finger that comes up has seen it by then: there is no time to lose if the key is to be heard coming back.
    if (finger && held > FRAME) assert.equal(seen.made[0]!.event, finger);
    assert.ok(finger || near(seen.blows[0], ground, 5), JSON.stringify([seen.blows, ground]));
    assert.ok(near(seen.blows.at(-1), top, 5) && !seen.blows.at(-1)!.cut, JSON.stringify([seen.blows, top]));
    assert.equal(seen.complaints, 0);
  });
}

for (const awake of [false, true]) for (const asks of ["yes", "no"] as const) for (const finger of UP) {
  test(`a finger is heard as soon as it has touched the page to the browser as well, which does not complain: ${finger}, ${asks}, ${awake ? "awake" : "asleep"}`, async (t) => {
    const { seen, wait, press, sound } = await ready({ finger, asks, awake }, t), { top } = await press(sound);
    await wait(300);
    assert.deepEqual([seen.complaints, seen.made.length], [0, 1]);
    assert.ok(seen.blows.some((blow) => near(blow, top)), JSON.stringify([seen.blows, top]));
    const second = await press(sound), before = seen.blows.length;
    await wait(300);
    assert.ok(near(seen.blows[before - 2], second.ground) || near(seen.blows[before - 1], second.ground), "the next one");
    assert.equal(seen.made.length, 1);
  });
}

for (const only of [...DOWN, ...UP]) for (const finger of only === "touchend" ? UP : FINGERS) {
  test(`where a page is heard only from within the event of the touch, it is made there: ${only}, ${finger || "mouse"}`, async (t) => {
    const { seen, wait, press, sound } = await ready({ only, finger, asks: "yes" }, t), { top } = await press(sound);
    await wait(300);
    assert.deepEqual([seen.made.map((made) => made.event), seen.asked], [DOWN, []]);
    assert.ok(seen.blows.some((blow) => near(blow, top)), JSON.stringify([seen.blows, top]));
  });
}

for (const asks of ["yes", "no"] as const) for (const finger of FINGERS) {
  test(`where there is no sound to be had it is asked for once, and nobody hears of it: ${asks}, ${finger || "mouse"}`, async (t) => {
    const { seen, wait, press, sound } = await ready({ refuses: true, asks, finger }, t);
    for (let i = 0; i < 3; i++) { await press(sound); await wait(300); }
    assert.equal(seen.made.length, 1);
  });
}

for (const awake of [false, true]) for (const finger of FINGERS) {
  test(`what is printed while the sound is being made is heard as well: ${finger || "mouse"}, ${awake ? "awake" : "asleep"}`, async (t) => {
    const { seen, wait, press, sound } = await ready({ finger, awake }, t), pressed = press(sound);
    sound.line({ starts: true, feeds: [], letters: Array.from({ length: 12 }, (_, i) => 267 + i * 70), back: 1200 }, 0);
    await pressed; await wait(300);
    assert.ok(seen.blows.some((blow) => blow.lasts > 1000), JSON.stringify(seen.blows));
  });
}

test("nothing is made for a page that is hidden before the key has moved", async (t) => {
  const { seen, page, wait, press, sound } = await ready({}, t);
  const pressed = press(sound, 5);
  page.hidden = true;
  page.dispatchEvent(new Event("visibilitychange"));
  await pressed; await wait(300);
  assert.deepEqual(seen.made, []);
});

// From one corner to another, or from the middle: it lands at another moment, and up to twice as hard.
for (const [name, to] of [["7", [4, -6]], ["8", [-4, 5]], ["0", [-9, 5]]] as const) for (const until of [16, 40]) {
  test(`a finger that slides on a key is heard as the key then lands, and once: ${name}, until ${until} ms`, async (t) => {
    const { seen, wait, press, down, up, slide, sound } = await ready({ asks: "yes", awake: true }, t);
    const usual = { speed: 0, loud: 0 };
    { const key = new Key(name === "0" ? WIDE : SMALL, 8.3, LEANS.slope, LEANS.side); key.press(MEETS[name][0], MEETS[name][1], FEEL); usual.speed = ahead(key).ground!.speed; }
    await press(sound, 150, name); await wait(600); usual.loud = seen.blows[0]!.loud;
    down(sound, name);
    let lands = { ground: 0, speed: 0 };
    for (let ms = 8; ms <= until; ms += 8) { await wait(8); lands = slide(sound, name, to[0] * ms / until, to[1] * ms / until); }
    await wait(150 - until);
    const { top } = up(sound, name);
    await wait(600);
    const [, , ground, back, more] = seen.blows, hard = (ground!.loud / usual.loud) ** 2.5 * usual.speed;
    assert.ok(!more && near(ground, lands.ground) && near(back, top) && !seen.torn, JSON.stringify([seen, lands, top]));
    assert.ok(Math.abs(hard / lands.speed - 1) < 0.1, `it lands with ${lands.speed} m/s and is heard with ${hard}`);
  });
}

const NAMES = ["7", "8", "0"] as const, AWAY = 20;
// The clock of a sound whose output starts late stands still while the key goes on.
for (const lags of [0, 5, 15, 30, 60, 120, 160]) {
  const late = async (t: Context) => ready({ asks: "yes", awake: true, lags }, t);

  test(`a key that has landed is heard, and once, however soon the finger leaves or slides off, when the output starts ${lags} ms late`, async (t) => {
    for (const name of NAMES) for (const held of [5, 30, 56, 58, 62, 68, 72, 80, 90, 150]) for (const event of ["pointerup", "pointercancel"]) {
      const { seen, wait, down, up, sound } = await late(t), plan = down(sound, name);
      await wait(held - WARM);
      const { ground, top } = up(sound, name, event);
      await wait(600);
      // Shortly before it lands there is no time any more to move its landing, by a few milliseconds.
      assert.ok((near(seen.blows[0], ground ?? plan, lags) || held > 45 && near(seen.blows[0], plan, lags)) && near(seen.blows[1], top, lags) && seen.blows.length === 2 && !seen.blows[0]!.cut, `${name}, ${held} ms: ${JSON.stringify([seen, ground ?? plan, top])}`);
    }
  });

  test(`each blow of a key that is pressed twice is heard, but not the one that the second press forestalls, when the output starts ${lags} ms late`, async (t) => {
    for (const name of NAMES) for (const held of [50, 58, 64, 70]) for (const [after, blows] of [[-AWAY, 3], [1, 4], [30, 4], [90, 4]] as const) {
      const { seen, wait, press, now, sound } = await late(t), { top } = await press(sound, held, name);
      await wait(top + after - now());
      await press(sound, held, name);
      await wait(600);
      assert.equal(seen.blows.length, blows, `${name}, ${held} ms, again ${after} ms after it is back: ${JSON.stringify(seen)}`);
    }
  });

  test(`two keys at once are heard both, when the output starts ${lags} ms late`, async (t) => {
    const { seen, wait, down, up, sound } = await late(t);
    down(sound, "7"); await wait(12); down(sound, "8"); await wait(56); up(sound, "7"); await wait(12); up(sound, "8"); await wait(600);
    assert.equal(seen.blows.length, 4, JSON.stringify(seen));
  });
}

for (const [steps, slow] of [[0, 0], [10, 0], [20, 0], [0, 1], [0, 3], [10, 3]] as const) for (const name of NAMES) {
  test(`a press is one landing and one return, whenever the finger leaves: key ${name}, the clock of the sound in steps of ${steps} ms, a page that is ${slow} ms slow`, async (t) => {
    const { seen, wait, press, sound } = await ready({ asks: "yes", awake: true, steps, slow }, t);
    for (let i = 0; i < 120; i++) {
      const before = seen.blows.length, held = 45 + i % 40;
      await press(sound, held, name); await wait(500 + i % 7);
      const blows = seen.blows.slice(before);
      assert.ok(blows.length === 2 && blows.every(({ cut }) => !cut) && !seen.torn, `${held} ms: ${JSON.stringify([blows, seen.stopped.slice(-2), seen.torn])}`);
    }
  });
}

test("a press that no page may be heard for is not heard later", async (t) => {
  const { seen, wait, press, down, up, sound } = await ready({ asks: "yes", finger: "pointerup" }, t);
  // The finger moves the page instead.
  down(sound); await wait(60); up(sound, "7", "pointercancel"); await wait(800);
  assert.deepEqual([seen.made, seen.blows], [[], []]);
  const { top } = await press(sound);
  await wait(300);
  assert.ok(seen.blows.length < 3 && near(seen.blows.at(-1), top), JSON.stringify([seen.blows, top]));
});

test("the browser is asked what the machine plays with when nothing has been at work for a moment, for the page stands still then", async (t) => {
  const { seen, wait, now, down } = browser(t, { asks: "yes", awake: true }), sound = new Sound("");
  await sound.fetch("keys-b.mp3");
  for (const from = now(); now() - from < 2000; await wait(FRAME)) sound.works();
  assert.deepEqual(seen.asked, [], "something is at work");
  const rests = now();
  await wait(1000);
  assert.equal(seen.asked.length, 1);
  assert.ok(seen.asked[0]! >= rests + 200 && seen.asked[0]! < rests + 400, `${seen.asked[0]! - rests} ms after the last of it`);
  down(sound);
  assert.deepEqual(seen.made.map((made) => made.event), DOWN);
});

test("the browser is asked after a few seconds even if something is always at work", async (t) => {
  const { seen, wait, now } = browser(t, { asks: "yes" }), sound = new Sound("");
  await sound.fetch("keys-b.mp3");
  const from = now();
  while (now() - from < 9000) { sound.works(); await wait(FRAME); }
  assert.equal(seen.asked.length, 1);
  assert.ok(seen.asked[0]! >= from + 3000 && seen.asked[0]! < from + 5000, `after ${seen.asked[0]! - from} ms`);
});

// A frame is asked for by the one before it, or by an event shortly before it is due.
for (const wakes of [0, 650]) {
  test(`where a frame takes so long that nobody tells of any work meanwhile, the browser is asked only once a frame has shown that there is none: asked for after ${wakes} ms`, async (t) => {
    const { seen, wait, now } = browser(t, { asks: "yes", beat: 700 }), sound = new Sound(""), until = now() + 3000;
    await sound.fetch("keys-b.mp3");
    const next = (): void => { requestAnimationFrame(() => { sound.works(); if (now() < until) { if (wakes) setTimeout(next, wakes); else next(); } }); };
    next();
    await wait(3000);
    assert.deepEqual(seen.asked, []);
    await wait(3000);
    assert.equal(seen.asked.length, 1);
  });
}

for (const after of [0, 100, 200, 249]) {
  test(`who presses a key ${after} ms after the recording has come is not held up, and the browser is asked no more once there is a sound`, async (t) => {
    const { seen, wait, press } = browser(t, { asks: "yes", awake: true }), sound = new Sound("");
    await sound.fetch("keys-b.mp3");
    await wait(after);
    const { holds, ground, top } = await press(sound);
    await wait(2000);
    assert.equal(holds, 0);
    assert.ok(near(seen.blows[0], ground, 5) && near(seen.blows[1], top), JSON.stringify([seen, ground, top]));
    assert.deepEqual([seen.asked, seen.made.length], [[], 1]);
  });
}
