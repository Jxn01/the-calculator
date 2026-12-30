// The picture of the calculator: a ray tracer that keeps what it knows while things move, refines itself while nothing does, and then rests.
import { DRAWS, isSoftware } from "./card.ts";
import { places, type Places } from "./layout.ts";
import { Motion, type Listener, type Scene } from "./motion.ts";
import { Pace } from "./pace.ts";
import { Stage, type Quiet } from "./stage.ts";
import { fetchSurfaces } from "./surfaces.ts";

export type { KeyName, Places } from "./layout.ts";
export { brow } from "./light.ts";
export type { Scene } from "./motion.ts";

export interface Picture {
  show(scene: Scene): void;
  /**
   * In CSS pixels. The lowest part of the window, bottom, belongs to the device: env(safe-area-inset-bottom). Where the device puts a bar of one colour
   * above the picture, brow says over how many pixels the desk ends in the colour that brow() gives, so that no line is seen between them.
   */
  resize(width: number, height: number, dpr: number, bottom?: number, brow?: number): void;
  places(): Places;
  /** The time of a frame on the card, where it can tell; the samples every pixel has; the part of the full resolution; the time between two frames of the screen; how many frames there were. */
  stats(): { ms: number; samples: number; scale: number; beat: number; frames: number; still: boolean; /** Whether the leaves can sway by now: their part is made ready after the first picture. */ leaves: boolean };
  /** Who wants to know when a finger comes to a key or leaves it, so that it can be heard. */
  listen(to: Listener | null): void;
  /** Starts the picture again from nothing, as if nothing were known of it. */
  forget(): void;
  stop(): void;
}

export interface Options {
  /** Where the pictures of the surfaces are. */
  folder?: string;
  /** Samples per pixel after which the picture is finished. */
  enough?: number;
  /** Samples per pixel in one frame. Without it the pace of the screen and the speed of the card decide. */
  passes?: number;
  /** Whether a torn end of paper stands out of the slot while nothing is printed. */
  stub?: boolean;
  /** For people who ask for less motion: digits, paper, light and camera change at once. */
  calm?: boolean;
  /** Whether a simple picture stands while the card prepares the whole one; "only" stays with it. */
  first?: boolean | "only";
  /** How much of what a real camera adds is seen, from 0 to 1: grain and spots of colour, a veil over the dark, edges a little too sharp. */
  camera?: number;
  /** Told when the card refuses a program after the picture has opened. */
  failed?: (error: unknown) => void;
}

/**
 * The card prepares its large programs when nothing has moved for so many milliseconds. Who never pauses gets the whole picture as well: after so many it
 * comes anyway, with a breath between two programs.
 */
const QUIET = 250, PATIENCE = 4000, BREATH = 600;

/** Whether a card can draw the picture. That also asks it for what it does only when asked. */
function fits(gl: WebGL2RenderingContext): boolean {
  const info = gl.getExtension("WEBGL_debug_renderer_info");
  return Stage.fits(gl) && !isSoftware(String(gl.getParameter(info ? info.UNMASKED_RENDERER_WEBGL : gl.RENDERER)));
}

/**
 * Opens the picture on a canvas, or gives null where there is no graphics card to draw it. It takes keys, light and size at once and is seen a moment
 * later; without a first picture it opens when the whole one is ready.
 */
