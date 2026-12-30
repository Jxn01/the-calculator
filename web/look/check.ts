// Checks parts of the shaders on the graphics card itself, each with a control that must be noticed.
import { MERGE, SAMPLE, camera } from "../src/picture/history.ts";
import { CELLS, DEPTH, DISPLAY, GRID, TAPE, places, solid, type KeyName } from "../src/picture/layout.ts";
import { SHADE, SHADE_ROOM } from "../src/picture/leaves.ts";
import { DESK, light } from "../src/picture/light.ts";
import { open, type Picture, type Scene } from "../src/picture/picture.ts";
import { RAYS, VERTEX } from "../src/picture/shade.ts";
import { TAPE_PIECES, f } from "../src/picture/measures.ts";
import { SHAPES, capsOf } from "../src/picture/shapes.ts";
import { fetchSurfaces } from "../src/picture/surfaces.ts";
import { TONE, tone } from "../src/picture/tone.ts";
import { held } from "./held.ts";
import { prints } from "./print.ts";
import { scene } from "./scenes.ts";

const SIDE = 512;
const HEAD = "#version 300 es\nprecision highp float; precision highp int;";
/** The search for one key once more, with steps enough. */
const patient = /float meetKey\([^]*?\n}\n/.exec(SHAPES)![0].replace("float meetKey(", "float meetPatiently(").replace(/i<\d+;/, "i<30;");
const keys = (step: string, each = "meetKey"): string => /* glsl */ `${HEAD}
${SHAPES.replace("vec2 g=vec2(o.x+d.x*t-PAD.x,PAD.y-o.y-d.y*t)/STEP;", `vec2 g=vec2(o.x+d.x*t-PAD.x,PAD.y-o.y-d.y*t)/STEP${step};`)}
${patient}
uniform float run; out vec4 color;
void main() {
  vec4 r=fract(sin(vec4(dot(gl_FragCoord.xy,vec2(12.98,78.23)),dot(gl_FragCoord.yx,vec2(39.34,11.13)),dot(gl_FragCoord.xy,vec2(73.15,52.23)),dot(gl_FragCoord.yx,vec2(9.15,83.15)))+run)*vec4(43758.54,24634.63,56445.23,13758.77));
  vec4 s=fract(r*vec4(91.7,73.3,57.1,37.9));
  vec3 o=vec3((r.xy*2.-1.)*vec2(45,70),TOP+KEY+RISE+.05+3.*r.z*r.z), d=normalize(vec3(r.w*2.-1.,s.x*2.-1.,-.04-s.y*s.y))+1e-6, inv=1./d;
  Hit fast=Hit(FAR,NOTHING,-1), slow=fast;
  meetKeys(o,d,inv,-1,fast);
  for (int i=0;i<20;i++) { vec4 c; int id=keyOf(ivec2(i%5,i/5),c); float t=${each}(o,d,inv,id,slow.t); if (t<slow.t) slow=Hit(t,ON_KEY,id); }
  bool same=fast.key==slow.key&&(slow.key<0||abs(fast.t-slow.t)<.01);
  color=vec4(same?0.:1.,slow.key<0?0.:1.,0,1);
}`;
const curve = (code: string): string => /* glsl */ `${HEAD}
${code}
out vec4 color;
void main() { vec2 g=floor(gl_FragCoord.xy); color=vec4(tone(vec3(mod(g.x,8.),floor(g.x/8.),g.y)/vec3(7,63,511)*vec3(3,2,4)),1); }`;

/** Draws one fragment shader and gives back its bytes. */
function run(gl: WebGL2RenderingContext, fragment: string, numbers: Record<string, readonly number[]> = {}): Uint8Array {
  const program = gl.createProgram();
  for (const [kind, text] of [[gl.VERTEX_SHADER, VERTEX], [gl.FRAGMENT_SHADER, fragment]] as const) {
    const s = gl.createShader(kind)!;
    gl.shaderSource(s, text); gl.compileShader(s); gl.attachShader(program, s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s) ?? "");
  }
  gl.linkProgram(program); gl.useProgram(program);
  gl.uniform4fv(gl.getUniformLocation(program, "caps"), capsOf(CELLS.flatMap((_, i) => [(i * 7 % 20) / 20, (i * 3 % 5 - 2) / 120, (i % 3 - 1) / 120])));
  gl.uniform1fv(gl.getUniformLocation(program, "bend"), Float32Array.from({ length: TAPE_PIECES + 2 }, (_, i) => 3 + 0.03 * i * i + Math.sin(i)));
  for (const [name, v] of Object.entries(numbers)) {
    const at = gl.getUniformLocation(program, name);
    if (v.length === 1) gl.uniform1f(at, v[0]!); else if (v.length === 2) gl.uniform2f(at, v[0]!, v[1]!); else gl.uniform3f(at, v[0]!, v[1]!, v[2]!);
  }
  gl.viewport(0, 0, SIDE, SIDE);
  gl.drawArrays(gl.TRIANGLES, 0, 3);
  const out = new Uint8Array(SIDE * SIDE * 4);
  gl.readPixels(0, 0, SIDE, SIDE, gl.RGBA, gl.UNSIGNED_BYTE, out);
  return out;
}

