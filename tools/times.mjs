// Measures the built page as somebody meets it: how long it takes from a key to the frame that shows its answer, and from opening the page to the first right one.
//   node tools/times.mjs [plain] [still] [picture]    all three when none is named; the picture needs a graphics card, and the still photographs in the build
// SIZE=wide|small|large|phone (wide), KEYS=1000, VISITS=20
import { launch, pause, serve } from "./chrome.mjs";

/** Always the same light, so that runs can be compared. */
const NOON = "Date.prototype.getHours = () => 12; Date.prototype.getMinutes = () => 30;";
const SIZES = { phone: { width: 390, height: 844, dpr: 3, touch: true }, small: { width: 1280, height: 720 }, wide: { width: 1920, height: 1022 }, large: { width: 3840, height: 2045 } };
const LAYERS = { plain: "body", still: ".over .still.seen", picture: ".over #picture.seen" };
const { SIZE = "wide", KEYS = "1000", VISITS = "20" } = process.env, asked = process.argv.slice(2), layers = asked.length ? asked : Object.keys(LAYERS);
if (!SIZES[SIZE] || layers.some((layer) => !LAYERS[layer])) throw new Error("there is no such layer or size");
const told = (list) => { const l = [...list].sort((a, b) => a - b), at = (part) => l[Math.ceil(l.length * part) - 1].toFixed(1); return `median ${at(0.5)} ms, 19 of 20 within ${at(0.95)} ms, worst ${l.at(-1).toFixed(1)} ms`; };

process.setMaxListeners(0);  // each browser sees to its own end, and there are many
for (const layer of layers) {
  const browser = await launch({ card: layer === "picture" }), url = await serve(undefined, (name) => layer === "plain" && /still|picture/.test(name)), tab = await browser.tab({ ...SIZES[SIZE], before: NOON });
  await tab.open(url);
  let there = false;
  for (const end = Date.now() + 30_000; !there && Date.now() < end; await pause(50)) there = await tab.run(`!!document.querySelector("${LAYERS[layer]}")`);
  if (!there) { console.log(`${layer}: does not come in this build`); await browser.close(); continue; }
  // What the page fetches later, and the programs of the whole picture, are ready by then.
  await pause(layer === "picture" ? 12_000 : 1500);

  // The answer to a number is that number, so each can be checked; when a frame is late, the next entry may have begun, and that of nothing is zero. What is posted from within a frame arrives when all of the page's own work on it is done.
  await tab.run(`{ window.took = []; window.wrong = []; window.painted = [];
    const channel = new MessageChannel(), entry = document.querySelector("#entry"), answer = document.querySelector("#answer"); let since = [];
    addEventListener("keydown", (e) => { if (/\\d/.test(e.key)) since.push(e.timeStamp); requestAnimationFrame(() => channel.port2.postMessage(0)); }, true);
    channel.port1.onmessage = () => { const now = performance.now(); for (const began of since.splice(0)) { took.push(now - began); if (answer.textContent !== (entry.value || "0")) wrong.push([entry.value, answer.textContent]); } };
    new PerformanceObserver((list) => { for (const e of list.getEntries()) if (e.name === "keydown") painted.push(e.duration); }).observe({ type: "event", durationThreshold: 16 }); }`);
  const strike = (key) => ["keyDown", "keyUp"].map((type) => tab.send("Input.dispatchKeyEvent", { type, key, ...(type === "keyDown" && key.length === 1 ? { text: key } : {}) }));
  for (let i = 0; i < Number(KEYS); i++) {
    if (i % 9 === 0) { await Promise.all(strike("Escape")); await pause(20); }
    await Promise.all(strike(String(1 + i % 9)));
    await pause(12 + Math.random() * 22);  // at any moment of a frame
  }
  await pause(500);
  const [took, wrong, painted] = await tab.run("[took, wrong, painted]");
  console.log(`${layer}, ${SIZE}: from a key to the frame with its answer, ${took.length} keys: ${told(took)}; ${wrong.length} wrong${wrong.length ? `, ${JSON.stringify(wrong)}` : ""}; until it was on the screen the longest took ${Math.max(16, ...painted)} ms by the browser's own count`);
  if (tab.errors.length) console.log(tab.errors);
  await browser.close();

  // Every visit with a browser of its own, that has never seen the page.
  const visits = [];
  for (let i = 0; i < Number(VISITS); i++) {
    const fresh = await launch({ card: layer === "picture" }), first = await fresh.tab({ ...SIZES[SIZE], before: `${NOON} { const look = () => { if (document.querySelector("#answer")?.textContent === "4") { const channel = new MessageChannel(); channel.port1.onmessage = () => { window.first = performance.now(); }; channel.port2.postMessage(0); } else requestAnimationFrame(look); }; requestAnimationFrame(look); }` });
    await first.open(`${url}#2+2`);
    let when;
    for (const end = Date.now() + 20_000; !(when = await first.run("window.first")) && Date.now() < end;) await pause(20);
    visits.push(when ?? Infinity);
    await fresh.close();
  }
  if (visits.length) console.log(`${layer}, ${SIZE}: from opening to the first right answer, ${visits.length} visits with an empty cache: ${told(visits)}`);
}
process.exit();
