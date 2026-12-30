// What stands on the graphics card: the programs, the textures, and one frame of the picture from what the motion says and what was there before.
import { DEPTH, KEYS, MM, SHEET, TAPE, DISPLAY, cellsOf, keyRect, solid } from "./layout.ts";
import { ROWS } from "./letters.ts";
import { Clock } from "./clock.ts";
import { FIRST } from "./first.ts";
import { legends } from "./legends.ts";
import { SHADE, SHADE_SIDE } from "./leaves.ts";
import { brow, light, type Light } from "./light.ts";
import type { Motion } from "./motion.ts";
import { MERGE, MOVERS, SAMPLE, camera, pixelOf, type Camera } from "./history.ts";
import { COARSE, SHOW, SWAY } from "./filter.ts";
import { GRAIN, SPREAD, grain, spread } from "./noise.ts";
import { INSIDE, LEANS, SHEET_LINES, SHEET_WIDTH } from "./measures.ts";
import type { Plan, Waiting, Work } from "./pace.ts";
import { TAPE_LINES, highest } from "./paper.ts";
import { PAIRS, VERTEX } from "./shade.ts";
import { capsOf } from "./shapes.ts";
import { NAMES, type Surfaces } from "./surfaces.ts";

type Uniforms = Record<string, WebGLUniformLocation | null>;
interface Program { program: WebGLProgram; at: Uniforms }
/** The light of every pixel and the surface it belongs to, as large as the picture was then. */
interface Kept { color: WebGLTexture; surface: WebGLTexture; target: WebGLFramebuffer; width: number; height: number }
/** A part of the picture from the lower left corner to the upper right one, both from 0 to 1. */
type Box = readonly [x0: number, y0: number, x1: number, y1: number];
interface Part { box: Box; /** Samples it still needs. */ need: number; /** Whether it moves in this frame, and else how far up it the next strip begins. */ moves: boolean; reached: number }
const sizeOf = ([x0, y0, x1, y1]: Box): number => (x1 - x0) * (y1 - y0);
const ALL: Box = [0, 0, 1, 1];
/** Hours in one frame that are no jump of the light, and the samples it gets after them. */
const CREEP = 0.002, FRESH = 48;
/** The whole picture has so many samples before it shows, and then takes so many milliseconds to cover the first one. */
const CLEAN = 24, FADE = 450;
/** And in so many the shade of window and leaves comes over the first one. */
const SHADES = 200;
/** Passes of the first picture, and how many million pixels a frame of it may draw as long as nobody knows how fast the card is. */
const PASSES = 4, ROOM = 6;
type Size = { width: number; height: number; bottom: number; brow: number };
/** What the whole picture needs, and into what kinds of pictures it draws. */
const PROGRAMS = [["film", SHOW, "RGBA8"], ["sample", SAMPLE, "RGBA16F"], ["merge", MERGE, "RGBA16F", "RGBA8"]] as const;
/** After a first dot that took so many milliseconds the driver was silent, and the next one waits. */
const SILENT = 100;
/** Whether nothing moves, or somebody does not stop pressing keys and it has to be now; false when nobody wants the picture any more. */
export type Quiet = "calm" | "late" | false;

/** The numbers a run of samples adds to its offsets. Multiples of square roots of primes never line up. */
const ROOTS = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89].map(Math.sqrt);
export const chance = (sample: number): Float32Array => Float32Array.from({ length: PAIRS * 2 }, (_, i) => (0.5 + sample * ROOTS[i]!) % 1);

function build(gl: WebGL2RenderingContext, fragment: string): Program {
  const program = gl.createProgram();
  for (const [kind, text] of [[gl.VERTEX_SHADER, VERTEX], [gl.FRAGMENT_SHADER, fragment]] as const) {
    const shader = gl.createShader(kind)!;
    gl.shaderSource(shader, text);
    gl.compileShader(shader);
    gl.attachShader(program, shader);
  }
  gl.linkProgram(program);
  return { program, at: {} };
}

/** Whether the browser lets the card's compiler work aside, and how to ask it. */
const parallel = (gl: WebGL2RenderingContext): { COMPLETION_STATUS_KHR: number } | null => gl.getExtension("KHR_parallel_shader_compile") as { COMPLETION_STATUS_KHR: number } | null;

function texture(gl: WebGL2RenderingContext, filter: number, wrap: number): WebGLTexture {
  const t = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, t);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, filter);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, filter === gl.NEAREST ? gl.NEAREST : gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, wrap);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, wrap);
  return t;
}

/** Everything that was true when the last frame was drawn. */
interface Was { camera: Camera; canvas: [number, number]; /** From where the kept light is seen. */ kept: Camera["eye"]; keys: Float32Array; /** And one picture earlier. */ before: Float32Array; heights: Float32Array; run: number; long: number; ink: number; glare: number; hour: number; light: Light }