const ones = (out: Uint8Array, channel: number): number => out.reduce((n, v, i) => n + (i % 4 === channel && v ? 1 : 0), 0);

/** The largest distance, in steps of a screen, between the shader's tone curve and the one the tests run on. */
function apart(out: Uint8Array): number {
  let most = 0;
  for (let y = 0; y < SIDE; y++) for (let x = 0; x < SIDE; x++) {
    const want = tone([x % 8 / 7 * 3, Math.floor(x / 8) / 63 * 2, y / 511 * 4]);
    for (let c = 0; c < 3; c++) most = Math.max(most, Math.abs(Math.min(1, Math.max(0, want[c]!)) * 255 - out[(y * SIDE + x) * 4 + c]!));
  }
  return most;
}

/** Draws which key every pixel of a window shows, and counts those where a finger would find another one than the eye. */
function mistaken(gl: WebGL2RenderingContext, turn: "along" | "laid"): { wrong: number; seen: number } {
  const size = { width: 390, height: 844, bottom: 34 }, c = camera(size, SIDE, SIDE, [0, 0]), step = size.width / SIDE, tall = size.height / SIDE;
  const out = run(gl, /* glsl */ `${HEAD}
uniform vec3 view, eye; uniform vec2 stretch; out vec4 color;
${SHAPES}
void main() {
  vec3 d=normalize(vec3(view.xy+${turn}((gl_FragCoord.xy-${f(SIDE / 2)})*stretch)*view.z,TOP)-eye)+vec3(1e-6,1.3e-6,0); Hit h=meet(eye,d,NOTHING,-1);
  color=vec4(h.what==ON_KEY?float(h.key+1)/255.:0.);
}`, { view: c.view, eye: c.eye, stretch: [step / tall, 1] });
  const keys = Object.entries(places(size.width, size.height, 0, size.bottom).keys).map(([name, r]) => ({ id: CELLS.indexOf(name as KeyName) + 1, r }));
  let wrong = 0, seen = 0;
  for (let y = 0; y < SIDE; y++) for (let x = 0; x < SIDE; x++) {
    const id = out[(y * SIDE + x) * 4]!, px = (x + 0.5) * step, py = size.height - (y + 0.5) * tall, air = 3;  // the walls of a key are seen as well
    if (!id) continue;
    seen++;
    const under = keys.find(({ r }) => px > r.x - air && px < r.x + r.width + air && py > r.y - air && py < r.y + r.height + air);
    if (under?.id !== id) wrong++;
  }
  return { wrong, seen };
}

/** Rays from the eye to points of the tape, half of them to where two of its pieces meet, and a quarter to the bent corner. Its sides are uneven, so none is aimed further out than where there is paper for certain. The red ones go through it, or meet it elsewhere. */
const pierce = (shapes: string): string => /* glsl */ `${HEAD}
${shapes}
out vec4 color;
void main() {
  vec2 r=fract(sin(vec2(dot(gl_FragCoord.xy,vec2(12.98,78.23)),dot(gl_FragCoord.yx,vec2(39.34,11.13))))*vec2(43758.54,24634.63));
  float y0, size, y=r.y*(tapeEnd-4.); int i=pieceAt(BODY.y+y); vec3 q=pieceOf(i,y0,size); if (gl_FragCoord.x<${f(SIDE / 2)}) y=y0-BODY.y;
  float x=(r.x*2.-1.)*(PAPER-TRIM);
  if (gl_FragCoord.y<${f(SIDE / 4)}) { x=PAPER-TRIM-5.*r.x; y=tapeEnd-1.3-3.5*r.y; q=pieceOf(pieceAt(BODY.y+y),y0,size); }
  float u=(BODY.y+y-y0)/size;
  vec3 eye=vec3(0,-96,450), p=vec3(x,BODY.y+y,(q.x*u+q.y)*u+q.z+(CUP*x+TWIST*y)*x+bentUp(cornerAt(vec2(x,BODY.y+y))).x), d=normalize(p-eye); Hit h=Hit(FAR,NOTHING,-1);
  meetPaper(eye,d,1./d,h);
  color=vec4(h.what==ON_PAPER&&abs(h.t-length(p-eye))<.02?0.:1.,1,0,1);
}`;

