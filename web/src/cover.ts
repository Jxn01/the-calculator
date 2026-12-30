// What is laid over the plain face when the page already works: the picture, or its photograph where no graphics card draws it, and the sound. It is fetched
// then, and laid over the plain face once there is something to see. If it never comes, or goes again, the plain face is there as if nothing had been.
import { beside } from "./beside.ts";
import { keep } from "./keep.ts";
import { DRAWS, isSoftware } from "./picture/card.ts";
import type { Listener } from "./picture/motion.ts";
import type { Picture, Scene } from "./picture/picture.ts";

/** Whether the photographs lie beside this file: the build knows. */
declare const STILLS: boolean;

/** What can cover the plain face. */
export type View = Pick<Picture, "show" | "resize" | "listen" | "stop"> & { stats(): { frames: number; /** Whether it is finished, if it does not come all at once. */ still?: boolean } };

/** Above a phone's window its browser has a bar in the page's own colour: over so many pixels the desk goes over into it. */
const BROW = 28;

/** Nobody waits for anything when nothing has happened for so many milliseconds. */
const REST = 500;

export class Cover {
  /** Whether it hides everything below it. */
  over = false;
  /** The colour the view has at its upper edge at an hour, once somebody knows. */
  brow: ((hour: number) => readonly number[]) | null = null;
  readonly #canvas: HTMLCanvasElement;
  readonly #calm: boolean;
  readonly #changed: () => void;
  #view: View | null = null;
  /** What is laid over the plain face: the canvas of the picture, or the photograph. */
  #layer: HTMLElement;
  #sound: Listener | null = null;
  #scene: Scene | null = null;
  #size: Parameters<Picture["resize"]> | null = null;
  /** Counts how often it came or left, so that one who waits for it to come knows when that is over. */
  #turn = 0;

  /** `changed` is told when it begins to hide the plain face, and when it does so no longer. */
  constructor(canvas: HTMLCanvasElement, calm: boolean, changed: () => void) {
    this.#canvas = this.#layer = canvas;
    this.#calm = calm;
    this.#changed = changed;
  }

  /** Fetches what this browser can show, and the sound to it. When all of it stands and no key is held, the page is kept for the next time. */
  async open(): Promise<void> {
    if (await this.#picture().catch(() => false) || await this.#still()) {
      const { Sound } = await import(beside("sound.js")) as typeof import("./sound/sound.ts"), sound = new Sound(beside("./"));
      this.#sound = sound;
      this.#view?.listen(sound);
      await sound.fetch("keys-b.mp3");
    }
    let before;
    // Nothing is drawn where nobody looks, and nothing is waited for there.
    do { before = this.#scene; await new Promise((rested) => { setTimeout(() => requestAnimationFrame(rested), REST); }); }
    while (before !== this.#scene || before?.down.size || this.#view && !(this.over && this.#view.stats().still !== false));
    await keep();
  }

  /** Opens the picture. Gives whether there is one: some browsers have no graphics card to draw it with. */
  async #picture(): Promise<boolean> {
    const canvas = this.#canvas;
    // Asked for here, so that a browser without a card is not sent for the picture, and one with a card is ready when it comes.
    const gl = canvas.getContext("webgl2", DRAWS), info = gl?.getExtension("WEBGL_debug_renderer_info");
    if (!gl || isSoftware(String(gl.getParameter(info ? info.UNMASKED_RENDERER_WEBGL : gl.RENDERER)))) {
      gl?.getExtension("WEBGL_lose_context")?.loseContext();
      canvas.hidden = true;
      return false;
    }
    const module = await import(beside("picture.js")) as typeof import("./picture/picture.ts");
    let broken = false, picture: Picture | null = null;
    picture = await module.open(canvas, { folder: beside("./"), calm: this.#calm, failed: () => {
      broken = true;
      // It may tell of it more than once, and by then the photograph is there.
      if (picture && this.#view === picture) { this.#drop(); void this.#still(); }
    } });
    if (broken) picture?.stop();
    if (broken || !picture) return false;
    canvas.addEventListener("webglcontextlost", () => { if (this.#view === picture) this.#leave(); });
    canvas.addEventListener("webglcontextrestored", () => { if (this.#view === picture) this.#come(); });
    this.#lay(picture, canvas, module.brow);
    return true;
  }

  /** Opens the photograph. Gives whether there is one. */
  async #still(): Promise<boolean> {
    if (!STILLS) return false;
    const { Still } = await import(beside("still.js")) as typeof import("./still.ts");
    const still = new Still({ calm: this.#calm, changed: this.#changed, failed: () => this.#drop() });
    this.#canvas.after(still.layer);
    this.#lay(still, still.layer, still.brow);
    return true;
  }

  #lay(view: View, layer: HTMLElement, brow: Cover["brow"]): void {
    [this.#view, this.#layer, this.brow] = [view, layer, brow];
    if (this.#size) view.resize(...this.#size);
    if (this.#scene) view.show(this.#scene);
    view.listen(this.#sound);
    this.#come();
  }

  #drop(): void {
    this.#leave();
    this.#view?.stop();
    this.#view = this.brow = null;
  }

  resize(width: number, height: number, dpr: number, bottom: number): void {
    this.#size = [width, height, dpr, bottom, matchMedia("(pointer: coarse)").matches ? BROW : 0];
    this.#view?.resize(...this.#size);
  }

  show(scene: Scene): void {
    this.#scene = scene;
    this.#view?.show(scene);
  }

  /** Shows the view as soon as it has drawn itself. */
  #come(): void {
    const view = this.#view, layer = this.#layer, turn = ++this.#turn;
    if (!view) return;
    const before = view.stats().frames, look = (): void => {
      if (turn !== this.#turn) return;
      if (view.stats().frames === before) { requestAnimationFrame(look); return; }
      // What was drawn is on the screen with the next frame.
      requestAnimationFrame(() => {
        if (turn !== this.#turn) return;
        layer.classList.add("seen");
        // For who wants less motion there is none to wait for.
        Promise.all(layer.getAnimations().map((fade) => fade.finished)).then(() => this.#hide(layer.classList.contains("seen")), () => undefined);
      });
    };
    requestAnimationFrame(look);
  }

  #leave(): void {
    this.#turn++;
    this.#layer.classList.remove("seen");
    this.#hide(false);
  }

  /** What is below is not drawn while nobody sees it, but its keys are still the ones that are pressed. */
  #hide(over: boolean): void {
    this.over = over;
    this.#canvas.parentElement!.classList.toggle("over", over);
    this.#changed();
  }
}
