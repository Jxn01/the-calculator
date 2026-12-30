// Plays the sequence on a canvas of any size with a clock of its own, and measures each frame: its time on the graphics card, and how far it is from
// a converged picture of the same moment.
import { open, type Picture } from "../src/picture/picture.ts";
import { LENGTH, MOMENTS, at } from "./sequence.ts";

type Timer = { TIME_ELAPSED_EXT: number };
interface Asked { width: number; height: number; dpr: number; bottom: number; passes: number; rate: number; /** The number of samples of a picture at rest, and of the one that it is held against. */ enough: number; truth: number; /** Where to stop, in milliseconds; 0: at the end. */ until: number; /** Which of the sequences. */ play: string }

let time = 0, next: FrameRequestCallback | null = null, number = 0;
const real = performance.now.bind(performance), breathe = (): Promise<void> => new Promise((r) => { setTimeout(r, 0); });
window.requestAnimationFrame = (f) => { next = f; return ++number; };
window.cancelAnimationFrame = (id) => { if (id === number) next = null; };
performance.now = () => time;

let canvas: HTMLCanvasElement, gl: WebGL2RenderingContext, timer: Timer | null, picture: Picture, asked: Asked, scene = -1, passes = 1;

let opened = 0;
async function begin(samples: number, enough: number): Promise<void> {
  const from = real();
  picture?.stop();
  canvas = document.createElement("canvas");
  gl = canvas.getContext("webgl2", { alpha: false, antialias: false, depth: false, stencil: false, powerPreference: "high-performance" })!;
  // The picture must do without the timer, as it does in browsers that have none; the timer is needed here.
  const extension = gl.getExtension.bind(gl);
  timer = extension("EXT_disjoint_timer_query_webgl2") as Timer | null;
  gl.getExtension = ((name: string) => (name.includes("timer") ? null : extension(name))) as typeof gl.getExtension;
  passes = samples;
  picture = (await open(canvas, { folder: "surfaces/", enough, passes, first: false }))!;
  opened = real() - from;
  time = 0; next = null; scene = -1;
  picture.resize(asked.width, asked.height, asked.dpr, asked.bottom);
  // Two pictures can be compared only if the leaves sway in both or in neither.
  for (let i = 0; i < 4000 && picture.stats().leaves === false; i++) { picture.show(at(0, asked.play)[0]); await frame(true); await breathe(); }
  if (picture.stats().leaves === false) throw new Error("the leaves never got ready");
}

/** Draws the next frame, if one was asked for, and gives its time on the card in milliseconds. */
async function frame(timed: boolean): Promise<number> {
  const [now, count] = at(time, asked.play), draw = next;
  if (count !== scene) { scene = count; picture.show(now); }
  const run = next ?? draw;
  next = null;
  if (!run) return 0;
  const query = timed && timer ? gl.createQuery() : null;
  if (query) gl.beginQuery(timer!.TIME_ELAPSED_EXT, query);
  run(time);
  if (!query) return 0;
  gl.endQuery(timer!.TIME_ELAPSED_EXT);
  gl.flush();
  while (!gl.getQueryParameter(query, gl.QUERY_RESULT_AVAILABLE)) await breathe();
  const ms = (gl.getQueryParameter(query, gl.QUERY_RESULT) as number) / 1e6;
  gl.deleteQuery(query);
  return ms;
}

function pixels(): Uint8Array {
  const out = new Uint8Array(canvas.width * canvas.height * 4);
  gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  gl.readPixels(0, 0, canvas.width, canvas.height, gl.RGBA, gl.UNSIGNED_BYTE, out);
  return out;
}

const seen = new Map<number, Uint8Array>(), truth = new Map<number, Uint8Array>();
let steps = 0;

/** What a moment is: the number of its frame. */
const frameOf = (ms: number): number => Math.round(ms * asked.rate / 1000);

async function start(what: Asked): Promise<number> {
  asked = what;
  await begin(asked.passes, asked.enough);
  // It starts from rest.
  for (let i = 0; i < 4000 && !picture.stats().still; i++) { await frame(i % 16 === 0); }
  steps = 0;
  return opened;
}

/** Goes on with the sequence for so many frames and gives the time of each. */
async function play(count: number, keep: number[], all: boolean): Promise<{ ms: number[]; done: boolean }> {
  const ms: number[] = [], wanted = new Set([...MOMENTS.map(([t]) => frameOf(t)), ...keep]), last = frameOf(asked.until || LENGTH);
  for (let i = 0; i < count && steps < last; i++, steps++) {
    time = steps * 1000 / asked.rate;
    ms.push(await frame(true));
    if (all || wanted.has(steps)) seen.set(steps, pixels());
  }
  return { ms, done: steps >= last };
}