/** Marks on the paper along its two sides, as far from its beginning however far it has run: which of them are still paper, and which already air. */
const sides = (shapes: string): string => /* glsl */ `${HEAD}
${shapes}
out vec4 color;
void main() {
  vec2 r=fract(sin(vec2(dot(gl_FragCoord.xy,vec2(12.98,78.23)),dot(gl_FragCoord.yx,vec2(39.34,11.13))))*vec2(43758.54,24634.63));
  float x=(r.x<.5?-1.:1.)*(PAPER-TRIM*fract(r.x*2.)), y=feed.z-130.-40.*r.y, y0, size; vec3 q=pieceOf(pieceAt(BODY.y+y),y0,size); float u=(BODY.y+y-y0)/size;
  vec3 eye=vec3(0,-96,450), p=vec3(x,BODY.y+y,(q.x*u+q.y)*u+q.z+(CUP*x+TWIST*y)*x), d=normalize(p-eye); Hit h=Hit(FAR,NOTHING,-1);
  meetPaper(eye,d,1./d,h);
  color=vec4(h.what==ON_PAPER&&abs(h.t-length(p-eye))<.02?1.:0.,0,0,1);
}`;

/** Surfaces that look straight at the eye, and a light behind it: every answer has to be a number. */
const straight = (rays: string): string => /* glsl */ `${rays}
out vec4 color;
void main() {
  vec2 r=fract(sin(vec2(dot(gl_FragCoord.xy,vec2(12.98,78.23)),dot(gl_FragCoord.yx,vec2(39.34,11.13))))*vec2(43758.54,24634.63))-.5;
  vec3 back=normalize(vec3(r,1)), n=normalize(back*1.7); back-=vec3(1e-6,1.3e-6,0);
  uvec3 v=floatBitsToUint(answers(Surface(n,n,vec3(.5),vec3(0),.6,.04),back,back,.01));
  color=vec4(any(equal(v&0x7f800000u,uvec3(0x7f800000u)))?1.:0.,0,0,1);
}`;

/** Glass that mirrors what lies along the horizon, from everywhere: that has to be a number too. */
const level = (rays: string): string => /* glsl */ `${rays}
out vec4 color;
void main() {
  vec4 r=fract(sin(vec4(dot(gl_FragCoord.xy,vec2(12.98,78.23)),dot(gl_FragCoord.yx,vec2(39.34,11.13)),dot(gl_FragCoord.xy,vec2(73.15,52.23)),dot(gl_FragCoord.yx,vec2(9.15,83.15))))*vec4(43758.54,24634.63,56445.23,13758.77));
  vec3 d=normalize(vec3(r.xy-.5,-1)), n=normalize(vec3(cos(6.2832*r.z),sin(6.2832*r.z),0)-d);
  uvec4 v=floatBitsToUint(mirrored(vec3(r.wx*20.,9),d,n,true,vec3(-300,900,400),vec3(1,0,0),vec2(100),vec3(1),vec3(.3),vec3(.2),1.));
  color=vec4(any(equal(v&0x7f800000u,uvec4(0x7f800000u)))?1.:0.,0,0,1);
}`;

/** How far the colour of the desk that all light in the room comes from is from the middle of its picture: in parts of that. */
async function aside(): Promise<number> {
  const surfaces = await fetchSurfaces("surfaces/"), desk = surfaces[0]!, canvas = new OffscreenCanvas(desk.width, desk.height), pen = canvas.getContext("2d")!, sum = [0, 0, 0];
  pen.drawImage(desk, 0, 0);
  const { data } = pen.getImageData(0, 0, desk.width, desk.height), light = Array.from({ length: 256 }, (_, v) => v < 11 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4);
  for (let i = 0; i < data.length; i += 4) for (const c of [0, 1, 2]) sum[c]! += light[data[i + c]!]!;
  return Math.max(...sum.map((v, c) => Math.abs(v / (data.length / 4) / DESK[c]! - 1)));
}

type Place = { x: number; y: number; w: number; h: number };
/** How much of the sun the tree leaves to a place of this height at its darkest spot, from sunrise to sunset, in still air and in moving air. */
function leftOn(gl: WebGL2RenderingContext, { x, y, w, h }: Place, height: number): number {
  const tree = SHADE.replace(/panes\(.*?2\.2\)\*/, "");
  if (tree === SHADE) throw new Error("the bars of the window are not where this check looks for them");
  let least = 255;
  for (let hour = 6.5; hour < 19.6; hour += 0.5) for (const wind of [0, 1.6, 4]) {
    const l = light(hour), along = (DEPTH.top - height) / l.lamp[2]!;
    const view = [x + l.lamp[0]! * along, y + l.lamp[1]! * along, 1 / SHADE_ROOM];
    const out = run(gl, tree, { view, size: [2 * w, 2 * h], lamp: l.lamp, wall: l.window, sill: [...l.sill], halfWindow: l.half, lampSize: [1, 0.0126], through: [1], wind: [wind, wind * 2, wind * 3] });
    for (let i = 0; i < out.length; i += 4) least = Math.min(least, out[i]!);
  }
  return least / 255;
}

