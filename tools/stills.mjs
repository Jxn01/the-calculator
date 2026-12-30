// Photographs the calculator for browsers that cannot draw it: what they show in place of the picture is the picture, taken here with a graphics card.
//   node tools/stills.mjs           takes every photograph that is not there yet
//   node tools/stills.mjs next      takes one, so that somebody else can have the card in between; ends with 3 when there was none left to take
//   node tools/stills.mjs where     prints the folder that is for the picture as it is now
//   node tools/stills.mjs ready     prints the folder with the newest; fails when they are older than the picture, or when there are none
// They stay in $CALC_CACHE/stills. Needs avifenc and ImageMagick.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";
import { fileURLToPath } from "node:url";
import * as layout from "../web/src/picture/layout.ts";
import * as shots from "../web/src/shots.ts";

const { KEYS } = layout, { COMMA, HELD, HOURS, PAD, ROLL, SHOTS, cellOf, named, rollOf } = shots;
const root = fileURLToPath(new URL("..", import.meta.url)), source = join(root, "web/src"), cache = process.env.CALC_CACHE;
if (!cache) throw new Error("source tools/env.sh first");
/** No photograph may be larger, in bytes, and none needs to be better than this. */
const MOST = 400_000, FINEST = 66;
/** A tape of so many lines reaches out of every photograph. */
const LONG = 30;
/** Over so many units around a held key its photograph goes over into the one where nothing is held. */
const SOFT = 3;

/** What a folder holds: photographs that lie as the page expects them, of the picture as it was. */
const digest = (...parts) => parts.reduce((all, part) => all.update(part), createHash("sha256")).digest("hex").slice(0, 16);
const all = join(cache, "stills", digest(JSON.stringify([{ ...layout }, { ...shots }, KEYS.map(cellOf)])));
const surfaces = readdirSync(join(root, "web/surfaces")).filter((name) => name.endsWith(".avif")).sort().map((name) => join("web/surfaces", name));
const made = [...readdirSync(join(source, "picture")).sort().map((name) => join("web/src/picture", name)), ...surfaces, "tools/stills.mjs"];
const folder = join(all, digest(...made.map((name) => readFileSync(join(root, name))))), KINDS = ["avif", "webp"];
const wanted = [["large", "wide"], ["phone"], ["tall"]].flatMap(([shot, ...less]) => HOURS.map((hour) => ({ shot, less, hour })));
const without = (where) => wanted.filter(({ shot, less, hour }) => [shot, ...less].some((name) => [false, true].some((held) => KINDS.some((kind) => !existsSync(join(where, `${named(name, hour, held)}.${kind}`))))));
const missing = without(folder), takes = "node tools/stills.mjs takes them, with a graphics card";

const [wish] = process.argv.slice(2);
if (wish === "where") { console.log(folder); process.exit(); }
if (wish === "ready") {
  // Photographs of an earlier picture are better than none, as long as everything on them lies where it does now.
  const [older] = !missing.length || !existsSync(all) ? [] : readdirSync(all).map((name) => join(all, name)).filter((one) => !without(one).length).sort((a, b) => statSync(b).mtimeMs - statSync(a).mtimeMs);
  if (missing.length) console.error(older ? `the photographs are older than the picture: ${takes}` : `there are no photographs of this calculator, so a browser without a card shows the plain face: ${takes}`);
  if (!missing.length || older) console.log(older ?? folder);
  process.exit(missing.length ? 1 : 0);
}
if (!missing.length) { console.log(`all there: ${folder}`); process.exit(wish === "next" ? 3 : 0); }

const { launch, pause, serve } = await import("./chrome.mjs");
const work = mkdtempSync(join(cache, "stills-"));
process.on("exit", () => rmSync(work, { recursive: true, force: true }));

// The picture asks one function where the calculator lies in the window. Here the window is the photograph, and it is told.
cpSync(source, join(work, "src"), { recursive: true });
const places = join(work, "src/picture/layout.ts"), asks = "export function frame(", text = readFileSync(places, "utf8");
if (text.split(asks).length !== 2) throw new Error(`${places} has no longer one "${asks}"`);
writeFileSync(places, `${text.replace(asks, "function usual(")}\nexport const frame = (): Frame => (globalThis as unknown as { place: Frame }).place;\n`);
writeFileSync(join(work, "camera.ts"), `import { open } from "./src/picture/picture.ts"; Object.assign(globalThis, { openPicture: open });`);
mkdirSync(join(work, "site"));
for (const file of surfaces) cpSync(join(root, file), join(work, "site", basename(file)));
execFileSync("esbuild", ["--bundle", "--format=esm", "--target=es2022", "--log-level=warning", join(work, "camera.ts"), `--outfile=${join(work, "site/camera.js")}`]);
writeFileSync(join(work, "site/index.html"), `<!doctype html><title>.</title><link rel="icon" href="camera.css"><link rel="stylesheet" href="camera.css"><canvas></canvas><script type="module" src="camera.js"></script>`);
writeFileSync(join(work, "site/camera.css"), "html,body{margin:0;overflow:hidden}canvas{display:block}");

