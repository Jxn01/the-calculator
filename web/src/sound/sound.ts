// Lets keys and printer be heard. What each will do is known when it begins, so every blow is laid on the clock of the sound before it happens.
import type { Key } from "../picture/dome.ts";
import type { KeyName } from "../picture/layout.ts";
import type { Listener } from "../picture/motion.ts";
import type { Line } from "../picture/paper.ts";
import { ahead } from "./ahead.ts";
import { Keys, type KeyTakes, type Take } from "./keys.ts";
import { Printer, type PrinterTakes } from "./printer.ts";
import { RATE, fetchTakes } from "./takes.ts";

/** After so many milliseconds without a key the sound sleeps, and with it the part of the machine that plays it. */
const SLEEPS = 30000;
/** So many times as loud as can be played is still taken, and made softer above the bend. */
const ROOM = 4, BEND = 0.6;
/** What is late by less than this many milliseconds is played whole; what is later begins in its middle, as if it had been heard from the start. */
const LATE = 5;

/** Nobody is at work when for so many milliseconds no key, no digit and no paper has moved. For that nobody waits longer than this. */
const QUIET = 250, PATIENCE = 4000;

/** Goes on when the next frame has been drawn. */
const drawn = (then: () => void): void => { requestAnimationFrame(() => { setTimeout(then); }); };

/** Something that is being played, or will be: when it begins, by the clock of the page and by that of the sound, which stands still until its output starts and then goes in steps. */
interface Voice { source: AudioBufferSourceNode; begins: number; starts: number }
interface Finger { take: Take; blows: [Voice | null, Voice | null] }

export class Sound implements Listener {
  private keys: Keys | null = null;
  private printer: Printer | null = null;
  private context: AudioContext | null = null;
  private out: AudioNode | null = null;
  private refused = false;
  /** Whether this is Safari. It makes the sound in no time, but a page is heard there only when that is done, or the sound woken, within the event of the touch itself. */
  private readonly strict = "GestureEvent" in globalThis;
  /** Whether nobody waits when the sound is made now. What takes long is that the browser finds out what the machine plays with: either it has, or the key has been seen going down. */
  private free = false;
  /** When something was last at work. */
  private worked = 0;
  private readonly fingers = new Map<KeyName, Finger>();
  private readonly playing = new Set<AudioBufferSourceNode>();
  /** What should be heard while the sound is still waking up. */
  private waiting: (() => void)[] = [];
  private sleep: ReturnType<typeof setTimeout> | undefined;
  private readonly folder: string;

  /** Folder: where the recordings are. */
  constructor(folder: string) {
    this.folder = folder;
    document.addEventListener("visibilitychange", () => { if (document.hidden) this.hush(); });
    // On a phone a page may begin to sound only when a finger comes up. Browsers differ in which of its events they count, so whatever still waits asks again with each.
    for (const end of ["touchend", "click"]) document.addEventListener(end, () => { this.attempt(() => { if (this.waiting.length) this.wake(); }); });
  }

  /** Fetches the recordings, the keys first. Until they are here, and without them, everything is silent. */
  async fetch(keys: string): Promise<void> {
    try {
      this.keys = new Keys(await fetchTakes<KeyTakes>(this.folder + keys));
      void this.ask();
      this.printer ??= new Printer(await fetchTakes<PrinterTakes>(`${this.folder}printer.mp3`));
    } catch { /* a calculator without sound is still one */ }
  }

  /** Has the browser find out what the machine plays with, without a sound. To answer it has to look, so that any answer will do. */
  private async ask(): Promise<void> {
    const player = new Audio() as Partial<HTMLAudioElement>;
    if (this.strict || !player.setSinkId) return;
    // Chrome lets the page stand still until it knows: for 40 milliseconds, and for seconds where the machine's sound does not answer. Not while somebody is at work.
    // Work is told of with each frame, so that a frame that takes long has to be waited for.
    this.works();
    for (let rest = QUIET, late = this.worked + PATIENCE; rest > 0; rest = Math.min(this.worked + QUIET, late) - performance.now()) await new Promise<void>((go) => { setTimeout(() => { drawn(go); }, rest); });
    if (this.context) return;
    await player.setSinkId("default").catch(() => undefined);
    this.free = true;
  }

  works(): void { this.worked = performance.now(); }