async function shaders(): Promise<string> {
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = SIDE;
  const gl = canvas.getContext("webgl2", { antialias: false })!;
  gl.bindVertexArray(gl.createVertexArray());
  // The search for a key against trying every key, for a quarter of a million rays; then with a grid that is a third of a cell off.
  const right = run(gl, keys("")), hits = ones(right, 1), wrong = ones(right, 0), off = ones(run(gl, keys("+.33")), 0), early = ones(run(gl, keys("", "meetPatiently")), 0);
  const near = apart(run(gl, curve(TONE))), far = apart(run(gl, curve(TONE.replace(".15*", ".25*"))));
  const at = solid(DISPLAY), clear = leftOn(gl, at, DEPTH.top), shaded = leftOn(gl, { ...at, x: -80 }, DEPTH.top);
  const long = solid({ x: TAPE.x, y: -400, width: TAPE.width, height: 400 }), tape = leftOn(gl, long, 0);
  const pad = solid({ x: GRID.x, y: GRID.y, width: 4 * GRID.stepX + GRID.width, height: 3 * GRID.stepY + GRID.height }), keyed = leftOn(gl, pad, DEPTH.top + DEPTH.key);
  const finger = mistaken(gl, "along"), astray = mistaken(gl, "laid");
  // The tape in one piece for the eye: a pixel whose ray slips between two parabolas shows what lies under the paper, and in every picture anew.
  const sheet = { tapeEnd: [120], tapeTop: [40] }, holes = ones(run(gl, pierce(SHAPES), sheet), 0), gaps = ones(run(gl, pierce(SHAPES.replace("OVER=.0003", "OVER=0.")), sheet), 0);
  // What is uneven about its sides goes along with the paper, also when it is so long that its cut is no longer worked out.
  const strays = (shapes: string): number => {
    const [first, ...later] = [[188, 188], [215, 189], [240, 189]].map(([ran, end]) => run(gl, sides(shapes), { feed: [0, 0, ran!], tapeEnd: [end!], tapeTop: [60] }));
    return Math.max(...later.map((l) => l.reduce((n, v, i) => n + (v === first![i] ? 0 : 1), 0)));
  };
  const paper = ones(run(gl, sides(SHAPES), { feed: [0, 0, 215], tapeEnd: [189], tapeTop: [60] }), 0), stray = strays(SHAPES), stuck = strays(SHAPES.replaceAll("v-feed.z", "v-tapeEnd"));
  const lost = ones(run(gl, straight(RAYS)), 0), power = RAYS.replace("return y*y*x;", "return pow(x,5.);").replace("x=clamp(1.-x,0.,1.);", "x=1.-x;"), without = ones(run(gl, straight(power)), 0);
  const mirrors = ones(run(gl, level(RAYS)), 0), sharp = RAYS.replace("max(m.z,.1)", "m.z").replace("smoothstep(.1,.4,m.z)*", ""), dazed = ones(run(gl, level(sharp)), 0);
  const off_ = await aside();
  const good = mirrors === 0 && dazed > 1000 && off_ < 0.03 && lost === 0 && without > 1000 && holes === 0 && gaps > 5000 && stray < 50 && stuck > 5000 && paper > 50000 && paper < 220000 && finger.wrong === 0 && early < 40 && finger.seen > 50000 && astray.wrong > 100 && keyed > 0.5 && clear > 0.9 && tape > 0.9 && shaded < 0.6 && wrong === 0 && early < 40 && hits > 50000 && off > 1000 && near < 0.6 && far > 3;
  return `${good ? "ok" : "FAILED"}: ${SIDE * SIDE} rays, ${hits} meet a key, ${wrong} differ from trying every key; with a shifted grid ${off} differ; ${early} end too early\n` +
    `    tone curve at most ${near.toFixed(2)} of a step from the tested one; with another curve ${far.toFixed(1)}\n` +
    `    the tree leaves the display ${(clear * 100).toFixed(0)} % of the sun at least, the tape ${(tape * 100).toFixed(0)} % and the keys ${(keyed * 100).toFixed(0)} %; a place beside the calculator ${(shaded * 100).toFixed(0)} %\n` +
    `    of ${finger.seen} pixels that show a key a finger finds another one under ${finger.wrong}; turned the other way ${astray.wrong}\n` +
    `    of ${SIDE * SIDE} rays to the tape ${holes} go through it; where its pieces only just meet ${gaps}\n` +
    `    of ${SIDE * SIDE} marks along the sides of the tape ${paper} are paper, and ${stray} are something else when it has run further; with its sides tied to its length ${stuck}\n` +
    `    of as many looks straight at a surface ${lost} give no number; with a bare power ${without}\n` +
    `    of as many looks along the horizon by way of the glass ${mirrors} give no number; with a bare division ${dazed}\n` +
    `    the light of the room comes from a desk ${(off_ * 100).toFixed(1)} % beside the middle of its picture`;
}