/** Draws the converged picture of a moment, from nothing. The moments come in order; the way from one to the next is only moved through. */
async function converge(moment: number, fast: number, first: boolean): Promise<number> {
  const end = frameOf(moment), again = !!picture.forget;
  if (first || !again) { await begin(fast, asked.truth); steps = again ? 0 : end; }
  const draws = gl.drawArrays.bind(gl);
  if (again) gl.drawArrays = () => {};
  for (; steps <= end; steps++) { time = steps * 1000 / asked.rate; await frame(false); }
  gl.drawArrays = draws;
  if (again) picture.forget();
  for (let n = 0; n < 4000 && picture.stats().samples < asked.truth; n++) await frame(true);
  truth.set(end, pixels());
  if (picture.stats().samples < asked.truth) throw new Error(`no truth at ${moment} ms`);
  return picture.stats().samples;
}

interface Apart { mean: number; p99: number; over: number; /** The largest and the 99.9th of the mean differences of squares of 8 × 8: ghosts and smears, not grain. */ blocks: number; worst: number; at: [number, number] }

function apart(a: Uint8Array, b: Uint8Array, w: number, h: number, x0: number, y0: number, x1: number, y1: number): Apart {
  const counts = new Uint32Array(256), sums: number[] = [];
  let sum = 0, all = 0, worst = 0, where: [number, number] = [0, 0];
  for (let by = y0; by + 8 <= y1; by += 8) for (let bx = x0; bx + 8 <= x1; bx += 8) {
    const block = [0, 0, 0];
    for (let y = by; y < by + 8; y++) for (let x = bx; x < bx + 8; x++) {
      const k = ((h - 1 - y) * w + x) * 4;
      let most = 0;
      for (let c = 0; c < 3; c++) { const d = a[k + c]! - b[k + c]!; block[c]! += d; most = Math.max(most, Math.abs(d)); }
      counts[most]!++; sum += most; all++;
    }
    const m = Math.max(...block.map(Math.abs)) / 64;
    sums.push(m);
    if (m > worst) { worst = m; where = [bx, by]; }
  }
  let p99 = 255, left = all * 0.01;
  for (; p99 > 0 && (left -= counts[p99]!) > 0; p99--);
  sums.sort((p, q) => p - q);
  return { mean: sum / all, p99, over: counts.slice(9).reduce((p, q) => p + q, 0) / all * 100, blocks: sums[Math.floor(sums.length * 0.999)] ?? 0, worst, at: where };
}

/** How far a frame is from the truth, in steps of a screen: everywhere, and on the calculator with its tape and shadow. */
function compare(moment: number): { all: Apart; near: Apart } {
  const k = frameOf(moment), a = seen.get(k)!, b = truth.get(k)!, w = canvas.width, h = canvas.height, keys = Object.values(picture.places().keys), d = asked.dpr;
  const left = Math.min(...keys.map((r) => r.x)), right = Math.max(...keys.map((r) => r.x + r.width)), end = Math.max(...keys.map((r) => r.y + r.height)), m = (right - left) * 0.12;
  const box = [Math.max(0, (left - m) * d), 0, Math.min(w, (right + m) * d), Math.min(h, (end + m) * d)].map(Math.round) as [number, number, number, number];
  return { all: apart(a, b, w, h, 0, 0, w, h), near: apart(a, b, w, h, ...box) };
}

/** A frame, the truth, or eight times their difference, as a PNG in base64. The box is in pixels from the top left corner. */
async function image(kind: "seen" | "truth" | "apart", frameNumber: number, box: [number, number, number, number] | null, zoom = 1): Promise<string> {
  const a = (kind === "truth" ? truth : seen).get(frameNumber)!, b = kind === "apart" ? truth.get(frameNumber)! : null, w = canvas.width, h = canvas.height;
  const [x0, y0, bw, bh] = box ?? [0, 0, w, h], out = new OffscreenCanvas(bw * zoom, bh * zoom), pen = out.getContext("2d")!, data = pen.createImageData(bw * zoom, bh * zoom);
  for (let y = 0; y < bh * zoom; y++) for (let x = 0; x < bw * zoom; x++) {
    const k = ((h - 1 - y0 - Math.floor(y / zoom)) * w + x0 + Math.floor(x / zoom)) * 4, i = (y * bw * zoom + x) * 4;
    for (let c = 0; c < 3; c++) data.data[i + c] = b ? 128 + 8 * (a[k + c]! - b[k + c]!) : a[k + c]!;
    data.data[i + 3] = 255;
  }
  pen.putImageData(data, 0, 0);
  const bytes = new Uint8Array(await (await out.convertToBlob({ type: "image/png" })).arrayBuffer());
  let text = "";
  for (let i = 0; i < bytes.length; i += 32768) text += String.fromCharCode(...bytes.subarray(i, i + 32768));
  return btoa(text);
}

Object.assign(window, { record: { frame, start, play, converge, compare, image, frameOf, real, stats: () => picture.stats(), moments: MOMENTS } });
