// A browser on the real graphics card for the tools here. It takes itself away again: after a signal, after a minute unless a run is given longer, and when somebody else needs the card.
import { execFileSync, spawn } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { join } from "node:path";

const LONGEST = 60;  // of one run, in seconds
const LEAST = 300;  // of free memory on the card, in megabytes, while a picture is made
const CHROME = process.env.CHROME ?? "/opt/google/chrome/chrome";
const cache = process.env.CALC_CACHE, root = process.env.CALC_ROOT;
if (!cache || !root) throw new Error("source tools/env.sh first");
/** Where photographs go. */
export const shots = join(cache, process.env.SHOTS ?? "look-shots");
export const pause = (ms) => new Promise((r) => setTimeout(r, ms));
const alive = (pid) => { try { process.kill(pid, 0); return true; } catch (error) { return error.code === "EPERM"; } };

// A run that was killed outright could not take its profile away. Its browser is gone: it ends when the pipe to this program closes.
for (const name of readdirSync(cache)) {
  const pid = /^look-profile-(\d+)-/.exec(name)?.[1];
  if (pid && !alive(Number(pid))) rmSync(join(cache, name), { recursive: true, force: true });
}

/** How many megabytes the card has left. Only cards of NVIDIA are asked; any other counts as free. */
export const free = () => { try { return Number(execFileSync("nvidia-smi", ["--query-gpu=memory.free", "--format=csv,noheader,nounits"], { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] })); } catch { return Infinity; } };
if (free() < 900) throw new Error(`only ${free()} MB free on the graphics card`);

mkdirSync(shots, { recursive: true });
const profile = mkdtempSync(join(cache, `look-profile-${process.pid}-`)), site = join(profile, "page");
mkdirSync(site);
execFileSync("esbuild", ["--bundle", "--minify", "--format=iife", "--target=es2022", "--log-level=warning", join(root, "web/look", process.env.PAGE ?? "look.ts"), `--outfile=${join(site, "look.js")}`], { stdio: "inherit" });
cpSync(join(root, "web/sound"), join(site, "sound"), { recursive: true });
cpSync(join(root, "web/surfaces"), join(site, "surfaces"), { recursive: true });
writeFileSync(join(site, "index.html"), readFileSync(join(root, "web/look/index.html")));

// The page fetches its sounds, and a browser does that only from a server.
const KINDS = { html: "text/html", js: "text/javascript", mp3: "audio/mpeg", avif: "image/avif" }, files = new Set(readdirSync(site, { recursive: true }).map((name) => `/${name}`));
const server = createServer(({ url }, answer) => {
  const { pathname } = new URL(url, "http://page"), name = pathname === "/" ? "/index.html" : pathname, kind = KINDS[name.split(".").at(-1)];
  if (kind && files.has(name)) answer.setHeader("content-type", kind).end(readFileSync(join(site, name))); else answer.writeHead(name === "/favicon.ico" ? 204 : 404).end();
});
await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
const { port } = server.address();
server.unref();

const chrome = spawn(CHROME, ["--headless=new", "--mute-audio", "--enable-gpu", "--remote-debugging-pipe", `--user-data-dir=${profile}`, "--password-store=basic", "--disable-background-networking", "--no-first-run",
  "--hide-scrollbars", ...(process.env.CHROME_FLAGS?.split(" ") ?? []), "about:blank"], { stdio: ["ignore", "ignore", "ignore", "pipe", "pipe"], detached: true });

/** Ends the browser with all its helpers and takes its profile away, at once and without waiting for anybody. */
function clear() {
  try { process.kill(-chrome.pid, "SIGKILL"); } catch { /* already gone */ }
  for (let i = 0; i < 40; i++) {
    try { rmSync(profile, { recursive: true, force: true }); return; } catch { Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 50); }
  }
}
process.on("exit", clear);
for (const [signal, code] of [["SIGINT", 130], ["SIGTERM", 143], ["SIGHUP", 129]]) process.on(signal, () => process.exit(code));
const ends = (seconds) => setTimeout(() => { console.log(`stopped: a run may take ${seconds} s`); process.exit(1); }, seconds * 1000);
let limit = ends(LONGEST);
/** Gives this run so many seconds from now on. */
export function allow(seconds) { clearTimeout(limit); limit = ends(seconds); }

const [, , , out, into] = chrome.stdio, waiting = new Map();
export const errors = [];
let id = 0, session, rest = "";
out.on("error", () => {});
into.setEncoding("utf8").on("data", (text) => {
  const parts = (rest + text).split("\0");
  rest = parts.pop();
  for (const part of parts) {
    const m = JSON.parse(part);
    if (m.id) { waiting.get(m.id)?.(m.result ?? m.error); waiting.delete(m.id); }
    else if (m.method === "Runtime.exceptionThrown") errors.push(m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text);
    else if (m.method === "Runtime.consoleAPICalled" && ["error", "warning"].includes(m.params.type)) errors.push(m.params.args.map((a) => a.value ?? a.description).join(" "));
    else if (m.method === "Log.entryAdded" && m.params.entry.level === "error") errors.push(m.params.entry.text);
  }
});
export const send = (method, params = {}) => new Promise((r) => { waiting.set(++id, r); out.write(`${JSON.stringify({ id, method, params, sessionId: session })}\0`); });
export const run = async (expression) => {
  const { result, exceptionDetails: wrong } = await send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
  if (wrong) errors.push(wrong.exception?.description ?? wrong.text);
  return result?.value;
};

/** Opens the page afresh: another part after # alone would not load it again. */
export async function open(what) {
  await run("window.look && window.look.stop()");  // gives its memory on the card back at once
  await send("Page.navigate", { url: "about:blank" });
  await pause(300);
  await send("Page.navigate", { url: `http://127.0.0.1:${port}/#${what}` });
}

let tab;
while (!(tab = (await send("Target.getTargets")).targetInfos?.find((t) => t.type === "page"))) await pause(50);
session = (await send("Target.attachToTarget", { targetId: tab.targetId, flatten: true })).sessionId;
await send("Page.enable"); await send("Runtime.enable"); await send("Log.enable");

let least = free();
/** Gives everything back at once when somebody else needs the card. */
export function watch() {
  const now = free();
  least = Math.min(least, now);
  if (now < LEAST) { console.log(`stopped: only ${now} MB free on the graphics card`); process.exit(1); }
}

export async function close() {
  console.log(errors.length ? [...new Set(errors)].join("\n") : "no page errors", `\nleast free memory on the card: ${least} MB`);
  clearTimeout(limit);
  await Promise.race([send("Browser.close"), pause(2000)]);
  process.exit();
}
