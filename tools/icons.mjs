// Makes the pictures for home screens: the plain calculator of the page, seen from above on its desk, by day.
//   node tools/icons.mjs     whenever the calculator looks different, and tools/offline.mjs tells when that is. It builds the page before and after. Needs ImageMagick.
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { hourly } from "../web/src/hour.ts";
import { SHEET, frame } from "../web/src/picture/layout.ts";

/** How wide the piece of desk around the calculator is that is photographed, in units of its sheet. */
const SIDE = 680;
/** How wide it is on the icon, and how far the calculator lies to the left of its middle and above it, because of its shadow. */
const CLOSE = { side: SIDE, left: 10, up: 8 };
/** A phone may cut any shape out of this one, and only a circle of 0.8 of its width is safe: there the calculator lies from corner to corner. */
const SAFE = { side: Math.ceil(Math.hypot(SHEET.width, SHEET.height) / 0.8) + 8, left: 0, up: 0 };
const ICONS = { "icon-180.png": [CLOSE, 180], "icon-192.png": [CLOSE, 192], "icon-512.png": [CLOSE, 512], "icon-mask.png": [SAFE, 512] };
const SHOWS = "π", HOUR = 10, WINDOW = { width: 1600, height: 1500, dpr: 2 }, root = join(import.meta.dirname, "..");
/** Where a picture for a home screen is kept in the sources. */
const place = (name) => join(root, "web/static", name);

/** Draws them all from the built page. Gives each by its name. */
async function draw(browser) {
  const { pause, serve } = await import("./chrome.mjs"), work = mkdtempSync(join(tmpdir(), "icons-")), photo = join(work, "photo.png"), made = {};
  try {
    // Without the rest of the page there is neither paper nor picture.
    const url = await serve(undefined, (name) => name === "/later.js"), { unit, left, top } = frame(WINDOW.width, WINDOW.height);
    const tab = await browser.tab({ ...WINDOW, before: `Date.prototype.getHours = () => ${HOUR}; Date.prototype.getMinutes = () => 0;` });
    await tab.open(`${url}#${encodeURIComponent(SHOWS)}`);
    for (let i = 0; !await tab.run(`document.querySelector("#answer").textContent.startsWith("3.14")`); i++) { if (i > 400) throw new Error("the calculator does not answer"); await pause(50); }
    // The small print on the body would only be a scratch on so small a picture.
    await tab.run(`{ const more = new CSSStyleSheet(); more.replaceSync(".name{display:none!important}"); document.adoptedStyleSheets = [more]; document.activeElement.blur(); }`);
    await pause(200);
    for (const [name, [{ side, left: aside, up }, size]] of Object.entries(ICONS)) {
      const x = left + (SHEET.width / 2 + aside - SIDE / 2) * unit, y = top + (SHEET.height / 2 + up - SIDE / 2) * unit, wide = Math.round(size * SIDE / side), file = join(work, name);
      writeFileSync(photo, await tab.photo({ x, y, width: SIDE * unit, height: SIDE * unit }));
      // The desk around it has one colour, and no window shows so much of it. With half as many colours the edge of the shadow is red in places.
      execFileSync("magick", [photo, "-alpha", "off", "-filter", "Lanczos", "-resize", `${wide}x${wide}!`, "-background", `rgb(${hourly(HOUR).desk.join()})`, "-gravity", "center", "-extent", `${size}x${size}`, "+dither", "-colors", "255", "-strip", "-define", "png:compression-level=9", `PNG8:${file}`]);
      made[name] = readFileSync(file);
    }
    await tab.close();
    return made;
  } finally { rmSync(work, { recursive: true, force: true }); }
}

/** Which of them show another calculator than the built page does. Another browser draws an edge a little differently, and that is no other calculator. */
export async function outdated(browser) {
  const told = [];
  for (const [name, png] of Object.entries(await draw(browser))) {
    const now = await browser.pixels(png), kept = await browser.pixels(readFileSync(place(name)));
    let other = 0;
    for (let i = 0; i < now.data.length; i += 4) if ([0, 1, 2].some((k) => Math.abs(now.data[i + k] - (kept.data[i + k] ?? 999)) > 6)) other++;
    const part = other / (now.data.length / 4);
    if (now.width !== kept.width || part > 0.004) told.push(`${name}: ${(100 * part).toFixed(1)} % of it`);
  }
  return told;
}

if (process.argv[1] === import.meta.filename) {
  if (process.argv[2] === "--draw") {
    const { launch } = await import("./chrome.mjs"), browser = await launch();
    for (const [name, png] of Object.entries(await draw(browser))) { writeFileSync(place(name), png); console.log(`${name}: ${png.length} bytes`); }
    await browser.close();
    process.exit();
  }
  execFileSync("bash", ["-c", "source tools/env.sh && tools/build.sh >/dev/null && node tools/icons.mjs --draw && tools/build.sh >/dev/null"], { cwd: root, stdio: ["ignore", "inherit", "inherit"] });
  console.log("they lie in web/static: look at them");
}