const pause = (ms: number): Promise<void> => new Promise((r) => { setTimeout(r, ms); });
const W = 480, H = 270;

/** What the browser is asked to do while something runs. */
async function calls(ms: number): Promise<number> {
  const { requestAnimationFrame: frame, setInterval: every } = window, later = window.setTimeout, draws = WebGL2RenderingContext.prototype.drawArrays;
  let count = 0;
  const counted = <F extends (...a: never[]) => unknown>(f: F): F => function (this: unknown, ...a: never[]) { count++; return f.apply(this, a); } as F;
  const wait = new Promise((r) => { later(r, ms); });
  window.requestAnimationFrame = counted(frame); window.setTimeout = counted(later as never) as never; window.setInterval = counted(every as never) as never;
  WebGL2RenderingContext.prototype.drawArrays = counted(draws);
  await wait;
  window.requestAnimationFrame = frame; window.setTimeout = later; window.setInterval = every; WebGL2RenderingContext.prototype.drawArrays = draws;
  return count;
}
/** At rest, and nothing is prepared any more. */
const finished = async (p: Picture): Promise<void> => { for (let i = 0; i < 500; i++) { if (p.stats().still && p.stats().leaves) return; await pause(50); } throw new Error("the picture did not finish in 25 s"); };
/** The mean difference of two pictures in steps of a screen. */
const far = (a: Uint8Array, b: Uint8Array): number => a.reduce((n, v, i) => n + Math.abs(v - b[i]!), 0) / a.length;

/** How the picture behaves: it rests, it comes back when the card was taken away, and a new size starts from what is there. */
async function manners(): Promise<string> {
  const canvas = document.getElementById("c") as HTMLCanvasElement, picture = await open(canvas, { folder: "surfaces/", enough: 256 });
  if (!picture) return "FAILED: no graphics card";
  // The canvas is only there to be read in the frame that drew it, so each frame is copied at its end.
  const gl = canvas.getContext("webgl2")!, frame = window.requestAnimationFrame.bind(window);
  let last = new Uint8Array(4), wide = 1;
  window.requestAnimationFrame = (f) => frame((now) => {
    f(now);
    const { width, height } = canvas;
    if (last.length !== width * height * 4) last = new Uint8Array(width * height * 4);
    wide = width;
    gl.readPixels(0, 0, width, height, gl.RGBA, gl.UNSIGNED_BYTE, last);
  });
  /** The last frame, brought down to the first size. */
  const look = (): Uint8Array => {
    const out = new Uint8Array(W * H * 4), k = wide / W;
    for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) for (let c = 0; c < 4; c++) {
      let sum = 0;
      for (let j = 0; j < k; j++) for (let i = 0; i < k; i++) sum += last[((y * k + j) * wide + x * k + i) * 4 + c]!;
      out[(y * W + x) * 4 + c] = sum / k / k;
    }
    return out;
  };
  const show = (changes: Partial<Scene> = {}): void => picture.show(scene("product", 0, changes));
  picture.resize(W, H, 1); show();
  // Its programs and the pictures of its surfaces come first.
  for (let i = 0; i < 400 && !picture.stats().samples; i++) await pause(5);
  const working = await calls(100);
  await finished(picture);
  await pause(100);
  const atRest = await calls(700), before = look();
  show({ down: new Map([["7", [0, 0]]]) });
  const pressed = await calls(100);
  show();
  await finished(picture);
  await pause(100);
  const again = await calls(700), same = far(before, look());

  const lose = gl.getExtension("WEBGL_lose_context")!;
  lose.loseContext();
  await pause(100);
  lose.restoreContext();
  for (let i = 0; i < 200 && gl.isContextLost(); i++) await pause(50);
  for (let i = 0; i < 100 && !picture.stats().samples; i++) await pause(50);
  await finished(picture);
  await pause(100);
  const back = far(before, look());

  picture.resize(W, H, 2);
  const kept = canvas.width === W;
  await new Promise((r) => { requestAnimationFrame(() => { requestAnimationFrame(r); }); });
  const early = far(before, look()), few = picture.stats().samples;
  await finished(picture);
  const good = before.some((v) => v > 60 && v < 250) && working > 3 && atRest === 0 && pressed > 3 && again === 0 && same < 1 && back < 1 && kept && early < 4 && few < 256;
  picture.stop();
  window.requestAnimationFrame = frame;
  return `${good ? "ok" : "FAILED"}: asked for ${working} things while it worked, ${atRest} at rest, ${pressed} during a press, ${again} after it (${same.toFixed(2)} from before)\n` +
    `    after the card was taken away ${back.toFixed(2)} from before; a new size after ${few} samples ${early.toFixed(2)} from the old one${kept ? "" : ", but the old one was wiped"}`;
}