export class Stage {
  /** Samples every pixel has had since the whole picture last changed. */
  whole = 0;
  /** How far up the picture the next strip begins, from 0 to 1. */
  private reached = 0;
  private readonly gl: WebGL2RenderingContext;
  private readonly enough: number;
  /** How much of what a real camera adds is seen. */
  private readonly real: number;
  private readonly surfaces: () => Promise<Surfaces>;
  private readonly first: Program;
  /** Those that take the card's compiler long: there is a picture before they are ready. */
  private cast!: Program; private film!: Program; private sample!: Program; private merge!: Program; private breeze: Program | null = null;
  /** Whether they are. */
  grown = false;
  /** How much of the whole picture shows, from 0 to 1, and since when. */
  private fade = 0; private since = 0;
  /** How many passes the first picture gets, when the card has told how long one takes, and that time. */
  passes = 0; pass = 0;
  /** What a frame takes: of the first picture, by its passes, and of the whole one. */
  readonly trial: Clock<number>; readonly clock: Clock<Work>;
  /** How much of the shade of window and leaves is on the first picture, and since when it can be drawn. */
  private shaded = 0; private casts = 0;
  /** Whether it can show leaves that move by now. */
  airy = false;
  private readonly maps: Record<"spread" | "grain" | "legend" | "dots" | typeof NAMES[number], WebGLTexture>;
  /** What window and tree leave of the sun: now, one frame ago, and with leaves that the air has moved. */
  private readonly shades: { color: WebGLTexture; target: WebGLFramebuffer }[];
  /** How much brighter or darker the moved leaves make each place. */
  private readonly tint: { color: WebGLTexture; target: WebGLFramebuffer; width: number; height: number };
  private readonly early: { color: WebGLTexture; target: WebGLFramebuffer; width: number; height: number };
  private readonly sum: { color: WebGLTexture; target: WebGLFramebuffer; width: number; height: number };
  private from: Kept | null = null; private to: Kept | null = null;
  private readonly parts = new Map<string, Part>();
  private stale: Box[] = [];  // what the other of the two kept pictures does not know yet
  private was: Was | null = null;
  private count = 0;
  private gone = false;

  /** Whether the card can keep more light than a screen can show. */
  static fits(gl: WebGL2RenderingContext): boolean { return !!(gl.getExtension("EXT_color_buffer_float") ?? gl.getExtension("EXT_color_buffer_half_float")); }