const address = await serve(join(work, "site")), browser = await launch({ card: true });

/** Opens the calculator on a tab of its own, seen through this part of the desk, with so many samples for each pixel. Gives a camera: told which key is held, what stands on that of the point, and how many empty lines the tape has, it takes a photograph. */
async function camera({ x, y, width, height }, density, hour, enough) {
  const size = [Math.round(width * density), Math.round(height * density)], tab = await browser.tab({ width: size[0], height: size[1] });
  await tab.open(address);
  await tab.run(`(async () => {
    globalThis.place = { unit: ${density}, left: ${-x * density}, top: ${-y * density} };
    globalThis.picture = await openPicture(document.querySelector("canvas"), { enough: ${enough}, passes: 4, stub: false, calm: true });
    if (!picture) throw new Error("there is no graphics card to take a photograph with");
    picture.resize(${size}, 1);
  })()`);
  return {
    take: async (key = "", mark = ".", lines = 0) => {
      await tab.run(`picture.show({ entry: "", answer: "", dim: false, mark: "${mark}", down: new Map(${key ? JSON.stringify([[key, [0, 0]]]) : ""}), tape: new Array(${lines}).fill(""), covered: 0, hour: ${hour}, lean: [0, 0] }); picture.forget()`);
      do await pause(100); while (!await tab.run("picture.stats().still"));
      await pause(100);
      if (tab.errors.length) throw new Error(tab.errors.join("\n"));
      return tab.photo();
    },
    close: tab.close,
  };
}

/**
 * Lays photographs of single keys into the one where none is held: each has a key, its photograph, and how far aside its place lies. And beside them the light on the tape.
 * A lens makes a photograph darker towards its corners. Here these are the corners of the keypad, but not on the photograph of the whole desk, so every place gets its light.
 */
async function together(shot, bare, held, desk) {
  const { density, x: left, y: top } = SHOTS[shot], part = rollOf(shot);
  const size = [Math.round(HELD.width * density), Math.round(HELD.height * density)], tab = await browser.tab({ width: size[0], height: size[1] });
  await tab.run(`(async () => { document.body.style.margin = 0; document.body.innerHTML = "<canvas style=display:block width=${size[0]} height=${size[1]}></canvas>";
  const pen = document.querySelector("canvas").getContext("2d"), photo = async (data) => createImageBitmap(await (await fetch("data:image/png;base64," + data)).blob());
  const whole = await photo("${desk.toString("base64")}"), cut = ${JSON.stringify([PAD.x - left, PAD.y - top, PAD.width, PAD.height].map((v) => Math.round(v * density)))}, [, , wide, high] = cut;
  const sheetOf = (width, height) => new OffscreenCanvas(width, height).getContext("2d", { willReadFrequently: true });
  /** How much light there is in the parts of the keypad, each about so many pixels large. The part of a photograph that shows it begins at x and y. */
  const cell = ${Math.round(40 * density)}, parts = [Math.ceil(wide / cell), Math.ceil(high / cell)], light = (it, x, y) => {
    const pen = sheetOf(wide, high); pen.drawImage(it, -x, -y);
    const { data } = pen.getImageData(0, 0, wide, high), [columns, rows] = parts, sum = new Float64Array(columns * rows * 4);
    for (let i = 0; i < data.length; i++) sum[(Math.floor(Math.floor(i / 4 / wide) / high * rows) * columns + Math.floor((i >> 2) % wide / wide * columns)) * 4 + i % 4] += data[i];
    return sum;
  };
  let more;
  const even = (it) => {
    if (!more) { const here = light(it, 0, 0); more = light(whole, cut[0], cut[1]).map((value, i) => value / here[i]); }
    const pen = sheetOf(wide, high); pen.drawImage(it, 0, 0);
    const all = pen.getImageData(0, 0, wide, high), { data } = all, [columns, rows] = parts;
    for (let y = 0, i = 0; y < high; y++) {
      const v = Math.min(Math.max((y + 0.5) / high * rows - 0.5, 0), rows - 1), up = Math.min(Math.floor(v), rows - 2), down = v - up;
      for (let x = 0; x < wide; x++, i++) {
        const u = Math.min(Math.max((x + 0.5) / wide * columns - 0.5, 0), columns - 1), before = Math.min(Math.floor(u), columns - 2), after = u - before, at = (up * columns + before) * 4;
        for (let c = 0; c < 3; c++, i++) data[i] *= (more[at + c] * (1 - after) + more[at + 4 + c] * after) * (1 - down) + (more[at + columns * 4 + c] * (1 - after) + more[at + columns * 4 + 4 + c] * after) * down;
      }
    }
    pen.putImageData(all, 0, 0);
    return pen.canvas;
  };
  const bare = even(await photo("${bare.toString("base64")}"));
  pen.drawImage(bare, 0, 0);
  globalThis.lay = async (data, x0, y0, x1, y1, dx, dy) => {
    const key = even(await photo(data)), sheet = new OffscreenCanvas(key.width, key.height), soft = sheet.getContext("2d");
    soft.drawImage(key, 0, 0);
    soft.globalCompositeOperation = "destination-in";
    for (const [line, long] of [[[x0, 0, x1, 0], x1 - x0], [[0, y0, 0, y1], y1 - y0]]) {
      const edge = soft.createLinearGradient(...line), part = ${SOFT * density} / long;
      for (const [at, colour] of [[0, "#0000"], [part, "#000"], [1 - part, "#000"], [1, "#0000"]]) edge.addColorStop(at, colour);
      soft.fillStyle = edge; soft.fillRect(0, 0, key.width, key.height);
    }
    if (dx || dy) pen.drawImage(bare, x0, y0, x1 - x0, y1 - y0, x0 + dx, y0 + dy, x1 - x0, y1 - y0);
    pen.drawImage(sheet, dx, dy);
  };
  pen.imageSmoothingQuality = "high";
  pen.drawImage(whole, ${[part.x - left, part.y - top, part.width, part.height, ROLL.x - HELD.x, ROLL.y - HELD.y, part.width / ROLL.times, part.height / ROLL.times].map((v) => v * density)}); })()`);
  for (const [key, photo, aside = [0, 0]] of held) {
    const { x, y, width, height } = cellOf(key);
    await tab.run(`lay("${photo.toString("base64")}", ${[x - PAD.x, y - PAD.y, x - PAD.x + width, y - PAD.y + height, ...aside].map((v) => Math.round(v * density))})`);
  }
  const keys = await tab.photo();
  await tab.close();
  return keys;
}

