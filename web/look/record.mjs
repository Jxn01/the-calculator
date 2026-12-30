// Plays the sequence and measures it: node web/look/record.mjs SIZE [rate=240] [passes=2] [moments=104,200] [save=NAME] [crop=x,y,width,height] [zoom=1] [frames=24,25] [enough=512] [truth=3072] [until=5400] [play=taps]
// Prints how far each moment is from a converged picture of itself, and the time on the graphics card. With save, the frames, the truth and eight times
// their difference go to the folder of photographs.
import { writeFileSync } from "node:fs";
import { join } from "node:path";

import { HOME_BAR, SIZES, known } from "./asks.ts";
import { MOMENTS, PLAYS } from "./sequence.ts";

const [size = "", ...more] = process.argv.slice(2), asked = Object.fromEntries(more.map((m) => m.split(/=(.*)/s)));
try {
  known("size", size, Object.keys(SIZES));
  for (const name of Object.keys(asked)) known("setting", name, ["rate", "passes", "moments", "save", "crop", "zoom", "frames", "enough", "truth", "until", "compare", "say", "play"]);
  for (const t of asked.moments?.split(",") ?? []) known("moment", t, MOMENTS.map(([at]) => String(at)));
  known("sequence", asked.play ?? "sums", Object.keys(PLAYS));
} catch (error) { console.log(`stopped: ${error.message}`); process.exit(2); }
process.env.PAGE = "record.ts";
const { close, errors, open, pause, run, shots, watch } = await import("./browser.mjs");
const [width, height, dpr] = SIZES[size], numbers = (name) => (asked[name] ? asked[name].split(",").map(Number) : null);
const rate = Number(asked.rate ?? 240), box = numbers("crop");
const watching = setInterval(watch, 500);
await open("");
while (!(await run("!!window.record")) && !errors.length) await pause(50);
const call = async (name, ...values) => {
  const answer = await run(`record.${name}(${values.map((v) => JSON.stringify(v)).join(",")})`);
  if (errors.length) { process.exitCode = 1; await close(); }
  return answer;
};
const moments = (await run("record.moments")).filter(([t]) => !numbers("moments") || numbers("moments").includes(t)), keep = numbers("frames") ?? [];
const opened = await call("start", { width, height, dpr, bottom: size === "phone" ? HOME_BAR : 0, passes: Number(asked.passes ?? 2), rate, enough: Number(asked.enough ?? 512), truth: Number(asked.truth ?? 3072), until: Number(asked.until ?? 0), play: asked.play ?? "sums" });

const ms = [];
for (let done = false; !done && !errors.length;) { const part = await call("play", 120, keep, false); ms.push(...part.ms); done = part.done; }
const sorted = ms.filter(Boolean).sort((a, b) => a - b), at = (p) => sorted[Math.floor((sorted.length - 1) * p)]?.toFixed(2);
const during = (from, to) => { const part = ms.slice(Math.round(from * rate / 1000), Math.round(to * rate / 1000)).filter(Boolean); return part.length ? `${(part.reduce((a, b) => a + b, 0) / part.length).toFixed(2)} (most ${Math.max(...part).toFixed(2)})` : "at rest"; };
console.log(`opened in ${opened.toFixed(0)} ms`);
console.log(`${size}, ${ms.length} frames, ${sorted.length} drawn; ms a frame: half below ${at(0.5)}, 99 % below ${at(0.99)}, most ${at(1)}`);
for (const [name, from, to] of [["typing", 100, 680], ["two lines", 680, 1200], ["rest", 1350, 1590], ["a long answer", 1600, 2800], ["C", 3100, 3400], ["camera", 3500, 5000], ["cells", 5600, 7000], ["light", 7000, 9000]]) console.log(`  ${name.padEnd(14)} ${during(from, to)}`);

const save = async (kind, frame, name) => writeFileSync(join(shots, `${asked.save}-${name}.png`), Buffer.from(await call("image", kind, frame, box, Number(asked.zoom ?? 1)), "base64"));
if (asked.save) for (const k of keep) await save("seen", k, `f${String(k).padStart(4, "0")}`);
if (asked.compare !== "no") {
  console.log("moment                          near: mean   99%  >8 %  block  worst (where)          all: mean   99%  >8 %  block");
  const means = [];
  for (const [t, what] of moments) {
    await call("converge", t, 40, !means.length);
    const { all, near } = await call("compare", t), k = await call("frameOf", t);
    means.push(near.mean);
    console.log(`${String(t).padStart(5)} ${what.padEnd(26)} ${near.mean.toFixed(2).padStart(9)} ${String(near.p99).padStart(5)} ${near.over.toFixed(2).padStart(5)} ${near.blocks.toFixed(1).padStart(6)} ${near.worst.toFixed(1).padStart(6)} (${near.at.join(",")})`.padEnd(86) + `${all.mean.toFixed(2).padStart(10)} ${String(all.p99).padStart(5)} ${all.over.toFixed(2).padStart(5)} ${all.blocks.toFixed(1).padStart(6)}`);
    if (asked.save) for (const kind of ["seen", "truth", "apart"]) await save(kind, k, `${String(t).padStart(4, "0")}-${kind}`);
    if (errors.length) break;
  }
  console.log(`cleanness near the calculator: ${(means.reduce((a, b) => a + b, 0) / means.length).toFixed(3)} steps of 255 on average over ${means.length} moments`);
}
clearInterval(watching);
await close();