  constructor(gl: WebGL2RenderingContext, enough: number, camera: number, surfaces: () => Promise<Surfaces>) {
    this.surfaces = surfaces; this.gl = gl; this.enough = enough; this.real = camera;
    gl.canvas.addEventListener("webglcontextlost", () => { this.gone = true; }, { once: true });
    // Nothing is asked of the card before the first program is on its way: it answers only when it has done all it was told, and works on while we do.
    this.first = build(gl, FIRST);
    gl.flush();
    gl.bindVertexArray(gl.createVertexArray());
    gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
    // Chance and grain are worked out later: the first picture has the middle of both.
    const [offsets, rough] = [texture(gl, gl.NEAREST, gl.REPEAT), texture(gl, gl.LINEAR, gl.REPEAT)].map((t) => {
      gl.bindTexture(gl.TEXTURE_2D, t); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(4).fill(128));
      return t;
    }) as [WebGLTexture, WebGLTexture];
    const legend = texture(gl, gl.LINEAR, gl.CLAMP_TO_EDGE), atlas = legends();
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.R8, atlas.width, atlas.height, 0, gl.RED, gl.UNSIGNED_BYTE, atlas.data);
    const dots = texture(gl, gl.NEAREST, gl.CLAMP_TO_EDGE);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RG8, SHEET_WIDTH, ROWS * (SHEET_LINES + TAPE_LINES));
    this.maps = { spread: offsets, grain: rough, legend, dots, ...Object.fromEntries(NAMES.map((name) => [name, texture(gl, gl.LINEAR_MIPMAP_LINEAR, gl.MIRRORED_REPEAT)])) as Record<typeof NAMES[number], WebGLTexture> };
    this.shades = [0, 1, 2].map(() => {
      const color = texture(gl, gl.LINEAR, gl.CLAMP_TO_EDGE), target = gl.createFramebuffer();
      gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA16F, SHADE_SIDE, SHADE_SIDE);
      gl.bindFramebuffer(gl.FRAMEBUFFER, target);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, color, 0);
      // Until its program is ready the sun shines everywhere.
      gl.clearBufferfv(gl.COLOR, 0, [1, 1, 1, 1]);
      return { color, target };
    });
    this.tint = { color: texture(gl, gl.LINEAR, gl.CLAMP_TO_EDGE), target: gl.createFramebuffer(), width: 0, height: 0 };
    this.early = { color: texture(gl, gl.NEAREST, gl.CLAMP_TO_EDGE), target: gl.createFramebuffer(), width: 0, height: 0 };
    this.sum = { color: texture(gl, gl.NEAREST, gl.CLAMP_TO_EDGE), target: gl.createFramebuffer(), width: 0, height: 0 };
    this.trial = new Clock(gl); this.clock = new Clock(gl);
  }

  /** Whether it can still draw. Once its card was taken away it never can again: the card may come back, but not what the stage had there. */
  get lives(): boolean { return !this.gone && !this.gl.isContextLost(); }

  /** Waits until something is so, and gives whether it came to that while the stage lives. Even the question may hold: whoever has something else to do gets to it before. */
  private async until(so: () => boolean, ms = 0): Promise<boolean> {
    do await new Promise((r) => { setTimeout(r, ms); }); while (this.lives && !so());
    return this.lives;
  }

  /** Waits for the card's compiler, and finds the numbers that the program takes. */
  private async ready({ program, at }: Program): Promise<void> {
    const { gl } = this, aside = parallel(gl);
    gl.flush();
    if (!await this.until(() => !aside || !!gl.getProgramParameter(program, aside.COMPLETION_STATUS_KHR))) return;
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
      const wrong = gl.getAttachedShaders(program)?.map((s) => gl.getShaderInfoLog(s)).join("\n");
      if (!this.lives) return;
      throw new Error(wrong || gl.getProgramInfoLog(program) || "program");
    }
    for (let i = 0, n = gl.getProgramParameter(program, gl.ACTIVE_UNIFORMS) as number; i < n; i++) {
      const name = gl.getActiveUniform(program, i)!.name.replace("[0]", "");
      at[name] = gl.getUniformLocation(program, name);
    }
  }

  /** Resolves when the first picture can be drawn. */
  async open(): Promise<void> {
    const surfaces = this.surfaces();
    surfaces.catch(() => undefined);  // it is told below, when the program is ready
    await this.ready(this.first);
    const all = await surfaces;
    if (this.lives) await this.dress(all);
  }
  /** Resolves when the shade of window and leaves can be drawn as well. */
  async dim(): Promise<void> {
    if (!this.lives) return;
    this.cast = build(this.gl, SHADE);
    await this.ready(this.cast);
    this.casts = performance.now();
  }
  /** Whether the first picture is as it stays. */
  get dimmed(): boolean { return this.shaded === 1; }

  /**
   * Makes ready what the whole picture needs. Two programs together are ready sooner, but a driver may answer nobody while it ends them, and no key moves
   * then: so never more, and one at a time for whoever is pressing keys.
   */
  async grow(quiet: () => Promise<Quiet>): Promise<void> {
    const { gl, maps } = this, left = [...PROGRAMS], asked = async (): Promise<Quiet> => { const when = await quiet(); return this.lives && when; };
    const work = async () => await asked() && [spread(), await asked() && grain()] as const;
    let both: ReturnType<typeof work> | undefined;
    while (left.length) {
      const when = await asked();
      if (!when) return;
      const turn = left.splice(0, parallel(gl) && (when === "calm" || left.length === PROGRAMS.length) ? 2 : 1);
      for (const [name, text] of turn) this[name] = build(gl, text);
      // Chance and grain are worked out while the card's compiler is at work.
      both ??= work();
      let took = 0;
      for (const [name, , ...kinds] of turn) {
        await this.ready(this[name]);
        if (took > SILENT && !await asked()) return;
        const from = performance.now();
        await this.warm(this[name], ...kinds.map((kind) => gl[kind]));
        took = performance.now() - from;
      }
    }
    const [ranks, rough] = await both || [];
    if (!ranks || !rough || !this.lives) return;
    const pairs = new Float32Array(SPREAD * SPREAD * 4);
    for (let i = 0; i < SPREAD * SPREAD; i++) for (let c = 0; c < 4; c++) pairs[i * 4 + c] = ranks[(i + c * (17 * SPREAD + 31)) % (SPREAD * SPREAD)]!;
    gl.bindTexture(gl.TEXTURE_2D, maps.spread);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, SPREAD, SPREAD, 0, gl.RGBA, gl.FLOAT, pairs);
    gl.bindTexture(gl.TEXTURE_2D, maps.grain);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, GRAIN, GRAIN, 0, gl.RGBA, gl.UNSIGNED_BYTE, rough);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.generateMipmap(gl.TEXTURE_2D);
    this.grown = true;
  }
  /** Shows the whole picture at once when it comes. */
  skip(): void { this.fade = 1; }

  /** The leaves' program comes last, when the picture has come to rest. */
  async sway(quiet: () => Promise<boolean>): Promise<void> {
    if (!await quiet() || !this.lives) return;
    this.breeze = build(this.gl, SWAY);
    await this.ready(this.breeze);
    await this.warm(this.breeze, this.gl.RGBA16F);
    this.airy = this.lives;
  }

  /**
   * Lets a program draw a single dot into pictures of these kinds. A driver may finish it only then, above all one that comes out of the browser's cache:
   * here that holds nobody up, and not all of them do it in the same frame.
   */
  private async warm({ program }: Program, ...kinds: number[]): Promise<void> {
    if (!this.lives) return;
    const { gl } = this, target = gl.createFramebuffer();
    gl.activeTexture(gl.TEXTURE0);
    gl.bindFramebuffer(gl.FRAMEBUFFER, target);
    const dots = kinds.map((kind, i) => {
      const dot = texture(gl, gl.NEAREST, gl.CLAMP_TO_EDGE);
      gl.texStorage2D(gl.TEXTURE_2D, 1, kind, 1, 1);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + i, gl.TEXTURE_2D, dot, 0);
      return dot;
    });
    gl.drawBuffers(dots.map((_, i) => gl.COLOR_ATTACHMENT0 + i));
    gl.bindTexture(gl.TEXTURE_2D, null);
    gl.viewport(0, 0, 1, 1);
    gl.useProgram(program);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.deleteFramebuffer(target); for (const dot of dots) gl.deleteTexture(dot);
    const done = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0)!;
    gl.flush();
    if (await this.until(() => gl.getSyncParameter(done, gl.SYNC_STATUS) === gl.SIGNALED, 8)) gl.deleteSync(done);
  }

  /** Whether the picture has all its samples. */
  get still(): boolean { return this.grown && this.whole >= this.enough && this.parts.size === 0 && this.fade === 1; }
  get least(): number { return Math.min(this.whole, ...[...this.parts.values()].map((p) => this.enough - p.need)); }
  /** The next picture starts from nothing. */
  forget(): void {
    this.free(this.from); this.free(this.to); this.from = this.to = null; this.was = null; this.parts.clear(); this.whole = 0;
  }

  private free(kept: Kept | null): void {
    if (!kept) return;
    this.gl.deleteTexture(kept.color); this.gl.deleteTexture(kept.surface); this.gl.deleteFramebuffer(kept.target);
  }

  private keep(width: number, height: number): Kept {
    const { gl } = this, color = texture(gl, gl.LINEAR, gl.CLAMP_TO_EDGE);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA16F, width, height);
    const surface = texture(gl, gl.NEAREST, gl.CLAMP_TO_EDGE), target = gl.createFramebuffer();
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, width, height);
    gl.bindFramebuffer(gl.FRAMEBUFFER, target);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, color, 0);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT1, gl.TEXTURE_2D, surface, 0);
    gl.drawBuffers([gl.COLOR_ATTACHMENT0, gl.COLOR_ATTACHMENT1]);
    return { color, surface, target, width, height };
  }

  /** Gives a picture another size: its light is lost. */
  private fit(p: { color: WebGLTexture; target: WebGLFramebuffer; width: number; height: number }, width: number, height: number, filter: number, kind: number = this.gl.RGBA16F): void {
    if (p.width === width && p.height === height) return;
    const { gl } = this;
    gl.deleteTexture(p.color);
    Object.assign(p, { color: texture(gl, filter, gl.CLAMP_TO_EDGE), width, height });
    gl.texStorage2D(gl.TEXTURE_2D, 1, kind, width, height);
    gl.bindFramebuffer(gl.FRAMEBUFFER, p.target);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, p.color, 0);
  }

  /** Brings the pictures of desk and case to the card, one at a time, so that a frame fits between two of them. */
  private async dress(surfaces: Surfaces): Promise<void> {
    const { gl } = this;
    for (const [i, name] of NAMES.entries()) {
      if (!this.lives) return;
      gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, this.maps[name]);
      // The card turns colours into light before it mixes them.
      gl.texImage2D(gl.TEXTURE_2D, 0, i % 2 ? gl.RGBA8 : gl.SRGB8_ALPHA8, gl.RGBA, gl.UNSIGNED_BYTE, surfaces[i]!);
      gl.generateMipmap(gl.TEXTURE_2D);
      surfaces[i]!.close();
      await this.until(() => true);
    }
  }

  private bind(program: Program, names: Record<string, WebGLTexture | null>): void {
    const { gl } = this;
    Object.entries(names).forEach(([name, t], i) => {
      gl.activeTexture(gl.TEXTURE0 + i);
      gl.bindTexture(gl.TEXTURE_2D, t);
      gl.uniform1i(program.at[name] ?? null, i);
    });
  }

  /** Tells a program about the light, or about the light as it was. */
  private shine({ at }: Program, l: Light, c: Camera, when = ""): void {
    const { gl } = this, u = (name: string): WebGLUniformLocation | null => at[name + when] ?? null, three = (name: string, v: readonly number[]): void => gl.uniform3f(u(name), v[0]!, v[1]!, v[2]!);
    const far = Math.hypot(...l.lamp), flat = far / l.lamp[2], along = 112;
    three("lamp", l.lamp); three("shine", l.shine.map((v) => v * flat));
    gl.uniform2f(u("lampSize"), l.radius, l.radius / far);
    gl.uniform1f(u("cone"), l.cone); gl.uniform1f(u("through"), l.through);
    // The window is moved a little sideways, so that its bars fall beside the calculator.
    three("wall", [l.window[0] + l.sill[0] * along, l.window[1] + l.sill[1] * along + c.view[1] * 0.8, l.window[2]]);
    three("sill", l.sill); gl.uniform2f(u("half"), ...l.half);
    three("sky", l.sky); three("room", l.room); three("desk", l.desk);
  }

  /** Tells a program where everything is. */
  private set({ at }: Program, m: Motion, c: Camera, l: Light): void {
    const { gl } = this, u = (name: string): WebGLUniformLocation | null => at[name] ?? null, three = (name: string, v: readonly number[]): void => gl.uniform3f(u(name), v[0]!, v[1]!, v[2]!);
    gl.uniform2f(u("size"), c.width, c.height);
    three("view", c.view); three("eye", c.eye); three("glare", [...c.rest, m.glare]);
    gl.uniform1f(u("lens"), 3.2 + this.real);  // so wide that the desk, nine millimetres lower than the keys, is just out of focus
    this.shine({ at } as Program, l, c);
    gl.uniform2f(u("halfWindow"), ...l.half); three("deck", l.deck);
    gl.uniform3fv(u("press"), m.keys); gl.uniform4fv(u("caps"), capsOf(m.keys)); gl.uniform1iv(u("signs"), m.signs);
    gl.uniform1f(u("wordSize"), m.wordSize); gl.uniform1f(u("inkLevel"), m.ink);
    const { paper } = m;
    gl.uniform1i(u("lines"), paper.lines.length);
    gl.uniform3f(u("feed"), paper.feed, paper.number, paper.run);
    gl.uniform1f(u("tapeEnd"), paper.long); gl.uniform1fv(u("bend"), paper.heights); gl.uniform1f(u("tapeTop"), highest(paper.heights, paper.long));
  }

  /** The part of the picture around a part of the desk, in millimetres, and its shadow when it is so high. */
  private around(c: Camera, l: Light, x0: number, y0: number, x1: number, y1: number, high: number, air: number): Box | null {
    const [lx, ly, lz] = l.lamp, mx = lx - (x0 + x1) / 2, my = ly - (y0 + y1) / 2, reach = Math.min(high / (lz - high), 34 / Math.max(1, Math.hypot(mx, my)));
    const sx = -mx * reach, sy = -my * reach;
    const xs = [Math.min(x0, x0 + sx) - air, Math.max(x1, x1 + sx) + air], ys = [Math.min(y0, y0 + sy) - air, Math.max(y1, y1 + sy) + air];
    const at = xs.flatMap((x) => ys.map((y) => pixelOf(c, [x, y, DEPTH.top], DEPTH.top))), wide = at.map((p) => p[0] / c.width), tall = at.map((p) => p[1] / c.height);
    const left = Math.max(0, Math.min(...wide)), low = Math.max(0, Math.min(...tall)), right = Math.min(1, Math.max(...wide)), up = Math.min(1, Math.max(...tall));
    return right > left && up > low ? [left, low, right, up] : null;
  }

  private changed(name: string, box: Box | null): void {
    if (box) this.parts.set(name, { box, need: this.enough, moves: true, reached: 0 });
  }

  /** What has moved since the last frame: marks the parts it touches, and gives the keys among it. */
  private compare(m: Motion, c: Camera, l: Light): { keys: number[]; came: Float32Array; blurred: Float32Array; high: number[]; at: number[]; paper: [number, number]; digits: boolean } {
    const was = this.was!, out = { keys: [] as number[], came: new Float32Array(60), blurred: new Float32Array(20), high: [] as number[], at: [] as number[], paper: [0, 0] as [number, number], digits: false };
    const top = DEPTH.top + DEPTH.key;
    for (const p of this.parts.values()) p.moves = false;
    for (const name of KEYS) {
      const { column, row } = cellsOf(name), id = row * 5 + column, k = id * 3;
      // The last picture is blurred by the way the key made while it was taken: that counts as well.
      const ways = [m.keys, was.keys, was.before].map((v) => v.subarray(k, k + 3)), span = [0, 1, 2].map((i) => ways.map((v) => v[i]!)), far = span.map((v) => Math.max(...v) - Math.min(...v));
      if (!far.some(Boolean)) continue;
      const r = solid(keyRect(name)), tip = Math.min(LEANS.side, Math.max(far[1]!, far[2]!) * Math.max(r.w, r.h));
      out.came.set([(m.keys[k]! - was.keys[k]!) * DEPTH.travel, was.keys[k + 1]! - m.keys[k + 1]!, was.keys[k + 2]! - m.keys[k + 2]!], k);
      out.blurred[id] = Math.abs(ways[1]![0]! - ways[2]![0]!) * DEPTH.travel + Math.abs(ways[1]![1]! - ways[2]![1]!) * r.w + Math.abs(ways[1]![2]! - ways[2]![2]!) * r.h;
      this.changed(name, this.around(c, l, r.x - r.w, r.y - r.h, r.x + r.w, r.y + r.h, top, 5));
      out.keys.push(id); out.at.push(r.x, r.y, r.w, r.h);
      out.high.push(top - Math.max(...span[0]!) * DEPTH.travel - tip, top - Math.min(...span[0]!) * DEPTH.travel + tip);
    }
    if (m.digits || m.ink !== was.ink || m.glare !== was.glare) {
      const r = solid(DISPLAY);
      this.changed("digits", this.around(c, l, r.x - r.w, r.y - r.h, r.x + r.w, r.y + r.h, 0, 0));
      out.digits = true;
    }
    const { paper } = m, half = TAPE.width / 2 * MM, back = SHEET.height / 2 * MM;
    const rise = Math.max(...paper.heights.map((h, i) => Math.abs(h - was.heights[i]!)));
    if (paper.run !== was.run || rise > 0) {
      this.changed("tape", this.around(c, l, -half, back - INSIDE, half, back + Math.max(paper.long, was.long) + 1, highest(paper.heights, paper.long), 6));
      out.paper = [paper.run - was.run, rise];
    }
    return out;
  }

  /** Brings the dots of display and tape to the card. */
  private write(m: Motion): void {
    const { gl } = this, [from, to] = m.dirty;
    if (to <= from) return;
    gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, this.maps.dots);
    gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, from, SHEET_WIDTH, to - from, gl.RG, gl.UNSIGNED_BYTE, m.sheet, from * SHEET_WIDTH * 2);
    m.dirty = [Infinity, 0];
  }

  /** The shade of window and tree, from the same numbers as everything else. */
  private shade(to: WebGLFramebuffer, m: Motion, c: Camera, l: Light, wind: readonly number[], share = 1): void {
    const { gl, cast } = this;
    gl.useProgram(cast.program);
    this.set(cast, m, c, l);
    gl.uniform3f(cast.at["wind"]!, wind[0]!, wind[1]!, wind[2]!);
    gl.bindFramebuffer(gl.FRAMEBUFFER, to);
    gl.viewport(0, 0, SHADE_SIDE, SHADE_SIDE);
    if (share < 1) { gl.enable(gl.BLEND); gl.blendColor(0, 0, 0, share); gl.blendFunc(gl.CONSTANT_ALPHA, gl.ONE_MINUS_CONSTANT_ALPHA); }
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.disable(gl.BLEND);
  }

  /** Tells a program about the upper edge, where the desk takes the colour of the page. */
  private edge({ at }: Program, m: Motion, size: Size, canvas: { height: number }): void {
    const [red, green, blue] = brow(m.hour);
    this.gl.uniform1f(at["camera"]!, this.real);
    this.gl.uniform4f(at["brow"]!, red / 255, green / 255, blue / 255, size.brow * canvas.height / size.height);
  }

  /** Draws the first picture, onto the screen or where the whole one can mix with it, and gives how many passes it took. */
  begin(m: Motion, size: Size, canvas: { width: number; height: number }, to: WebGLFramebuffer | null = null): number {
    const { gl, first } = this, { width, height } = canvas, c = camera(size, width, height, m.lean), l = light(m.hour), passes = Math.max(1, Math.min(PASSES, this.passes || Math.floor(ROOM * 1e6 / (width * height))));
    this.write(m);
    if (!to && this.casts) {
      // Each time so much of what is still missing that it comes evenly.
      const before = this.shaded, now = this.shaded = l.through ? Math.min(1, (performance.now() - this.casts) / SHADES) : 1;
      this.shade(this.shades[0]!.target, m, c, l, [0, 0, 0], before < 1 ? (now - before) / (1 - before) : 1);
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, to);
    gl.viewport(0, 0, width, height);
    gl.useProgram(first.program);
    this.set(first, m, c, l);
    gl.uniform3f(first.at["exposure"]!, ...l.exposure);
    this.edge(first, m, size, canvas);
    this.bind(first, { ...this.maps, shade: this.shades[0]!.color });
    // Each pass is mixed with those before it, so that all count the same.
    gl.enable(gl.BLEND); gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
    for (let i = 0; i < passes; i++) { gl.uniform2fv(first.at["chance"]!, chance(i)); gl.uniform1f(first.at["share"]!, 1 / (i + 1)); gl.drawArrays(gl.TRIANGLES, 0, 3); }
    gl.disable(gl.BLEND);
    return passes;
  }

  /** Draws a frame, as large as it may be, and gives what it was made of. */
  draw(m: Motion, size: Size, canvas: { width: number; height: number }, plan: (pixels: number, moving: number, everywhere: boolean, unfinished: boolean, sways: boolean, waiting: Waiting[]) => Plan): Work {
    const { gl, was } = this, old = this.from, full = camera(size, canvas.width, canvas.height, m.lean);
    const l = was?.hour === m.hour ? was.light : light(m.hour), fits = !!was && !!old && was.canvas[0] === canvas.width && was.canvas[1] === canvas.height && was.camera.view[0] === full.view[0] && was.camera.view[1] === full.view[1];
    if (!fits) this.parts.clear();
    const everywhere = !fits || was!.hour !== m.hour || [0, 1].some((i) => was!.kept[i] !== full.eye[i] || was!.camera.eye[i] !== full.eye[i]);
    const moves = was ? this.compare(m, full, l) : null, moving = !everywhere && !!moves && (moves.keys.length > 0 || moves.digits || moves.paper.some(Boolean));
    const relit = fits && was!.hour !== m.hour, sways = this.airy && l.through > 0 && m.wind.some(Boolean);
    const turned = was ? Math.abs(((m.hour - was.hour + 36) % 24) - 12) : 0, still = !fits || [0, 1].every((i) => was!.kept[i] === full.eye[i] && was!.camera.eye[i] === full.eye[i]);
    // The clock goes on a little at a time: that is worked out, and some samples more make up for what is not.
    if (everywhere) this.whole = fits && still && turned < CREEP ? Math.min(this.whole, Math.max(0, this.enough - FRESH)) : 0;
    const parts = [...this.parts.values()], active = parts.filter((p) => p.moves), waiting = parts.filter((p) => !p.moves).sort((p, q) => q.need - p.need);
    const samples = plan(canvas.width * canvas.height / 1e6, active.reduce((n, p) => n + sizeOf(p.box), 0), everywhere, this.whole < this.enough, sways, waiting.map((p) => ({ size: sizeOf(p.box), need: p.need })));
    const turns = active.map((p) => { const times = Math.min(samples.part, p.need); p.need -= times; return { box: p.box, times }; });
    for (const [i, p] of waiting.entries()) {
      const [times, share] = samples.later[i]!, [x0, y0, x1, y1] = p.box, from = share < 1 ? p.reached : 0, to = Math.min(1, from + share);
      if (!times) continue;
      // As with the whole picture, a pass counts when its last strip is done.
      p.reached = to > 0.999 ? 0 : to;
      if (!p.reached) p.need -= times;
      turns.push({ box: [x0, y0 + (y1 - y0) * from, x1, y0 + (y1 - y0) * to], times });
    }
    const width = Math.max(1, Math.round(canvas.width * samples.scale)), height = Math.max(1, Math.round(canvas.height * samples.scale));
    const resized = !old || old.width !== width || old.height !== height;
    if (resized) this.whole = 0;
    const c = camera(size, width, height, m.lean), seen = was?.camera;
    this.fit(this.sum, width, height, gl.NEAREST);
    if (this.to?.width !== width || this.to.height !== height) { this.free(this.to); this.to = this.keep(width, height); }

    this.write(m);
    const { shades } = this;
    if (!fits || resized || relit) { [shades[0], shades[1]] = [shades[1]!, shades[0]!]; this.shade(shades[0]!.target, m, c, l, [0, 0, 0]); }
    if (sways) this.shade(shades[2]!.target, m, c, l, m.wind);

    // New samples: some for all, and most where something moves.
    const strips = fits && !resized ? samples.strips : 1, low = strips > 1 ? this.reached : 0, high = strips > 1 ? Math.min(1, low + 1 / strips) : 1, strip: Box = [0, low, 1, high];
    const wide = everywhere || resized || samples.whole > 0 && strips === 1, drawn = wide ? [ALL] : [...turns.map((p) => p.box), ...(samples.whole ? [strip] : [])], boxes = wide ? drawn : [...drawn, ...this.stale];
    const work: Work = [0, 0, canvas.width * canvas.height / 1e6, 0, 0];
    const over = ([x0, y0, x1, y1]: Box): number => {
      const x = Math.floor(x0 * width), y = Math.floor(y0 * height), w = Math.ceil(x1 * width) - x, h = Math.ceil(y1 * height) - y;
      gl.scissor(x, y, w, h);
      return w * h / 1e6;
    };
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.sum.target);
    gl.viewport(0, 0, width, height);
    gl.enable(gl.SCISSOR_TEST);
    for (const b of boxes) { work[1] += over(b); gl.clearBufferfv(gl.COLOR, 0, [0, 0, 0, 0]); }
    gl.useProgram(this.sample.program);
    this.set(this.sample, m, c, l);
    gl.uniform3fv(this.sample.at["came"]!, moves?.came ?? new Float32Array(60));
    this.bind(this.sample, { ...this.maps, shade: shades[0]!.color, past: old?.color ?? null });
    gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE);
    const spend = (box: Box, times: number, enough: number, as: 0 | 4): void => {
      gl.uniform1f(this.sample.at["enough"]!, enough);
      work[as] += over(box) * times;
      for (let i = 0; i < times; i++) { gl.uniform2fv(this.sample.at["chance"]!, chance(this.count + i)); gl.uniform1f(this.sample.at["moment"]!, i / times); gl.drawArrays(gl.TRIANGLES, 0, 3); }
    };
    const ever = 1e9;
    if (samples.whole) {
      spend(strip, samples.whole, everywhere || resized || moving ? ever : this.enough, 0);
      this.count += samples.whole;
      // A pass counts when its last strip is done.
      this.reached = high > 0.999 ? 0 : high;
      if (!this.reached) { this.whole += samples.whole; for (const p of this.parts.values()) p.need -= samples.whole; }
    }
    for (const { box, times } of turns) spend(box, times, moving || everywhere || resized ? ever : this.enough, 4);
    this.count += Math.max(0, ...turns.map((p) => p.times));
    gl.disable(gl.BLEND);

    // Old and new light together.
    const { merge } = this, { at } = merge;
    gl.useProgram(merge.program);
    this.set(merge, m, c, l);
    this.bind(merge, { ...this.maps, shade: shades[0]!.color, shadeWas: shades[1]!.color, past: old?.color ?? null, known: old?.surface ?? null, fresh: this.sum.color });
    gl.uniform2fv(at["chance"] ?? null, chance(this.count + 1));
    gl.uniform2f(at["sizeWas"]!, old?.width ?? 0, old?.height ?? 0);
    gl.uniform3fv(at["viewWas"]!, (seen ?? c).view); gl.uniform3fv(at["eyeWas"]!, (seen ?? c).eye);
    // Moving the kept light a little every time would blur it. So it stays where it is until it is off by a fifth of a pixel, or the camera rests.
    const off = was ? Math.hypot(c.eye[0] - was.kept[0], c.eye[1] - was.kept[1]) : 0, rests = !!seen && seen.eye[0] === c.eye[0] && seen.eye[1] === c.eye[1];
    const lazy = fits && !resized && !rests && off * DEPTH.top / (c.eye[2] - DEPTH.top) < 0.2 * c.view[2];
    const kept = was?.kept ?? c.eye;
    gl.uniform3fv(at["eyeKept"]!, lazy ? c.eye : kept);
    gl.uniform3fv(at["pressWas"]!, was?.keys ?? m.keys); gl.uniform1fv(at["blurred"]!, moves?.blurred ?? new Float32Array(20));
    gl.uniform1fv(at["bendWas"]!, was?.heights ?? m.paper.heights);
    const keys = moves?.keys.slice(0, MOVERS) ?? [];
    gl.uniform1i(at["movers"]!, keys.length);
    if (keys.length) { gl.uniform1iv(at["moverKey"]!, keys); gl.uniform4fv(at["moverAt"]!, moves!.at.slice(0, keys.length * 4)); gl.uniform2fv(at["moverHigh"]!, moves!.high.slice(0, keys.length * 2)); }
    gl.uniform1i(at["fading"]!, moves?.digits ? 1 : 0);
    gl.uniform1i(at["relit"]!, relit ? 1 : 0);
    if (relit) this.shine(merge, was!.light, c, "Was");
    gl.uniform1f(at["most"]!, relit ? Math.max(1, this.enough - FRESH) : 2000);
    gl.uniform4f(at["moved"]!, Math.min(1, turned * 0.6), moves?.paper[0] ?? 0, moves?.paper[1] ?? 0, was ? Math.abs(m.ink - was.ink) : 0);
    gl.uniform1f(at["glareMoved"]!, was ? Math.abs(m.glare - was.glare) : 0);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.to.target);
    for (const box of boxes) { over(box); gl.drawArrays(gl.TRIANGLES, 0, 3); }
    gl.disable(gl.SCISSOR_TEST);
    [this.from, this.to] = [this.to, this.from];
    this.stale = drawn;
    // What has as many samples as everything around it goes on with the whole picture.
    for (const [name, p] of this.parts) if (p.need <= 0 || this.enough - p.need >= this.whole) this.parts.delete(name);
    this.was = { camera: c, canvas: [canvas.width, canvas.height], kept: lazy ? kept : c.eye, keys: m.keys.slice(), before: this.was?.keys ?? m.keys.slice(), heights: m.paper.heights.slice(), run: m.paper.run, long: m.paper.long, ink: m.ink, glare: m.glare, hour: m.hour, light: l };

    // And onto the screen.
    const { film, tint } = this;
    if (sways) {
      const p = this.breeze!, w = Math.ceil(canvas.width / COARSE), h = Math.ceil(canvas.height / COARSE);
      this.fit(tint, w, h, gl.LINEAR);
      work[3] = w * h / 1e6;
      gl.bindFramebuffer(gl.FRAMEBUFFER, tint.target);
      gl.viewport(0, 0, w, h);
      gl.useProgram(p.program);
      this.set(p, m, full, l);
      gl.uniform3fv(p.at["wind"]!, m.wind);
      this.bind(p, { ...this.maps, shade: shades[0]!.color, swayed: shades[2]!.color, past: this.from!.color });
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    }
    if (this.fade < 1) {
      this.since ||= this.whole >= Math.min(CLEAN, this.enough) ? performance.now() : 0;
      this.fade = this.since ? Math.min(1, (performance.now() - this.since) / FADE) : 0;
      const gone = this.fade === 1;
      this.fit(this.early, gone ? 1 : canvas.width, gone ? 1 : canvas.height, gl.NEAREST, gl.RGBA8);
      if (!gone) this.begin(m, size, canvas, this.early.target);
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, canvas.width, canvas.height);
    gl.useProgram(film.program);
    this.bind(film, { past: this.from!.color, known: this.from!.surface, spread: this.maps.spread, breeze: tint.color, early: this.early.color });
    gl.uniform1f(film.at["fade"]!, this.fade * this.fade * (3 - 2 * this.fade));
    gl.uniform1i(film.at["sways"]!, sways ? 1 : 0);
    gl.uniform2f(film.at["size"]!, canvas.width, canvas.height); gl.uniform2f(film.at["inner"]!, width, height);
    gl.uniform3f(film.at["exposure"]!, ...l.exposure);
    this.edge(film, m, size, canvas);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    return work;
  }
}