/** Writes a photograph as finely as its size allows, and so many times smaller. */
function develop(photo, name, times = 1) {
  const raw = join(work, "photo.png"), said = [];
  writeFileSync(raw, photo);
  if (times !== 1) execFileSync("magick", [raw, "-filter", "Lanczos", "-resize", `${100 / times}%`, "-depth", "16", raw]);
  for (const kind of KINDS) {
    const file = join(work, `photo.${kind}`), write = (fine) => {
      if (kind === "avif") execFileSync("avifenc", ["-q", `${fine}`, "-s", "4", "-j", "6", "-d", "10", "-y", "420", raw, file], { stdio: "ignore" });
      else execFileSync("magick", [raw, "-quality", `${fine + 8}`, "-define", "webp:method=6", "-define", "webp:use-sharp-yuv=1", file]);
      return statSync(file).size < MOST;
    };
    // The finest that fits, found by halving: a finer one is always larger.
    let fine = FINEST;
    if (!write(fine)) {
      let coarse = 0;
      while (fine - coarse > 1) { const half = (fine + coarse) >> 1; if (write(half)) coarse = half; else fine = half; }
      if (!write(fine = coarse)) throw new Error(`${name}.${kind} is larger than ${MOST} bytes however coarse it is`);
    }
    said.push(`${kind} ${statSync(file).size} bytes at ${fine}`);
    renameSync(file, join(folder, `${name}.${kind}`));
  }
  console.log(`${name}: ${said.join(", ")}`);
}

mkdirSync(folder, { recursive: true });
for (const { shot, less, hour } of wish === "next" ? missing.slice(0, 1) : missing) {
  const { density, ...part } = SHOTS[shot], desk = await camera(part, density, hour, 512), whole = await desk.take(), roll = await desk.take("", ".", LONG);
  await desk.close();
  const pad = await camera(PAD, density, hour, 256), bare = await pad.take(), held = [];
  for (const key of KEYS) held.push([key, await pad.take(key)]);
  const point = cellOf("."), aside = (y) => [COMMA.x - point.x, y - point.y];
  held.push([".", await pad.take("", ","), aside(COMMA.up)], [".", await pad.take(".", ","), aside(COMMA.held)]);
  await pad.close();
  const keys = await together(shot, bare, held, roll);
  for (const name of [shot, ...less]) {
    develop(keys, named(name, hour, true), density / SHOTS[name].density);
    develop(whole, named(name, hour, false), density / SHOTS[name].density);
  }
}
await browser.close();
process.exit();
