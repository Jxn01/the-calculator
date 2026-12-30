// Photographs the built page with everything that can stand on it, and puts what belongs together on one sheet, to be looked at.
//   node tools/shots.mjs plain|still|picture [phone] [small] [wide] [large]    all four sizes when none is named; the picture needs a graphics card
// The photographs go to $CALC_CACHE/shots/LAYER, and the sheet of a layer lies beside them. HOUR=10. Needs ImageMagick.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { launch, pause, serve } from "./chrome.mjs";

const SIZES = { phone: { width: 390, height: 844, dpr: 3, touch: true }, small: { width: 1280, height: 720 }, wide: { width: 1920, height: 1022 }, large: { width: 3840, height: 2045 } };
const LAYERS = { plain: "body", still: ".over .still.seen", picture: ".over #picture.seen" };
/** What is typed, what the display then shows, and in which language. A line break is the "=" key, and "turn" a touch of the answer. */
const STATES = [
  ["nothing", "en", "", "0"], ["product", "en", "128*7", "896"], ["long", "en", "e^(π√(163))", /^2625374126/], ["huge", "en", "9^9^9", /^4\.2812/], ["none", "en", "1/0", "no."], ["none-hu", "hu", "1/0", "nem."],
  ["exact", "en", "1/(1+√(2))", "√2 − 1", "turn"], ["tape", "en", "12.5+7.25\n19.75*4\n1/3\n2^64\n√(2)\n9^9^9\n48*1.27\n", "60.96"],
];
const [layer, ...some] = process.argv.slice(2), sizes = some.length ? some : Object.keys(SIZES), hour = Number(process.env.HOUR ?? 10);
if (!LAYERS[layer] || sizes.some((size) => !SIZES[size])) throw new Error("node tools/shots.mjs plain|still|picture [phone] [small] [wide] [large]");
const folder = join(process.env.CALC_CACHE, "shots", layer), file = (size, state) => join(folder, `${size}-${state}.png`);
mkdirSync(folder, { recursive: true });

const browser = await launch({ card: layer === "picture" }), url = await serve(undefined, (name) => layer === "plain" && /still|picture/.test(name));
for (const size of sizes) {
  for (const locale of ["en", "hu"]) {
    const tab = await browser.tab({ ...SIZES[size], languages: locale === "hu" ? "hu-HU,hu" : "en-GB,en", before: `Date.prototype.getHours = () => ${Math.floor(hour)}; Date.prototype.getMinutes = () => ${Math.round(hour % 1 * 60)};` });
    const strike = (key, code) => ["keyDown", "keyUp"].map((type) => tab.send("Input.dispatchKeyEvent", { type, key, ...(code ? { windowsVirtualKeyCode: code } : {}), ...(type === "keyDown" && key.length === 1 ? { text: key } : {}) }));
    const until = async (wanted, what) => {
      for (const end = Date.now() + 30_000; Date.now() < end; await pause(40)) if (await tab.run(wanted)) return;
      throw new Error(`${layer}, ${size}, ${locale}: ${what} does not come`);
    };
    /** Two photographs that are the same show something that has come to rest. The picture goes on for a while, and only a little then. */
    const rested = async (most) => {
      let before = await tab.photo();
      for (const end = Date.now() + most; Date.now() < end;) { await pause(layer === "picture" ? 1500 : 500); const now = await tab.photo(); if (now.equals(before)) return now; before = now; }
      return before;
    };
    await tab.open(url);
    await until(`!!document.querySelector("${LAYERS[layer]}")`, "the layer");
    if (layer === "picture") await pause(6000);
    for (const [state, language, typed, shows, turn] of STATES) {
      if (language !== locale) continue;
      await Promise.all(strike("Escape", 27));
      for (const part of typed.split(/(\n)/)) {
        if (part !== "\n") { await Promise.all([...part].flatMap((key) => strike(key))); continue; }
        await pause(900);
        await Promise.all(strike("Enter", 13));
      }
      if (turn) {
        await until(`/\\d/.test(document.querySelector("#answer").textContent)`, "an answer");
        const [x, y] = await tab.run(`(() => { const { x, y, width, height } = document.querySelector("#answer").getBoundingClientRect(); return [x + width / 2, y + height / 2]; })()`);
        for (const type of ["mousePressed", "mouseReleased"]) await tab.send("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 });
        await tab.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: SIZES[size].width / 2, y: SIZES[size].height / 2 });
      }
      await until(shows instanceof RegExp ? `${shows}.test(document.querySelector("#answer").textContent)` : `document.querySelector("#answer").textContent === ${JSON.stringify(shows)}`, `${state}: ${shows}`);
      // The printer takes its time over a long tape.
      writeFileSync(file(size, state), await rested(state === "tape" ? 40_000 : 12_000));
    }
    if (tab.errors.length) console.log(`${layer}, ${size}, ${locale}:`, tab.errors);
    await tab.close();
  }
  console.log(`${layer}, ${size}: ${STATES.length} photographs`);
}
await browser.close();

// One line of the sheet for each size, all photographs in it equally tall.
const rows = Object.keys(SIZES).filter((size) => STATES.every(([state]) => existsSync(file(size, state)))), sheet = join(process.env.CALC_CACHE, "shots", `${layer}.png`);
execFileSync("magick", [...rows.flatMap((size) => ["(", ...STATES.map(([state]) => file(size, state)), "-resize", size === "phone" ? "x760" : "560x", "-bordercolor", "white", "-border", "4", "+append", ")"]), "-append", sheet]);
console.log(sheet);
process.exit();