  key(name: KeyName, key: Key, came: boolean, ago: number): void {
    const { keys } = this;
    if (!keys) return;
    this.sound(true, (since) => {
      const press = ahead(key, ago), before = this.fingers.get(name);
      const finger: Finger = came || !before ? { take: keys.take(name, press.ground?.speed ?? 0), blows: [null, null] } : before;
      this.fingers.set(name, finger);
      return () => {
        for (const part of [0, 1] as const) {
          const old = before?.blows[part], blow = part ? press.top : press.ground, clip = blow && keys.clip(finger.take, part, blow.speed);
          const when = clip ? since + blow!.at - clip.lead / RATE * 1000 : 0, now = performance.now();
          // What has begun rings on. A finger can call off a return, but no landing, for every stroke goes to the ground: that is only moved, while no corner has touched yet and it can still be heard whole.
          const stays = !!old && (old.begins <= now || old.starts <= this.context!.currentTime || !part && (press.landed || when <= now));
          if (old && !stays) old.source.stop();
          if (came || !stays) finger.blows[part] = clip ? this.play(clip.data, when) : null;
        }
      };
    });
  }

  line(line: Line, ago: number): void {
    const { printer } = this;
    if (printer) this.sound(false, (since) => { const { data, from } = printer.line(line); return () => { this.play(data, since - ago + from); }; });
  }

  /** Works something out, and plays it as soon as the sound is awake. Touched: a finger is there, and only then may a page begin to sound. */
  private sound(touched: boolean, what: (since: number) => () => void): void {
    if (this.refused || document.hidden || !touched && !this.context && !this.waiting.length) return;
    this.attempt(() => { this.waiting.push(what(performance.now())); this.wake(); });
  }

  /** Where something goes wrong with the sound, everything is silent from then on. */
  private attempt(what: () => void): void {
    try { what(); } catch { this.refused = true; this.waiting = []; }
  }

  /** Wakes the sound, or makes it when it is wanted for the first time: no key waits for that. */
  private wake(): void {
    if (!this.context && !this.strict) {
      if (!this.free) {
        drawn(() => { if (this.waiting.length) { this.free = true; this.attempt(() => { this.wake(); }); } });
        return;
      }
      // To a browser a finger has touched the page only when it comes up, and before that it complains about a page that wants to be heard.
      if ((navigator as Partial<Navigator>).userActivation?.hasBeenActive === false) return;
    }
    this.run();
  }

  private run(): void {
    if (!this.context) {
      // On a phone it is a small sound beside others: it stops no music, and is silent when the phone is.
      const session = (navigator as unknown as { audioSession?: { type: string } }).audioSession;
      if (session) session.type = "ambient";
      const context = this.context = new AudioContext({ latencyHint: "interactive", sampleRate: RATE });
      // Many keys at once are made softer rather than cut off.
      const low = new GainNode(context, { gain: 1 / ROOM }), curve = new Float32Array(2049), rest = 0.98 - BEND;
      for (let i = 0; i < curve.length; i++) { const x = (i / 1024 - 1) * ROOM, over = Math.abs(x) - BEND; curve[i] = over < 0 ? x : Math.sign(x) * (BEND + rest * Math.tanh(over / rest)); }
      low.connect(new WaveShaperNode(context, { curve })).connect(context.destination);
      this.out = low;
    }
    clearTimeout(this.sleep);
    this.sleep = setTimeout(() => { this.hush(); }, SLEEPS);
    const play = (): void => { for (const each of this.waiting.splice(0)) each(); };
    // After a call and after a rest it does not run yet, and in some browsers when it has just been made.
    if (this.context.state === "running") play(); else void this.context.resume().then(play).catch(() => undefined);
  }

  /** Nothing more is heard, and nothing of it later. */
  private hush(): void {
    this.waiting = [];
    for (const source of this.playing) source.stop();
    void this.context?.suspend().catch(() => undefined);
  }

  /** Plays something that begins at a moment of the page's clock. */
  private play(data: Float32Array<ArrayBuffer>, when: number): Voice | null {
    const context = this.context!, wait = (when - performance.now()) / 1000, late = wait < -LATE / 1000 ? -wait : 0;
    if (late * RATE >= data.length) return null;
    const buffer = new AudioBuffer({ length: data.length, sampleRate: RATE });
    buffer.copyToChannel(data, 0);
    const source = new AudioBufferSourceNode(context, { buffer }), starts = context.currentTime + Math.max(0, wait);
    source.connect(this.out!);
    source.start(starts, late);
    this.playing.add(source);
    source.onended = () => { this.playing.delete(source); source.disconnect(); };
    return { source, begins: when, starts };
  }
}
