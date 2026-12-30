// A picture that is made step by step: the clock stands still between two frames, and chance begins afresh for every picture. So two pictures of a moment
// are pictures of the same moment, and what differs between them is what was changed.
import { open, type Picture, type Scene } from "../src/picture/picture.ts";
import { chance } from "../src/picture/stage.ts";

export interface Held {
  picture: Picture;
  show(scene: Scene): void;
  /** Lets so many milliseconds pass and draws, or lets them only pass. */
  go(ms: number, drawn?: boolean): void;
  /** Begins the picture afresh, and chance with it. */
  afresh(): void;
  /** What is on the canvas, from the lower left corner. */
  read(width: number, height: number): Uint8Array;
}

/** change: what the card is given instead of a shader's text. */
export async function held({ change, ...options }: { passes: number; enough: number; change?: (shader: string) => string }): Promise<Held | null> {
  let now = 1000, next: FrameRequestCallback | null = null, sample = 0;
  performance.now = () => now;
  window.requestAnimationFrame = (f) => { next = f; return 1; };
  window.cancelAnimationFrame = () => { next = null; };
  const canvas = document.createElement("canvas"), gl = canvas.getContext("webgl2", { alpha: false, preserveDrawingBuffer: true })!, source = gl.shaderSource.bind(gl);
  if (change) gl.shaderSource = (shader, text) => { source(shader, change(text)); };
  const picture = await open(canvas, { folder: "surfaces/", ...options, first: false });
  if (!picture) return null;
  const sets = gl.uniform2fv.bind(gl) as (at: WebGLUniformLocation | null, v: Float32Array) => void, many = chance(0).length, draws = gl.drawArrays.bind(gl);
  gl.uniform2fv = ((at: WebGLUniformLocation | null, v: Float32Array): void => { sets(at, v.length === many ? chance(sample++) : v); }) as typeof gl.uniform2fv;
  return {
    picture,
    show(scene) { picture.show(scene); },
    go(ms, drawn = true) {
      const draw = next;
      now += ms; next = null;
      gl.drawArrays = drawn ? draws : () => { /* only the time passes */ };
      draw?.(now);
    },
    afresh() { picture.forget!(); sample = 0; },
    read(width, height) {
      const out = new Uint8Array(width * height * 4);
      gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.readPixels(0, 0, width, height, gl.RGBA, gl.UNSIGNED_BYTE, out);
      return out;
    },
  };
}