export async function open(canvas: HTMLCanvasElement, { folder = "./", enough = 512, passes = 0, stub = true, calm = false, first = true, camera = 1, failed }: Options = {}): Promise<Picture | null> {
  const gl = canvas.getContext("webgl2", DRAWS);
  if (!gl || !fits(gl)) return null;
  const motion = new Motion({ stub, calm }), dot = new Uint8Array(4);
  let size = { width: 0, height: 0, bottom: 0, brow: 0 }, pixels: [number, number] = [0, 0], given: Scene | null = null, stopped = false, moving = false, drew = false, scale = 1, frames = 0;
  let stage: Stage | null = null, pace = new Pace(), touched = 0, asked = 0;
  /** Resolves when nothing has moved for a moment, when it has been waited for long enough, or at once where nobody looks. */
  const quiet = async (began: number): Promise<Quiet> => {
    for (const from = performance.now(); !document.hidden && !stopped; await new Promise((r) => { setTimeout(r, 30); })) {
      const now = performance.now();
      if (frames && !moving && now - touched >= QUIET) return "calm";
      if (now - began > PATIENCE && now - from > BREATH) return "late";
    }
    return "calm";
  };
  const prepare = async (next: Stage): Promise<void> => {
    const wanted = (): boolean => !stopped && next.lives, gaps: number[] = [];
    // Until the whole picture is there, the screen tells how often it wants one.
    let before = 0, ear = requestAnimationFrame(function listen(now) { if (before) gaps.push(now - before); before = now; ear = requestAnimationFrame(listen); });
    try {
      await next.open();
      // Tools that count their samples want the whole picture and nothing before it.
      if (passes || !first) { await next.dim(); next.skip(); await next.grow(() => Promise.resolve(wanted() && "calm")); }
      if (!wanted()) return;
      pace.listen(gaps);
      stage = next;
      if (given && size.width) { cancelAnimationFrame(asked); draw(performance.now()); }
      if (!next.grown) {
        await next.dim();
        wake();
        if (first === "only") return;
        const began = performance.now();
        await next.grow(async () => { const when = await quiet(began); return wanted() && when; });
        pace.listen(gaps);
        wake();
      }
    } finally { cancelAnimationFrame(ear); }
    // Nobody waits for the leaves.
    next.sway(async () => { while (wanted() && (moving || !next.still)) await new Promise((r) => { setTimeout(r, 100); }); return wanted(); }).catch(refused);
  };
  const refused = (error: unknown): void => { if (failed) failed(error); else throw error; };

  function wake(): void {
    if (!asked && !stopped && stage && given && size.width) asked = requestAnimationFrame(draw);
  }

  /** The first picture. One of its frames is timed, and after that it is as smooth as the card can make it. */
  function begin(on: Stage): void {
    const { trial } = on, once = (): number => on.begin(motion, size, canvas);
    trial.told((ms, passes) => { on.pass = ms / passes; });
    if (on.pass) on.passes = Math.max(1, Math.floor(pace.beat * 0.6 / on.pass));
    if (on.pass || trial.waits) once(); else trial.time(once);
    frames++;
    drew = moving || !on.dimmed || !!trial.waits;
    if (drew) wake();
  }

  function draw(now: number): void {
    asked = 0;
    const on = stage;
    if (stopped || !on || gl!.isContextLost()) return;
    pace.tick(now, drew);
    on.clock.told((ms, work) => { pace.spent(ms, work); });
    moving = motion.step(now);
    if (moving) touched = now;
    // The canvas gets its new size only now, together with its new picture: until then the old one stays in sight.
    if (canvas.width !== pixels[0]) canvas.width = pixels[0];
    if (canvas.height !== pixels[1]) canvas.height = pixels[1];
    if (!on.grown) { begin(on); return; }
    const began = performance.now(), waits = pace.asks(on.clock.tells, moving);
    const work = on.clock.time(() => on.draw(motion, size, canvas, (all, part, everywhere, unfinished, sways, waiting) => {
      const plan = pace.plan(all, part, everywhere, unfinished, sways, waiting);
      if (passes) {
        plan.scale = plan.strips = 1; plan.whole = everywhere || unfinished ? passes : 0;
        plan.part = Math.min(32, Math.max(2, Math.floor((passes - (plan.whole ? 1 : 0)) / Math.max(waiting.reduce((n, p) => n + p.size, part), 1e-3))));
        plan.later = waiting.map((p) => [Math.min(plan.part, p.need), 1]);
      }
      scale = plan.scale;
      return plan;
    }));
    // Reading one dot back waits until the card is done with the frame: that is a clock which every card has.
    if (waits) { gl!.readPixels(0, 0, 1, 1, gl!.RGBA, gl!.UNSIGNED_BYTE, dot); pace.spent(Math.max(0.5, performance.now() - began), work); }
    frames++;
    drew = moving || !on.still;
    if (drew) wake();
  }

  canvas.addEventListener("webglcontextlost", (event) => { event.preventDefault(); stage = null; cancelAnimationFrame(asked); asked = 0; });
  canvas.addEventListener("webglcontextrestored", () => {
    if (stopped) return;
    // It need not be the same card, and it knows nothing of what the one before was asked.
    if (!fits(gl)) { refused(new Error("a card that cannot draw the picture")); return; }
    pace = new Pace();
    motion.soil();
    prepare(new Stage(gl, enough, camera, () => fetchSurfaces(folder))).catch(refused);
  });

  const whole = prepare(new Stage(gl, enough, camera, () => fetchSurfaces(folder)));
  if (passes || !first) await whole; else whole.catch(refused);
  return {
    show(next) {
      // Not only when it is drawn: while the card ends a program there is no frame.
      if (next.down.size || given?.down.size) touched = performance.now();
      given = next;
      motion.air = !!stage?.airy && (passes > 0 || pace.roomForLeaves(pixels[0] * pixels[1] / 1e6));
      motion.show(next, performance.now());
      wake();
    },
    resize(width, height, dpr, bottom = 0, brow = 0) {
      size = { width, height, bottom, brow };
      pixels = [Math.max(1, Math.round(width * dpr)), Math.max(1, Math.round(height * dpr))];
      wake();
    },
    places: () => places(size.width, size.height, given?.tape.length ?? 0, size.bottom),
    stats: () => ({ ms: pace.ms, samples: stage?.least ?? 0, scale, beat: pace.beat, frames, still: !moving && !!stage?.still, leaves: !!stage?.airy }),
    stop() {
      stopped = true;
      cancelAnimationFrame(asked);
      gl.getExtension("WEBGL_lose_context")?.loseContext();
    },
    listen(to) { motion.listener = to; },
    forget() { stage?.forget(); wake(); },
  };
}