/** A long key that is held at one end leans, and its shine shows it: from this height it wanders over the whole key at once. */
async function leans(): Promise<string> {
  // This one keeps what it has drawn, to be read at any time.
  const canvas = document.createElement("canvas"), gl = canvas.getContext("webgl2", { alpha: false, preserveDrawingBuffer: true })!, picture = await open(canvas, { folder: "surfaces/", enough: 128 }), said: string[] = [];
  if (!picture) return "FAILED: no graphics card";
  let good = true;
  picture.resize(W * 2, H * 2, 1);
  for (const hour of [10, 23]) {
    const bright = async (on: number): Promise<number> => {
      const { x, y, width, height } = picture.places().keys["0"];
      picture.show(scene("product", 0, { hour })); picture.show(scene("product", 0, { hour, down: new Map([["0", [on, 0]]] as const) }));
      await pause(300);
      await finished(picture);
      let sum = 0;
      const w = Math.floor(width * 0.7), h = Math.floor(height * 0.16), out = new Uint8Array(w * h * 4);
      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      gl.readPixels(Math.round(x + width * 0.15), H * 2 - Math.round(y + height * 0.84), w, h, gl.RGBA, gl.UNSIGNED_BYTE, out);
      for (let i = 0; i < out.length; i += 4) sum += out[i]! + out[i + 1]! + out[i + 2]!;
      return sum / w / h / 3;
    };
    const left = await bright(-0.8), right = await bright(0.8), middle = await bright(0), again = await bright(0);
    good &&= Math.abs(left - right) > 2.5 && Math.abs(middle - again) < 1 && middle > 10;
    said.push(`${left.toFixed(1)} and ${right.toFixed(1)} (in the middle ${middle.toFixed(2)}, again ${again.toFixed(2)}) at ${hour} h`);
  }
  picture.stop();
  return `${good ? "ok" : "FAILED"}: a long key held at its left and at its right end is as bright as ${said.join(", ")}`;
}

/** The first picture is told in a shorter way, with colours of its own: it has to stay close to the whole one, or the change is seen as a jump. */
async function firsts(): Promise<string> {
  const w = 1280, h = 720, side = 40, said: string[] = [];
  let good = true;
  for (const hour of [10.2, 18.6, 22]) {
    const shots: Uint8Array[] = [];
    for (const first of ["only", false] as const) {
      const canvas = document.createElement("canvas"), gl = canvas.getContext("webgl2", { alpha: false, preserveDrawingBuffer: true })!, picture = await open(canvas, { folder: "surfaces/", enough: 256, first });
      if (!picture) return "FAILED: no graphics card";
      picture.resize(w, h, 1); picture.show(scene("product", 0, { hour }));
      if (first) { for (let before = -1; !picture.stats().frames || before !== picture.stats().frames;) { before = picture.stats().frames; await pause(1200); } }
      else await finished(picture);
      const out = new Uint8Array(w * h * 4);
      gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.readPixels(0, 0, w, h, gl.RGBA, gl.UNSIGNED_BYTE, out);
      shots.push(out);
      picture.stop();
    }
    const [a, b] = shots as [Uint8Array, Uint8Array], most = worst(a, b, w, h, side), mean = far(a, b);
    if (most.block > 40 || mean > 6) { if (good) show(a, b, w, h); good = false; }
    said.push(`${mean.toFixed(1)} steps on the whole and ${most.block.toFixed(1)} in a square of ${side} × ${side} (${most.square}) at ${hour} h`);
  }
  return `${good ? "ok" : "FAILED"}: the first picture is off the whole one by ${said.join(", ")}`;
}

