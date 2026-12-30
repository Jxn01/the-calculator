// The built site on a server like the real one, and a headless Chrome to open it, for the tools here. No packages: Chrome is spoken to through a pipe.
import { execFileSync, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { extname, join, normalize } from "node:path";
import { built, name as nameAll, plain } from "./names.mjs";

const CHROME = process.env.CHROME ?? "/opt/google/chrome/chrome";
export const cache = process.env.CALC_CACHE;
if (!cache || process.env.CALC_ROOT !== join(import.meta.dirname, "..")) throw new Error("source tools/env.sh of this checkout first");
export const site = process.env.SITE ?? process.env.CALC_SITE;
/** Milliseconds that anything may take to happen. It is far more than anything needs, as other programs may have the processor, and only what fails takes that long. Now and then
 *  Chrome alone notices after half a minute that what kept the last build has nothing to do any more. */
export const WAIT = Number(process.env.WAIT ?? 120_000);
export const pause = (ms) => new Promise((done) => setTimeout(done, ms));

const KINDS = {
  ".html": "text/html; charset=utf-8", ".js": "text/javascript", ".css": "text/css", ".wasm": "application/wasm", ".svg": "image/svg+xml", ".mp3": "audio/mpeg",
  ".avif": "image/avif", ".webp": "image/webp", ".png": "image/png", ".json": "application/json",
};
/** What the page has to live with where it is served. */
const HEADERS = {
  "content-security-policy": "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; media-src 'self'; connect-src 'self'; worker-src 'self'; manifest-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'",
  "cross-origin-opener-policy": "same-origin", "cross-origin-embedder-policy": "require-corp", "x-content-type-options": "nosniff", "cache-control": "no-cache", "vary": "accept-encoding",
};

/** A file whose name says what is in it, or that lies in a folder with such a name, never changes: no browser has to ask again. Only when it is there, or a file that was missing for a moment would be missing for a year. */
const LASTING = /\.[0-9a-f]{8}\.\w+$|^\/stills\/[0-9a-f]{8}\//;

/**
 * Serves a folder on a free port, or whatever folder a function gives at that moment. `block` can keep files back: it is told of everything that is asked for, by its plain
 * name and by the one it has in this build, and gives true, or something to wait for.
 */
export async function serve(folder = site, block = () => false) {
  const server = createServer(async ({ url, headers }, answer) => {
    const name = normalize(decodeURIComponent(new URL(url, "http://page").pathname));
    if (await block(plain(name), name)) return answer.destroy();
    const file = join(typeof folder === "function" ? folder() : folder, name.endsWith("/") ? `${name}index.html` : name);
    if (!existsSync(file) || !statSync(file).isFile()) return answer.writeHead(404, HEADERS).end();
    const data = readFileSync(file), etag = `"${createHash("sha256").update(data).digest("hex").slice(0, 16)}"`, same = headers["if-none-match"] === etag;
    answer.writeHead(same ? 304 : 200, { ...HEADERS, ...(LASTING.test(name) && { "cache-control": "public, max-age=31536000, immutable" }), etag, "content-type": KINDS[extname(file)] ?? "application/octet-stream" }).end(same ? "" : data);
  });
  await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
  server.unref();
  return `http://127.0.0.1:${server.address().port}/`;
}

/** Another build: the site with something changed in it by a function that is told its folder. It goes with this program. */
export function rebuilt(change, from = site) {
  const folder = mkdtempSync(join(cache, `site-${process.pid}-`));
  process.on("exit", () => rmSync(folder, { recursive: true, force: true }));
  cpSync(from, folder, { recursive: true });
  change(folder);
  nameAll(folder);
  return folder;
}

/** Gives a build that is being changed these photographs, by their names, in the place of any that it has; or none, and then every browser without a card has the plain face. */
export function photographs(folder, shots = null) {
  rmSync(join(folder, "stills"), { recursive: true, force: true });
  if (shots) mkdirSync(join(folder, "stills"));
  for (const [name, data] of Object.entries(shots ?? {})) writeFileSync(join(folder, "stills", name), data);
  if (!shots) for (const file of readdirSync(folder)) if (plain(file) === "still.js") rmSync(join(folder, file));
  for (const name of shots ? ["later", "still"] : ["later"]) {
    const [before = `${name}.js`] = readdirSync(folder).filter((file) => plain(file) === `${name}.js`);
    execFileSync("esbuild", ["--bundle", "--minify", "--format=esm", "--target=es2022", "--log-level=warning", `--define:STILLS=${!!shots}`, join(import.meta.dirname, `../web/src/${name}.ts`), `--outfile=${join(folder, before)}`, "--allow-overwrite"]);
  }
}
export { built, plain };

const alive = (pid) => { try { process.kill(pid, 0); return true; } catch (error) { return error.code === "EPERM"; } };
// A run that was killed outright could not take its folders away. Its browser is gone: it ends when the pipe to this program closes.
for (const name of readdirSync(cache)) {
  const pid = /^(?:page-profile|site)-(\d+)-/.exec(name)?.[1];
  if (pid && !alive(Number(pid))) rmSync(join(cache, name), { recursive: true, force: true });
}

/** Starts a browser, with the graphics card or without. It ends with this program. */
export async function launch({ card = false, flags = [] } = {}) {
  const profile = mkdtempSync(join(cache, `page-profile-${process.pid}-`));
  const chrome = spawn(CHROME, [
    "--headless=new", "--mute-audio",
    // Without the second flag it remarks in the console of every page that asks for WebGL that it now draws in software.
    ...(card ? ["--enable-gpu"] : ["--disable-gpu", "--enable-unsafe-swiftshader"]),
    "--remote-debugging-pipe", `--user-data-dir=${profile}`, "--password-store=basic",
    "--disable-background-networking", "--no-first-run", "--hide-scrollbars",
    // Without these it says that nobody has a mouse. A tab with `touch` says it again.
    "--blink-settings=primaryHoverType=2,availableHoverTypes=2,primaryPointerType=4,availablePointerTypes=4", ...flags, "about:blank",
  ], { stdio: ["ignore", "ignore", "ignore", "pipe", "pipe"], detached: true });
  const clear = () => {
    try { process.kill(-chrome.pid, "SIGKILL"); } catch { /* already gone */ }
    for (let i = 0; i < 40; i++) {
      try { rmSync(profile, { recursive: true, force: true }); return; } catch { Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 50); }
    }
  };
  process.on("exit", clear);
  for (const [signal, code] of [["SIGINT", 130], ["SIGTERM", 143], ["SIGHUP", 129]]) process.on(signal, () => process.exit(code));

  const [, , , out, into] = chrome.stdio, waiting = new Map(), listeners = new Map();
  let id = 0, rest = "";
  out.on("error", () => {});
  into.setEncoding("utf8").on("data", (text) => {
    const parts = (rest + text).split("\0");
    rest = parts.pop();
    for (const part of parts) {
      const message = JSON.parse(part), asked = waiting.get(message.id);
      if (!asked) { listeners.get(message.sessionId)?.(message); continue; }
      waiting.delete(message.id);
      if (message.error) asked.fail(new Error(`${asked.method}: ${message.error.message}`)); else asked.done(message.result);
    }
  });
  const send = (method, params = {}, sessionId = undefined) => new Promise((done, fail) => {
    waiting.set(++id, { method, done, fail });
    out.write(`${JSON.stringify({ id, method, params, sessionId })}\0`);
  });

  /** A tab of its own, with a window of this size: a change outside of the window would never be drawn. In it it is always the same hour, as the page has the light of the
   *  hour and nothing that is looked at may depend on when that is. */
  async function tab({ width = 1280, height = 720, dpr = 1, touch = false, languages = "en-GB,en", calm = false, hour = 10, before = "" } = {}) {
    const { targetId } = await send("Target.createTarget", { url: "about:blank", width, height, newWindow: true });
    const { sessionId } = await send("Target.attachToTarget", { targetId, flatten: true });
    let arrived = () => {};
    const errors = [], ask = (method, params) => send(method, params, sessionId);
    listeners.set(sessionId, ({ method, params }) => {
      if (method === "Runtime.exceptionThrown") errors.push(params.exceptionDetails.exception?.description ?? params.exceptionDetails.text);
      else if (method === "Runtime.consoleAPICalled") errors.push(`console.${params.type}: ${params.args.map((a) => a.value ?? a.description).join(" ")}`);
      else if (method === "Page.loadEventFired") arrived();
      // Chrome notes that it was kept from asking whether to install the page.
      else if (method === "Log.entryAdded" && !(params.entry.level === "info" && params.entry.text.startsWith("Banner not shown: "))) errors.push(`${params.entry.source}: ${params.entry.text} ${params.entry.url ?? ""}`);
    });
    const run = async (expression) => {
      const { result, exceptionDetails: wrong } = await ask("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true, userGesture: true });
      if (wrong) throw new Error(`${wrong.exception?.description ?? wrong.text}\n  in ${expression}`);
      return result.value;
    };
    for (const domain of ["Page", "Runtime", "Log"]) await ask(`${domain}.enable`);
    await ask("Emulation.setFocusEmulationEnabled", { enabled: true });
    await ask("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: dpr, mobile: touch });
    if (touch) await ask("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 5 });
    await ask("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: calm ? "reduce" : "no-preference" }] });
    const { userAgent } = await send("Browser.getVersion");
    await ask("Emulation.setUserAgentOverride", { userAgent, acceptLanguage: languages });
    const clock = `Date.prototype.getHours = () => ${Math.floor(hour)}; Date.prototype.getMinutes = () => ${Math.floor(hour % 1 * 60)};`;
    await ask("Page.addScriptToEvaluateOnNewDocument", { source: `${clock}\n${before}` });
    return {
      send: ask, run, errors,
      /** Opens a page and waits until all of its own code has run. */
      open: async (url) => {
        const loaded = new Promise((done) => { arrived = done; });
        await ask("Page.navigate", { url });
        await loaded;
      },
      photo: async (clip) => Buffer.from((await ask("Page.captureScreenshot", { format: "png", ...(clip ? { clip: { scale: 1, ...clip } } : {}) })).data, "base64"),
      close: () => send("Target.closeTarget", { targetId }),
    };
  }
  /** The pixels of a photograph: its width, and red, green, blue and one more for each. */
  async function pixels(png) {
    const lab = await tab(), text = await lab.run(`(async () => {
      const picture = await createImageBitmap(await (await fetch("data:image/png;base64,${png.toString("base64")}")).blob()), pen = new OffscreenCanvas(picture.width, picture.height).getContext("2d");
      pen.drawImage(picture, 0, 0);
      const { data } = pen.getImageData(0, 0, picture.width, picture.height), parts = [];
      for (let i = 0; i < data.length; i += 32768) parts.push(String.fromCharCode(...data.subarray(i, i + 32768)));
      return picture.width + " " + btoa(parts.join(""));
    })()`);
    await lab.close();
    const [width, data] = text.split(" ");
    return { width: Number(width), data: Buffer.from(data, "base64") };
  }

  return { tab, pixels, close: async () => { await Promise.race([send("Browser.close").catch(() => {}), pause(2000)]); clear(); } };
}
