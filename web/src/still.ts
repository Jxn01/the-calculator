// The calculator where no graphics card draws it: a photograph that the picture has taken of itself. What moves is drawn over it: keys on their way down, from a
// second photograph on which each is held; the digits, the paper and their shadows. They move as they do in the picture, and sound the same.
import { beside } from "./beside.ts";
import { type Casts, EDGE, FLOAT, casts } from "./casts.ts";
import { hourly } from "./hour.ts";
import { Crystal, Pane } from "./ink.ts";
import { type Listener, Motion } from "./picture/motion.ts";
import { KEYS, type KeyName, MM, type Rect, TAPE, cellsOf, frame } from "./picture/layout.ts";
import type { Scene } from "./picture/picture.ts";
import { above, cast, curve, grounds, lying, paper, shade } from "./roll.ts";
import { COMMA, HELD, type Name, PAD, ROLL, SHOTS, cellOf, choose, fills, named, nearest, rollOf } from "./shots.ts";

/** More than the paper is ever seen to reach beyond the photograph, in units. */
const BEYOND = 999;
/** When the window grows, a photograph that is so many times enlarged will still do. */
const ENLARGED = 1.5;
/** So many pixels to a unit are enough for a shadow. */
const SOFT = 1.5;
/** How much darker it is close to the paper, and how bright the middle of a grain is while the light is taken out of it. */
const CLOSE = 0.15, ROOM = 0.85;
/** The darkest grain of the paper, of 255. */
const GRAIN = 9;
/** At its edges the photograph goes over into the plain desk, over so much of its width. */
const FRAYS = 0.06;

type Size = [width: number, height: number, dpr: number, bottom: number, brow: number];
type Box = readonly [x: number, y: number, width: number, height: number];

/** Fetches a photograph, in the kind this browser reads. */
async function photo(name: string): Promise<HTMLImageElement> {
  const picture = document.createElement("picture"), finer = document.createElement("source"), image = new Image();
  finer.type = "image/avif";
  finer.srcset = beside(`stills/${name}.avif`);
  picture.append(finer, image);
  image.src = beside(`stills/${name}.webp`);
  await image.decode();
  return image;
}

const canvas = (): HTMLCanvasElement => document.createElement("canvas");

/** One photograph with everything that is drawn over it. */
class Plate {
  readonly layer = document.createElement("div");
  readonly name: Name;
  readonly hour: number;
  /** The colour of the desk along the upper edge. */
  brow: readonly number[];
  readonly #whole: HTMLImageElement;
  readonly #held: HTMLImageElement;
  readonly #base = canvas(); readonly #keys = canvas(); readonly #ink = canvas();
  readonly #down = canvas();
  readonly #shade: Pane; readonly #paper: Pane; readonly #crystal: Crystal;
  readonly #grain = fibres();
  /** The desk and the body as they are in the shadow of the paper, and the two shadows it throws: the light's, and the soft one close to it. */
  readonly #dusk = canvas(); readonly #thrown = canvas(); readonly #near = canvas();
  readonly #soft = [new Pane(this.#thrown), new Pane(this.#near)] as const;
  #coarse = 1;
  readonly #casts: Casts;
  /** Where on its canvas each key is, and how far it is seen to be down. */
  #boxes = new Map<number, Box>();
  readonly #seen = new Map<number, number>();
  #most = 0;
  /** The light on the paper, from the upper edge of the photograph to the back of the body. */
  readonly #light = canvas();

