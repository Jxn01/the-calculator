// Photographs the picture: node web/look/shoot.mjs NAME=scene,size[,key=value…] …
// Sizes: tiny, phone, hd, wide, uhd, 4k. Further keys go to the page: hour, enough, passes, down, lean, covered, lines, bottom, brow.
// The word check instead of a picture lets the graphics card check parts of the shaders and how the picture behaves; check=keys how a held key looks; check=first that the first picture is close to the whole one; check=tape that nobody sees the head print; check=print that no sign on the tape is too faint to be read; check=numbers that what is no number does not stay in the picture; check=23-1.7 that nothing stays behind when the light turns from one hour to another.
// Before a change to the picture is handed over: for c in check check=keys check=first check=tape check=print check=numbers check=10-18.4; do node web/look/shoot.mjs $c; done, each in a run of its own, which has a minute, and check=keys and check=numbers two. They need a graphics card, so tools/gate.sh cannot.
// Prints the time one sample per pixel takes on the graphics card.
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { HOME_BAR, SIZES, shot } from "./asks.ts";

let asked;
try { asked = process.argv.slice(2).map((text) => /^check(=(keys|first|tape|print|numbers|[\d.]+(-[\d.]+)+))?$/.test(text) ? text : shot(text)); } catch (error) { console.log(`stopped: ${error.message}`); process.exit(2); }
const { allow, close, errors, open, pause, run, send, shots, watch } = await import("./browser.mjs");

for (const one of asked) {
  if (typeof one === "string") {
    await open(one);
    // The long ones draw a great many pictures, and a busy computer needs long for it.
    const seconds = /check$|keys|numbers/.test(one) ? 120 : 40;
    if (seconds > 40) allow(seconds + 20);
    let said;
    for (let i = 0; i < seconds * 10 && !said && !errors.length; i++) { await pause(100); said = await run("window.checked || window.failed"); }
    console.log(said ?? "FAILED: no answer");
    const wrong = await run("window.wrong");
    if (wrong) writeFileSync(join(shots, "wrong.png"), Buffer.from(wrong.split(",")[1], "base64"));
    if (!said?.startsWith("ok") || said.includes("FAILED")) process.exitCode = 1;
    continue;
  }
  const { name, scene, size, settings } = one, [width, height, deviceScaleFactor] = SIZES[size];
  await send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor, mobile: size === "phone" });
  await open(`scene=${scene}&bottom=${size === "phone" ? HOME_BAR : 0}&${settings}`);
  let stats, failed;
  const began = Date.now();
  for (;;) {
    await pause(100);
    watch();
    failed = await run("window.failed");
    stats = await run("window.look && window.look.stats()");
    // After the first picture alone nothing follows, and it never says that it is done.
    if (failed || stats?.still || settings.includes("first=only") && stats?.frames && Date.now() - began > 3000) break;
  }
  if (failed) { console.log(`${name}: ${failed}`); break; }
  await pause(150);
  const pace = await run("window.pace"), { data } = await send("Page.captureScreenshot", { format: "png" });
  writeFileSync(join(shots, `${name}.png`), Buffer.from(data, "base64"));
  console.log(`${name}: ${width * deviceScaleFactor} x ${height * deviceScaleFactor}, ${stats.samples} samples in ${((Date.now() - began) / 1000).toFixed(1)} s, ${(stats.ms * stats.frames / stats.samples).toFixed(2)} ms a sample by the card${pace ? `, ${pace.toFixed(2)} by the clock` : ""}`);
}
await close();