/** The head is out of sight: another text under it changes nothing in the picture, wherever the eye is, however long the paper is and however it bounces. */
async function heads(): Promise<string> {
  const tool = await held({ passes: 6, enough: 6 });
  if (!tool) return "FAILED: no graphics card";
  const { picture, show: put, go, afresh, read } = tool;
  let w = 0, h = 0, looked = 0;
  /** A picture of so many milliseconds after a line was asked for. */
  const shot = (before: string[], line: string, at: number, lean: [number, number]): Uint8Array => {
    put(scene("idle", 0, { lean })); go(16, false);
    if (before.length) put(scene("idle", 0, { lean, tape: before }));
    for (let i = 0; i < 4000 && (i < 9 || !picture.stats().still); i++) go(16, false);
    put(scene("idle", 0, { lean, tape: [...before, line] }));
    for (let t = 0; t < at; t += 8) go(8, false);
    afresh(); go(0); looked++;
    return read(w, h);
  };
  const ONE = "5".repeat(TAPE.letters), OTHER = ".".repeat(TAPE.letters), lines = (n: number): string[] => Array.from({ length: n }, (_, i) => `${i}+${i}`), wrong: string[] = [];
  const other = (before: string[], at: number, lean: [number, number], to = OTHER, from = ONE): number => { const a = shot(before, from, at, lean), b = shot(before, to, at, lean); return a.reduce((n, v, i) => n + (v === b[i] ? 0 : 1), 0); };
  // Once it has come out by a line its edge is in sight: that has to be noticed. And the same text twice makes the same picture.
  const out: number[] = [];
  for (const [width, height, dpr, leans] of [[390, 844, 2, [[0, 0], [1, 1], [-1, -1]]], [1280, 720, 1, [[0, 0], [-1, 1], [1, -1]]], [2560, 1440, 1, [[0, 0]]], [480, 256, 1, [[0, 0]]]] as const) {
    picture.resize(width, height, dpr); [w, h] = [width * dpr, height * dpr];
    if (other(["2"], 300, [0, 0], ONE)) wrong.push(`the same twice at ${width} × ${height}`);
    out.push(other(lines(3), 1400, [0, 0]));
    // Just begun, while the paper still bounces from the line before; and later, when it lies.
    for (const lean of leans) for (const n of [0, 1, 2, 3, 9]) for (const at of [296, 1000]) {
      const values = other(lines(n), at, [...lean]);
      if (values) wrong.push(`${values} at ${width} × ${height}, ${n} rows, ${at} ms, from ${lean}`);
    }
  }
  picture.stop();
  return `${!wrong.length && out.every((n) => n > 50) ? "ok" : "FAILED"}: another text under the head changes ${wrong.length ? wrong.join("; ") : "nothing"} in ${looked} pictures, and on its way out ${out.join(", ")} values of a pixel`;
}