  constructor(name: Name, hour: number, whole: HTMLImageElement, held: HTMLImageElement) {
    [this.name, this.hour, this.#whole, this.#held] = [name, hour, whole, held];
    const under = canvas(), over = canvas(), { desk } = hourly(hour);
    this.layer.append(this.#base, this.#keys, under, over, this.#ink);
    [this.#shade, this.#paper, this.#crystal] = [new Pane(under), new Pane(over), new Crystal(this.#ink)];
    this.brow = desk;
    this.#casts = casts(hour);
    // At its very edge the light on the paper is mixed with what is beside it.
    const roll = rollOf(name), density = held.naturalWidth / HELD.width, k = density / ROLL.times, edge = 2;
    [this.#light.width, this.#light.height] = [Math.floor(roll.width * k) - 2 * edge, Math.floor(roll.height * k) - 2 * edge];
    const light = this.#light.getContext("2d")!;
    light.drawImage(held, (HELD.x - ROLL.x) * density - edge, (HELD.y - ROLL.y) * density - edge);
    // The fibres of the paper only ever take light away: so much as they take from a place on average it has more.
    light.globalCompositeOperation = "color-dodge";
    light.fillStyle = `rgb(${new Array(3).fill(Math.ceil(GRAIN / 2)).join()})`;
    light.fillRect(0, 0, this.#light.width, this.#light.height);
    this.#crystal.shadow = [...this.#casts.under(FLOAT), this.#casts.digit];
    this.#crystal.edge = this.#casts.under(EDGE);
  }

  /** Puts everything where it belongs in a window of this size. */
  fit([width, height, dpr, bottom, brow]: Size, mark: Scene["mark"]): void {
    const place = frame(width, height, bottom), k = place.unit * dpr, part = SHOTS[this.name], density = this.#held.naturalWidth / HELD.width;
    const lay = (sheet: HTMLCanvasElement, [x, y, w, h]: Box): CanvasRenderingContext2D => {
      [sheet.width, sheet.height] = [w, h];
      Object.assign(sheet.style, { left: `${x / dpr}px`, top: `${y / dpr}px`, width: `${w / dpr}px`, height: `${h / dpr}px` });
      const pen = sheet.getContext("2d")!;
      pen.imageSmoothingQuality = "high";
      pen.setTransform(k, 0, 0, k, place.left * dpr - x, place.top * dpr - y);
      return pen;
    };
    /** The pixels of the window that a part of the sheet touches. */
    const touched = ({ x, y, width: w, height: h }: Rect): Box => {
      const from = [Math.floor(place.left * dpr + x * k), Math.floor(place.top * dpr + y * k)] as const;
      return [...from, Math.ceil(place.left * dpr + (x + w) * k) - from[0], Math.ceil(place.top * dpr + (y + h) * k) - from[1]];
    };

    const base = lay(this.#base, [0, 0, Math.ceil(width * dpr), Math.ceil(height * dpr)]), point = cellOf(".");
    base.drawImage(this.#whole, part.x, part.y, part.width, part.height);
    /** Lays the key with the comma over the one with the point: where it stands on the photograph of the held keys, and where it belongs. */
    const comma = (pen: CanvasRenderingContext2D, y: number): void =>
      pen.drawImage(this.#held, (COMMA.x - HELD.x) * density, (y - HELD.y) * density, point.width * density, point.height * density, point.x, point.y, point.width, point.height);
    if (mark === ",") comma(base, COMMA.up);
    this.#fray(base, part);

    const pad = touched(PAD), down = lay(this.#down, pad);
    down.drawImage(this.#held, 0, 0, PAD.width * density, PAD.height * density, PAD.x, PAD.y, PAD.width, PAD.height);
    if (mark === ",") comma(down, COMMA.held);
    lay(this.#keys, pad).resetTransform();
    this.#seen.clear();
    this.#boxes = new Map(KEYS.map((name) => { const [x, y, w, h] = touched(cellOf(name)); return [idOf(name), [x - pad[0], y - pad[1], w, h]]; }));

    this.#crystal.fit(place, dpr);
    this.#most = place.top / place.unit;
    for (const pane of [this.#paper, this.#shade]) pane.fit(above(place), place, dpr);
    // The shadows are soft: on a fine screen they need only some of the pixels, and are drawn in a fraction of the time.
    this.#coarse = Math.max(1, Math.round(k / SOFT));
    for (const pane of this.#soft) pane.fit(above(place), place, dpr / this.#coarse);
    this.#darken(4 * k);

    // A bar of one colour above the window meets the desk in the colour the desk has there.
    this.brow = average(this.#base);
    if (!brow) return;
    const over = base.createLinearGradient(0, 0, 0, brow * dpr);
    over.addColorStop(0, `rgb(${this.brow.join()})`); over.addColorStop(1, `rgb(${this.brow.join()},0)`);
    base.resetTransform();
    base.fillStyle = over;
    base.fillRect(0, 0, this.#base.width, brow * dpr);
  }

  /** Works out how the photograph looks in the shadow of the paper. What light there is on it is taken out, over parts of this size, and only the grain stays. */
  #darken(cell: number): void {
    const pen = this.#shade.clean(), dusk = this.#dusk, [x, y] = this.#shade.at, light = canvas();
    if (!pen) return;
    const { width, height } = pen.canvas, from = [this.#base, x, y, width, height, 0, 0] as const;
    [dusk.width, dusk.height, light.width, light.height] = [width, height, Math.ceil(width / cell), Math.ceil(height / cell)];
    const over = dusk.getContext("2d")!, small = light.getContext("2d")!;
    small.imageSmoothingQuality = over.imageSmoothingQuality = "high";
    small.drawImage(...from, light.width, light.height);
    small.globalCompositeOperation = "difference";
    small.fillStyle = "#fff"; small.fillRect(0, 0, width, height);
    over.drawImage(...from, width, height);
    const by = (how: GlobalCompositeOperation, colour: readonly number[]): void => {
      over.globalCompositeOperation = how;
      over.fillStyle = `rgb(${colour.map((value) => Math.round(value))})`; over.fillRect(-9999, -9999, 19999, 19999);
    };
    // Dividing by the light cannot give more than white, so there is room left for what is brighter than its surroundings.
    by("multiply", [ROOM * 255, ROOM * 255, ROOM * 255]);
    over.globalCompositeOperation = "color-dodge";
    over.drawImage(light, 0, 0, width, height);
    const [desk, body] = grounds();
    for (const [part, colour] of [[desk, this.#casts.desk], [body, this.#casts.body]] as const) {
      over.save(); over.setTransform(pen.getTransform()); over.clip(part, "evenodd");
      by("multiply", colour.map((value) => value / ROOM));
      // Beside an edge between light and shadow the grain would seem to shine.
      by("darken", colour.map((value) => value * 1.05));
      over.restore();
    }
    // What was darker already stays so.
    over.globalCompositeOperation = "darken";
    over.drawImage(...from, width, height);
  }

  /** Where the window is larger than the photograph, its edges go over into the plain desk below. */
  #fray(pen: CanvasRenderingContext2D, { x, y, width, height }: Rect): void {
    const { a: k, e: left, f: top } = pen.getTransform(), sheet = this.#base, soft = width * FRAYS;
    pen.globalCompositeOperation = "destination-out";
    const edge = (hidden: boolean, x0: number, y0: number, x1: number, y1: number): void => {
      if (hidden) return;
      const over = pen.createLinearGradient(x0, y0, x1, y1);
      over.addColorStop(0, "#000"); over.addColorStop(1, "#0000");
      pen.fillStyle = over;
      pen.fillRect(Math.min(x0, x1), Math.min(y0, y1), x0 === x1 ? width : soft, y0 === y1 ? height : soft);
    };
    edge(left + x * k <= 0, x, y, x + soft, y);
    edge(left + (x + width) * k >= sheet.width, x + width, y, x + width - soft, y);
    edge(top + y * k <= 0, x, y, x, y + soft);
    edge(top + (y + height) * k >= sheet.height, x, y + height, x, y + height - soft);
    pen.globalCompositeOperation = "source-over";
  }

  /** Shows a key as far down as it is. */
  press(id: number, depth: number): void {
    if (depth === (this.#seen.get(id) ?? 0)) return;
    this.#seen.set(id, depth);
    const box = this.#boxes.get(id)!, pen = this.#keys.getContext("2d")!;
    pen.clearRect(...box);
    pen.globalAlpha = Math.min(1, depth);
    if (depth) pen.drawImage(this.#down, ...box, ...box);
  }

  digits({ entry, caret, answer, dim }: Scene): void {
    this.#crystal.draw({ entry, mark: caret ?? null, answer, dim });
  }

  fade(ink: number): void {
    this.#ink.style.opacity = `${ink}`;
  }

  tape({ lines, number, long, heights, feed }: Motion["paper"]): void {
    const over = this.#paper.clean(), under = this.#shade.clean(), last = heights.length - 1;
    if (!over || !under) return;
    const lies = { long: long / MM, high: (way: number) => curve((i) => heights[Math.min(i, last)]!, way), feed };
    paper(over, lines, lies, this.#most, this.#casts.falls, () => {
      const light = this.#light, { y } = SHOTS[this.name], { x, width } = TAPE;
      over.imageSmoothingQuality = "high";
      // Beyond both ends it goes on as it was.
      over.drawImage(light, 0, 0, light.width, 1, x, y - BEYOND, width, BEYOND + 1);
      over.drawImage(light, 0, light.height - 1, light.width, 1, x, -1, width, BEYOND);
      over.drawImage(light, x, y, width, -y);
      // Its fibres run along it, and go with it.
      const grain = over.createPattern(this.#grain, "repeat")!;
      grain.setTransform(new DOMMatrix([0.8, 0, 0, 2, 0, (feed - number) * TAPE.line]));
      over.fillStyle = grain;
      over.fillRect(x, -BEYOND, width, 2 * BEYOND);
    }, (way) => lying(way, BEYOND));
    const [thrown, near] = this.#soft, { falls } = this.#casts, { width: w, height: h } = under.canvas, [x, y] = this.#shade.at, k = this.#coarse;
    shade(thrown.clean()!, lies, { falls, desk: "#000", body: "#000" });
    cast(near.clean()!, lies, falls, "#000", grounds()[0], 0, 30, 0.3);
    const lay = (pane: Pane, sheet: HTMLCanvasElement): void => under.drawImage(sheet, pane.at[0] * k - x, pane.at[1] * k - y, sheet.width * k, sheet.height * k);
    under.save();
    under.resetTransform();
    lay(thrown, this.#thrown);
    under.globalCompositeOperation = "source-in";
    under.drawImage(this.#dusk, 0, 0, w, h);
    under.globalCompositeOperation = "source-over";
    under.globalAlpha = CLOSE;
    lay(near, this.#near);
    under.restore();
  }
}

/** The grain of paper, hardly to be seen: a tile on which every pixel is a little darker than white. */
function fibres(): HTMLCanvasElement {
  const tile = canvas(), many = tile.width = tile.height = 128, pen = tile.getContext("2d")!, dots = pen.createImageData(many, many);
  for (let i = 3; i < dots.data.length; i += 4) dots.data[i] = Math.random() * GRAIN;
  pen.putImageData(dots, 0, 0);
  return tile;
}

/** The place of a key among the 20 cells of the keypad. */
const idOf = (name: KeyName): number => { const { column, row } = cellsOf(name); return row * 5 + column; };

/** The colour of the upper edge. */
function average(sheet: HTMLCanvasElement): number[] {
  const line = canvas(), sum = [0, 0, 0], many = line.width = 100;
  line.height = 1;
  const pen = line.getContext("2d", { willReadFrequently: true })!;
  pen.drawImage(sheet, 0, 0, sheet.width, 1, 0, 0, many, 1);
  pen.getImageData(0, 0, many, 1).data.forEach((value, i) => { if (i % 4 < 3) sum[i % 4]! += value; });
  return sum.map((value) => Math.round(value / many));
}

export class Still {
  readonly layer = document.createElement("div");
  readonly #calm: boolean;
  readonly #changed: () => void;
  readonly #failed: () => void;
  readonly #motion: Motion;
  #plate: Plate | null = null;
  /** The hour of the photograph, and whether somebody has been away since: then the light may be another one. */
  #hour = 0; #returns = false;
  /** The photograph that is wanted, by its name. */
  #wanted = "";
  #size: Size | null = null;
  #scene: Scene | null = null;
  #drawn: Scene | null = null;
  #rolls = true;
  #frames = 0; #asked = 0;

  /** `changed` is told when the light is another; `failed` when there is no photograph to show. */
  constructor({ calm, changed, failed }: { calm: boolean; changed: () => void; failed: () => void }) {
    [this.#calm, this.#changed, this.#failed] = [calm, changed, failed];
    this.layer.className = "still";
    this.layer.setAttribute("aria-hidden", "true");
    this.#motion = new Motion({ stub: true, calm });
    // Nothing sways on a photograph.
    this.#motion.air = false;
    document.addEventListener("visibilitychange", this.#leaves);
  }

  #leaves = (): void => { if (document.hidden) this.#returns = true; };

  brow = (): readonly number[] => this.#plate?.brow ?? hourly(this.#scene?.hour ?? 12).desk;

  listen(to: Listener | null): void { this.#motion.listener = to; }

  stats(): { frames: number } { return { frames: this.#frames }; }

  stop(): void {
    cancelAnimationFrame(this.#asked);
    this.#wanted = "";
    document.removeEventListener("visibilitychange", this.#leaves);
    this.layer.remove();
  }

  resize(...size: [width: number, height: number, dpr: number, bottom?: number, brow?: number]): void {
    const [width, height, dpr, bottom = 0, brow = 0] = size;
    this.#size = [width, height, dpr, bottom, brow];
    this.#want();
    this.#fit(this.#plate);
  }

  show(scene: Scene): void {
    this.#scene = scene;
    // The light and the eye stay where they are.
    this.#motion.show({ ...scene, hour: 0, lean: STAYS }, performance.now());
    this.#want();
    this.#wake();
  }

  /** Fetches the photograph for this window and this hour. One that is there stays as long as it will do and somebody looks at it. */
  #want(): void {
    const size = this.#size, plate = this.#plate;
    if (!size || !this.#scene) return;
    if (this.#returns || !this.#hour) this.#hour = nearest(this.#scene.hour);
    this.#returns = false;
    const place = frame(size[0], size[1], size[3]), hour = this.#hour, name = plate && fills(plate.name, place, size, ENLARGED) ? plate.name : choose(place, size), file = named(name, hour, false);
    if (file === this.#wanted) return;
    this.#wanted = file;
    Promise.all([photo(file), photo(named(name, hour, true))]).then(([whole, held]) => {
      if (file === this.#wanted) this.#lay(new Plate(name, hour, whole, held));
    }, () => { if (file === this.#wanted && !this.#plate) this.#failed(); });
  }

  #lay(plate: Plate): void {
    const before = this.#plate;
    this.#plate = plate;
    this.#fit(plate);
    this.#draw(performance.now());
    this.layer.append(plate.layer);
    before?.layer.remove();
    this.#changed();
  }

  #fit(plate: Plate | null): void {
    if (!plate) return;
    plate.fit(this.#size!, this.#scene!.mark);
    this.#drawn = null;
    this.#rolls = true;
    this.#wake();
  }

  #wake(): void {
    if (!this.#asked && this.#plate) this.#asked = requestAnimationFrame((now) => this.#draw(now));
  }

  #draw(now: number): void {
    cancelAnimationFrame(this.#asked);
    this.#asked = 0;
    const motion = this.#motion, plate = this.#plate!, scene = this.#scene!, moving = motion.step(now);
    for (const name of KEYS) { const id = idOf(name), depth = motion.keys[id * 3]!; plate.press(id, this.#calm ? Math.round(depth) : depth); }
    if (scene !== this.#drawn) plate.digits(scene);
    plate.fade(motion.ink);
    // Once more after it has come to rest.
    if (this.#rolls || !motion.paper.still || scene.tape !== this.#drawn?.tape) plate.tape(motion.paper);
    this.#rolls = !motion.paper.still;
    this.#drawn = scene;
    this.#frames++;
    if (moving) this.#wake();
  }
}

/** The same one every time: what moves looks for another. */
const STAYS = [0, 0] as const;