/** After the light has turned the picture is the one that begins afresh at that hour: no half shadow keeps what the old light left there. */
async function turns(way: string): Promise<string> {
  const canvas = document.createElement("canvas"), gl = canvas.getContext("webgl2", { alpha: false, preserveDrawingBuffer: true })!, picture = await open(canvas, { folder: "surfaces/", enough: 512 }), w = 1280, h = 720;
  if (!picture) return "FAILED: no graphics card";
  const hours = way.split("-").map(Number), to = hours.pop()!, shot = async (hour: number): Promise<Uint8Array> => {
    picture.show(scene("product", 0, { hour }));
    await pause(100);
    await finished(picture);
    const out = new Uint8Array(w * h * 4);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.readPixels(0, 0, w, h, gl.RGBA, gl.UNSIGNED_BYTE, out);
    return out;
  };
  picture.resize(w, h, 1);
  for (const hour of hours) await shot(hour);
  const turned = await shot(to);
  picture.forget!();
  const afresh = await shot(to);
  picture.forget!();
  const other = await shot(to), noise = worst(other, afresh, w, h), most = worst(turned, afresh, w, h);
  picture.stop();
  if (most.block > 2) show(turned, afresh, w, h);
  return `${most.block <= 2 && most.block > 0 && most.pixel <= noise.pixel + 25 ? "ok" : "FAILED"}: by ${hours.join(", ")} h to ${to} h, at rest: a square of 8 × 8 is ${most.block.toFixed(2)} steps from the picture begun afresh at most, a single pixel ${most.pixel} at ${most.at}${most.where}; two begun afresh ${noise.block.toFixed(2)} and ${noise.pixel}`;
}
/** For whoever runs the check: the picture that is wrong, the one it should be, and eight times the difference. */
function show(a: Uint8Array, b: Uint8Array, w: number, h: number): void {
  const sheet = document.createElement("canvas"), all = new ImageData(w, 3 * h);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) for (let c = 0; c < 4; c++) {
    const from = ((h - 1 - y) * w + x) * 4 + c, to = (y * w + x) * 4 + c;
    all.data[to] = a[from]!; all.data[to + w * h * 4] = b[from]!; all.data[to + w * h * 8] = c === 3 ? 255 : 128 + 8 * (a[from]! - b[from]!);
  }
  sheet.width = w; sheet.height = 3 * h;
  sheet.getContext("2d")!.putImageData(all, 0, 0);
  (window as unknown as { wrong: string }).wrong = sheet.toDataURL();
}
/** On another card a ray along the horizon may give no number. Here one in a hundred does, wherever something is mirrored in glass, and one in twenty of each of the three by which what is kept is brought up to date: no pixel may keep it, neither while the eye leans nor while the light turns. */
async function numbers(): Promise<string> {
  const mirror = "vec3 m=reflect(d,n); float fr=.04+.96*glancing(-dot(d,n));", each = "mirror[i]=m.rgb*m.a;", all = "mirror[0]+mirror[1]+mirror[2]", merge = "old=vec4(0);\n  vec4 sum", sample = "return c==c?min(c,vec3(60)):vec3(0);", w = 1280, h = 720, films: Uint8Array[][] = [];
  if (!SAMPLE.includes(mirror) || ![each, all, merge].every((text) => MERGE.includes(text)) || !SAMPLE.includes(sample)) throw new Error("the glass, or what guards the picture, is not where this check looks for it");
  // What is kept is brought up to date with three of them, and any one may be no number by itself.
  const seldom = (than: number, i: string): string => `if (fract(sin(dot(gl_FragCoord.xy,vec2(12.98,78.23))+chance[0].x*91.7+${i})*43758.5)<${f(than)})`, none = "uintBitsToFloat(0x7fc00000u)";
  const odd = (text: string): string => (text.includes(merge) ? text.replace(each, `${each} ${seldom(0.05, "float(i)*7.3")} mirror[i]=vec3(${none});`) : text.replace(mirror, `${mirror} ${seldom(0.01, "0.")} fr=${none};`));
  let glass = { x: 0, y: 0, width: 0, height: 0 };
  for (const change of [(text: string) => text, odd, (text: string) => odd(text).replace(merge, ";\n  vec4 sum"), (text: string) => odd(text).replace(all, "mirror[0]"), (text: string) => odd(text).replace(sample, "return min(c,vec3(60));")]) {
    const tool = await held({ passes: 8, enough: 64, change });
    if (!tool) return "FAILED: no graphics card";
    const { picture, show: put, go, read } = tool, rest = (): void => { for (let i = 0; i < 1000 && (i < 9 || !picture.stats().still); i++) go(16); };
    picture.resize(w, h, 1); glass = picture.places().display;
    put(scene("product", 0, { hour: 10.2 })); rest();
    // While it moves, and at rest.
    const film: Uint8Array[] = [], next = (changes: Partial<Scene>): void => { put(scene("product", 0, changes)); for (let i = 0; i < 4; i++) { go(16); go(16); film.push(read(w, h)); } rest(); film.push(read(w, h)); };
    next({ hour: 10.2, lean: [1, -1] }); next({ hour: 11, lean: [1, -1] });
    films.push(film);
    picture.stop();
  }
  /** Pixels of the glass that are something else than where every look gives a number. */
  const [ok, guarded, kept, one, taken] = films.map((film) => film.reduce((n, p, k) => {
    for (let y = Math.ceil(glass.y); y < glass.y + glass.height - 1; y++) for (let x = Math.ceil(glass.x); x < glass.x + glass.width - 1; x++) { const i = ((h - 1 - y) * w + x) * 4; if (Math.abs(p[i + 1]! - films[0]![k]![i + 1]!) > 40) n++; }
    return n;
  }, 0)) as [number, number, number, number, number];
  return `${ok === 0 && guarded < 100 && kept > 1000 && one > 1000 && taken > 1000 ? "ok" : "FAILED"}: where some looks at the glass give no number ${guarded} of its pixels are wrong while the eye leans and the light turns, on ${films[0]!.length} pictures; without the guard of what is kept ${kept}, with one that asks only the first of three ${one}, without that of a sample ${taken}`;
}

/** The largest difference of a square on the whole, and of a single pixel. */
function worst(a: Uint8Array, b: Uint8Array, w: number, h: number, side = 8): { block: number; pixel: number; at: string; square: string; where: string } {
  let block = 0, pixel = 0, at = "", square = "", many = 0, x0 = w, y0 = h, x1 = 0, y1 = 0;
  for (let y = 0; y + side <= h; y += side) for (let x = 0; x + side <= w; x += side) for (let c = 0; c < 3; c++) {
    let sum = 0;
    for (let j = 0; j < side; j++) for (let i = 0; i < side; i++) {
      const k = ((y + j) * w + x + i) * 4 + c, d = a[k]! - b[k]!;
      sum += d;
      if (Math.abs(d) > pixel) { pixel = Math.abs(d); at = `${x + i}, ${h - 1 - y - j}`; }
    }
    sum = Math.abs(sum / side / side);
    if (sum > block) { block = sum; square = `${x}, ${h - y - side}`; }
    if (sum > 2) { many++; x0 = Math.min(x0, x); x1 = Math.max(x1, x + side); y0 = Math.min(y0, h - y - side); y1 = Math.max(y1, h - y); }
  }
  return { block, pixel, at, square, where: many ? `, ${many} squares are more than 2 steps off, between ${x0}, ${y0} and ${x1}, ${y1}` : "" };
}

export async function check(what: string): Promise<string> { return what === "keys" ? leans() : what === "first" ? firsts() : what === "tape" ? heads() : what === "print" ? prints() : what === "numbers" ? numbers() : /^[\d.]+(-[\d.]+)+$/.test(what) ? turns(what) : `${await shaders()}\n${await manners()}`; }
