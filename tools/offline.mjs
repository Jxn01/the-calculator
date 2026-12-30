// Drives the built page without a network, and while the server goes from one build to the next. With --card the browser has a graphics card, and there is the picture too;
// the card is shared, so take the lock for it.
//   node tools/offline.mjs [--card] [part of a name ...]
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { appendFileSync, cpSync, existsSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { built, launch, pause, photographs, plain, rebuilt, serve, site } from "./chrome.mjs";
import { outdated } from "./icons.mjs";
import { letGo } from "./names.mjs";

// Milliseconds for anything to happen. Now and then Chrome notices only after half a minute that what kept the last build has nothing to do any more, and the next one waits for that.
const WAIT = Number(process.env.WAIT ?? 45_000);
const card = process.argv.includes("--card"), only = process.argv.slice(2).filter((part) => part !== "--card");
const browser = await launch({ card }), checks = [];
process.setMaxListeners(0);  // each build that is made here sees to its own end
const check = (name, work) => { if (!only.length || only.some((part) => name.includes(part))) checks.push([name, work]); };

/** The files of a build, as a browser asks for them. */
const filesOf = (folder) => readdirSync(folder, { recursive: true }).filter((file) => statSync(join(folder, file)).isFile()).map((file) => `/${file === "index.html" ? "" : file}`).sort();
/** The pictures for a home screen. Only a phone asks for them, when somebody puts the page there, and the browser, to see whether that can be done. */
const isIcon = (file) => /^\/icon-/.test(file);
const isPhotograph = (file) => file.startsWith("/stills/");
/** Those that every browser keeps: all but these, the photographs and what does the keeping. */
const wholeOf = (folder) => filesOf(folder).filter((file) => file !== "/sw.js" && !isPhotograph(file) && !isIcon(file));
/** Whether a browser shows a photograph of this build: it has some, and there is no graphics card. */
const shown = (folder) => !card && existsSync(join(folder, "stills"));
/** How far what keeps the page has come. */
const STANDS = `navigator.serviceWorker.getRegistration().then((r) => ["installing", "waiting", "active"].map((what) => what + " is " + r?.[what]?.state).join())`;
/** Whether nothing is being installed. */
const RESTS = "navigator.serviceWorker.getRegistration().then((r) => !r?.installing && !r?.waiting)";

/** The next build: every file of it is another one, and it tells of each part that runs. */
const next = (from = site, number = 2) => rebuilt((folder) => {
  for (const file of readdirSync(folder).filter((one) => one !== "sw.js" && one !== "stills")) {
    const at = join(folder, file);
    if (file.endsWith(".js")) appendFileSync(at, `;(globalThis.parts??=[]).push("${plain(file)} ${number}")`);
    else if (file.endsWith(".wasm")) appendFileSync(at, Buffer.from([0, 2, 1, 64 + number]));  // a section that every engine passes over
    else if (file.endsWith(".html")) writeFileSync(at, readFileSync(at, "utf8").replace("<title>", `<meta name="build" content="${number}"><title>`));
    else if (file.endsWith(".css")) appendFileSync(at, `main{--build:${number}}`);
    else if (file.endsWith(".mp3")) appendFileSync(at, Buffer.alloc(number));
    else appendFileSync(at, "\n");
  }
}, from);

/** The next build when only its page is another one: all other files have the names they had. */
const page = (number = 2) => rebuilt((folder) => { const at = join(folder, "index.html"); writeFileSync(at, readFileSync(at, "utf8").replace("<title>", `<meta name="build" content="${number}"><title>`)); });

/** Changes a build for a browser whose store does this to whoever asks it, as soon as that build is at work. */
const sick = (does, folder) => {
  const at = join(folder, "sw.js");
  writeFileSync(at, `for (const what of ["open", "match", "has", "keys", "delete"]) { const real = caches[what]; CacheStorage.prototype[what] = function (...how) { return registration.active ? ${does} : real.apply(this, how); }; }\n${readFileSync(at, "utf8")}`);
  return folder;
};
const REFUSES = `Promise.reject(new DOMException("the disk is broken", "UnknownError"))`, HANGS = "new Promise(() => {})";
const takes = (ms) => `new Promise((done) => setTimeout(done, ${ms})).then(() => real.apply(this, how))`, DAWDLES = takes(1500);

/** Whatever any server here was ever asked for: nothing else can have come into a store. */
const served = new Set();

/** A server that can be cut off, and can go over to another build. `asked` is what it was asked for since somebody looked. */
async function host(folder = site) {
  const it = { now: folder, cut: false, asked: [], block: () => false };
  it.url = await serve(() => it.now, async (name, whole) => { it.asked.push(whole); served.add(whole); return it.cut || await it.block(name, whole); });
  return it;
}

const until = async (right, what) => { let now; for (const end = Date.now() + WAIT; Date.now() < end; await pause(30)) if ((now = await right())) return now; assert.fail(typeof what === "function" ? await what() : what); };

/** The page in a tab, and what these checks do with it. */
async function visit({ url }, { link = "", path = "", ...options } = {}) {
  const tab = await browser.tab(options), { run, send } = tab;
  await tab.open(url + path + (link && `#${encodeURIComponent(link)}`));
  const answer = () => run(`document.querySelector("#answer").textContent`);
  /** Strikes a key where the focus is. */
  const strike = (key) => run(`for (const type of ["keydown", "keyup"]) document.activeElement.dispatchEvent(new KeyboardEvent(type, { key: "${key}", bubbles: true, cancelable: true }))`);
  const it = {
    ...tab, strike,
    /** Types this into the empty calculator and waits for its answer. */
    asks: async (text, wanted) => {
      await run(`document.querySelector("#entry").focus()`);
      await strike("Escape");
      await send("Input.insertText", { text });
      await until(async () => await run(`document.querySelector("#entry").value`) === text && (wanted instanceof RegExp ? wanted.test(await answer()) : await answer() === wanted), async () => `${text} is ${await answer()} and not ${wanted}`);
    },
    build: () => run(`Number(document.querySelector("meta[name=build]")?.content ?? 1)`),
    /** What is kept on the device: the files of each store, the oldest first. No store is opened for it: one that has just gone would be made anew by that. */
    stores: () => run(`(async (names) => {
      const all = [];
      for (const cacheName of await caches.keys()) {
        const found = await Promise.all(names.map((name) => caches.match(name, { cacheName })));
        if (await caches.has(cacheName)) all.push(names.filter((_, i) => found[i]));
      }
      return all;
    })(${JSON.stringify([...served].sort())})`),
    /** Waits until only this is kept, and nothing is on its way any more. Where no photographs are named there may be the two that a visit without a card asks for. */
    keeps: async (files) => {
      const wanted = JSON.stringify([[...files].sort()]), named = files.some(isPhotograph);
      const right = (stores) => JSON.stringify(named ? stores : stores.map((store) => store.filter((name) => !isPhotograph(name)))) === wanted && (named || [0, card ? 0 : 2].includes(stores.flat().filter(isPhotograph).length));
      await until(async () => right(await it.stores()) && await run(`navigator.serviceWorker.getRegistration().then((r) => !!r?.active && r.active.state === "activated" && !r.installing && !r.waiting && !!navigator.serviceWorker.controller)`),
        async () => `kept are ${JSON.stringify((await it.stores()).map((store) => store.length > 40 ? store.length : store))} and not ${wanted}`);
    },
    /** Waits until this build has come and has taken over. Whether the one before it is still there depends on who was first: a page of the new one tells it to go. */
    gets: (folder) => until(async () => (await it.stores()).at(-1)?.filter((name) => !isPhotograph(name)).join() === wholeOf(folder).join() && await run(RESTS)
      && await run(`caches.keys().then((names) => caches.match("/", { cacheName: names.at(-1) })).then((page) => page?.text())`) === readFileSync(join(folder, "index.html"), "utf8"),
      async () => `the next build is not kept, but ${JSON.stringify((await it.stores()).map((store) => store.length))} files, and ${await run(STANDS)}`),
    /** Fetches files as the page would, and says which of them do not come as they are in this folder. */
    wrong: async (folder, files = wholeOf(folder)) => {
      const sizes = await run(`Promise.all(${JSON.stringify(files)}.map((file) => fetch(file).then(async (r) => r.ok ? [...new Uint8Array(await crypto.subtle.digest("SHA-256", await r.arrayBuffer()))].join() : r.status, () => "nothing")))`);
      return files.filter((file, i) => sizes[i] !== [...createHash("sha256").update(readFileSync(join(folder, file === "/" ? "index.html" : file))).digest()].join());
    },
    /** The files that this page has asked for since it was opened, by their names. */
    has: () => run(`performance.getEntriesByType("resource").map(({ name }) => new URL(name).pathname)`),
    /** Closes it. At each opening Chrome itself asks for a picture for a home screen, and tells when it does not come. */
    done: async (expected = () => false) => { const { errors } = tab; await tab.close(); assert.deepEqual(errors.filter((line) => !expected(line) && !/\/icon-\d+\./.test(line)), [], "the page has said something in the console"); },
  };
  return it;
}

/** Everything the calculator does with a file of its own: the engine, a worker, the paper, the sounds and the picture. */
async function works(p, folder) {
  await p.asks("6*7", "42");
  // By their digits: until an answer is there, that to what was typed before it stands in its place.
  await p.asks(HEAVY, DIGITS);
  await p.asks("5+√(40004!)+√(40005!)", "1471113710…");
  const before = await p.run(`document.querySelector("#paper").offsetHeight`);
  await p.asks("12*12", "144");
  await p.strike("Enter");
  if (card) await until(() => p.run(`!!document.querySelector(".over #picture.seen")`), "there is no picture");
  else if (shown(folder)) await until(() => p.run(`!!document.querySelector(".over .still.seen")`), "there is no photograph");
  else await until(() => p.run(`document.querySelector("#paper").offsetHeight > ${before}`), "nothing is printed");
  assert.deepEqual(await p.run(`(async () => [typeof (await import(${JSON.stringify(`/${built(folder, "picture.js").split("/").at(-1)}`)})).open, typeof (await import(${JSON.stringify(`/${built(folder, "sound.js").split("/").at(-1)}`)})).Sound])()`), ["function", "function"]);
}
const HEAVY = "5+√(40002!)+√(40003!)", DIGITS = "3677371029…";
/** A browser that has no service workers. */
const WITHOUT = "delete Navigator.prototype.serviceWorker;";

check("opened once, it is all there without a network", async () => {
  const from = await host(), first = await visit(from);
  await first.keeps(wholeOf(site));
  await first.done();
  from.cut = true;
  from.asked.length = 0;
  for (const [path, link] of [["", ""], ["", "2^10"], ["?from=home", ""]]) {
    const p = await visit(from, { path, link });
    assert.equal(await p.run("crossOriginIsolated"), true);
    if (link) await until(() => p.run(`document.querySelector("#answer").textContent === "1024"`), "the link is not followed");
    await works(p, site);
    assert.deepEqual(await p.wrong(site), []);
    await p.done();
  }
  assert.deepEqual(from.asked.filter((name) => name !== "/sw.js" && !isIcon(name)), [], "it still asks the network");
});

check("a first visit fetches everything once, by names that say what is in it", async () => {
  const from = await host(), p = await visit(from, { link: "√2" });
  await p.keeps(wholeOf(site));
  await p.asks(HEAVY, DIGITS);
  await pause(500);
  assert.deepEqual(from.asked.filter((name) => !isIcon(name) && !isPhotograph(name)).sort(), filesOf(site).filter((name) => !isIcon(name) && !isPhotograph(name)));
  // One, and the same with its keys held.
  const photographs = from.asked.filter(isPhotograph).map((name) => name.replace("-held", ""));
  assert.deepEqual([photographs.length, new Set(photographs).size], shown(site) ? [2, 1] : [0, 0], photographs.join());
  assert.deepEqual(from.asked.filter((name, i) => from.asked.indexOf(name) !== i), []);
  assert.deepEqual(from.asked.filter((name) => plain(name) === name).sort(), ["/", "/manifest.json", "/sw.js"]);
  await p.done();
});

check("nothing is kept before everything stands, nor while a key is held or somebody types", async () => {
  let call;
  const from = await host(), called = new Promise((done) => { call = done; });
  from.block = async (name) => { if (name === "/later.js") await called; return false; };
  const p = await visit(from), key = await p.run(`(() => { const { x, y, width, height } = document.querySelector(".key").getBoundingClientRect(); return { x: x + width / 2, y: y + height / 2 }; })()`);
  await pause(1500);
  assert.ok(!from.asked.includes("/sw.js"), "it does not wait for the rest of the page");
  await p.send("Input.dispatchMouseEvent", { type: "mousePressed", ...key, button: "left", clickCount: 1 });
  call();
  await until(() => from.asked.some((name) => plain(name) === "/later.js"), "the rest was not fetched");
  await pause(2500);
  assert.ok(!from.asked.includes("/sw.js"), "it does not wait for the key");
  await p.send("Input.dispatchMouseEvent", { type: "mouseReleased", ...key, button: "left", clickCount: 1 });
  // The page strikes them itself, so that a busy computer makes no longer breaks between them.
  await p.run(`(async () => { for (let i = 0; i < 12; i++) { for (const type of ["keydown", "keyup"]) document.activeElement.dispatchEvent(new KeyboardEvent(type, { key: String(i % 10), bubbles: true, cancelable: true })); await new Promise((next) => { setTimeout(next, 150); }); } })()`);
  assert.ok(!from.asked.includes("/sw.js"), "it does not wait until nobody types");
  await p.keeps(wholeOf(site));
  await p.done();
});

check("a page goes on with its own files when there is a new build, and the next one is the new build, whole", async () => {
  const from = await host(), first = await visit(from), two = next();
  await first.keeps(wholeOf(site));
  from.now = two;  // and nothing of the old one is left there
  const p = await visit(from);
  assert.equal(await p.build(), 1);
  await p.gets(two);
  from.asked.length = 0;
  for (const page of [first, p]) {
    await works(page, site);
    assert.deepEqual(await page.wrong(site, wholeOf(site).filter((name) => plain(name) !== name)), []);
    assert.equal(await page.run("window.parts"), undefined, "a part of the new build runs on the old page");
  }
  assert.deepEqual(from.asked.filter((name) => name !== "/sw.js" && !isIcon(name)), []);
  // One more beside them is the new one already. The old ones still have what they need.
  const beside = await visit(from);
  assert.equal(await beside.build(), 2);
  await works(beside, two);
  await pause(1500);
  assert.equal((await beside.stores()).length, 2);
  assert.deepEqual(await first.wrong(site, wholeOf(site).filter((name) => plain(name) !== name)), []);
  await first.done();
  await p.done();
  await beside.done();
  const last = await visit(from);
  assert.equal(await last.build(), 2);
  await works(last, two);
  assert.deepEqual((await last.has()).filter((name) => !filesOf(two).includes(name)), []);
  assert.ok((await last.run("parts")).every((part) => part.endsWith(" 2")));
  await last.keeps(wholeOf(two));
  await last.done();
  from.cut = true;
  const alone = await visit(from);
  assert.equal(await alone.build(), 2);
  await works(alone, two);
  await alone.done();
});

check("who only ever loads the page again gets the new build as well, and the old one goes", async () => {
  const from = await host(), p = await visit(from), two = next();
  await p.keeps(wholeOf(site));
  from.now = two;
  const loaded = async () => { await p.send("Page.reload"); await pause(300); await until(() => p.run(`document.readyState === "complete"`), "it does not load"); };
  await loaded();
  assert.equal(await p.build(), 1);
  await p.gets(two);
  await loaded();
  assert.equal(await p.build(), 2);
  await p.keeps(wholeOf(two));
  await p.done();
});

for (const [how, fails] of [["does not arrive", () => true], ["is not there", null]]) {
  check(`nothing is used of a new build of which a file ${how}`, async () => {
    const from = await host(), first = await visit(from), two = next();
    await first.keeps(wholeOf(site));
    await first.done();
    from.now = two;
    const lost = `/${built(two, "printer.mp3").split("/").at(-1)}`, short = fails ? two : rebuilt(() => {}, two);
    if (fails) from.block = (_, whole) => whole === lost;
    else { from.now = short; rmSync(join(short, lost)); }
    for (let i = 0; i < 2; i++) {
      from.asked.length = 0;
      const p = await visit(from);
      assert.equal(await p.build(), 1);
      await until(() => from.asked.includes(lost), "it was not even tried");
      await until(() => p.run(RESTS), "it is not given up");
      await works(p, site);
      assert.deepEqual(await p.wrong(site), []);
      await p.done();
    }
    from.cut = true;
    const alone = await visit(from);
    assert.equal(await alone.build(), 1);
    await works(alone, site);
    const come = (await alone.stores()).flat();
    assert.ok(come.some((name) => filesOf(two).includes(name)), "nothing was left of the first try");
    await alone.done();
    // And when it is all there, it is fetched at last: what has come already is not fetched again.
    from.cut = false;
    from.block = () => false;
    from.now = two;
    from.asked.length = 0;
    const p = await visit(from);
    await p.gets(two);
    assert.ok(from.asked.includes(lost));
    assert.deepEqual(from.asked.filter((name) => plain(name) !== name && come.includes(name)), []);
    await p.done();
    const last = await visit(from);
    assert.equal(await last.build(), 2);
    await last.keeps(wholeOf(two));
    await last.done();
  });
}

for (const beside of [false, true]) {
  check(`who keeps the page goes back to the build before with everybody else, and forward again${beside ? ", also while a page of it is open" : ""}`, async () => {
    const from = await host(), first = await visit(from), two = next();
    await first.keeps(wholeOf(site));
    if (!beside) await first.done();
    for (const [folder, number] of [[two, 2], [site, 1], [two, 2]]) {
      from.now = folder;
      const p = await visit(from);
      // Most often it is still the other one. But the browser may have heard of the change behind the page that was closed last.
      await works(p, await p.build() === 2 ? two : site);
      await until(async () => await p.run(RESTS) && await p.run(`fetch("/").then((page) => page.text())`) === readFileSync(join(folder, "index.html"), "utf8"), "the other build does not take over");
      await p.done();
      const q = await visit(from);
      assert.equal(await q.build(), number);
      await works(q, folder);
      assert.deepEqual(await q.wrong(folder), []);
      if (beside) assert.deepEqual(await first.wrong(site, wholeOf(site).filter((name) => plain(name) !== name)), []);
      else await q.keeps(wholeOf(folder));
      await q.done();
    }
    if (!beside) return;
    await first.done();
    const last = await visit(from);
    await last.keeps(wholeOf(two));
    await last.done();
  });
}

check("a page and what keeps it from two builds are not kept as one", async () => {
  // As if the server went over to the next build between the two.
  const from = await host(), first = await visit(from), mixed = rebuilt(() => {}, next()), three = next(site, 3);
  await first.keeps(wholeOf(site));
  await first.done();
  writeFileSync(join(mixed, "index.html"), readFileSync(join(three, "index.html")));
  from.now = mixed;
  const p = await visit(from);
  await until(() => from.asked.filter((name) => plain(name) === "/main.js").length > 1, "it was not even tried");
  await until(() => p.run(RESTS), "it is not given up");
  await p.done();
  const last = await visit(from);
  assert.equal(await last.build(), 1);
  assert.deepEqual(await last.wrong(site), []);
  await last.done();
  // Who had kept a page that belongs to other files would stay with it from now on.
  from.now = three;
  const then = await visit(from);
  await then.gets(three);
  await then.done();
  const now = await visit(from);
  assert.equal(await now.build(), 3);
  await now.keeps(wholeOf(three));
  await now.done();
});

check("a first visit that sees the next build arrive keeps nothing mixed", async () => {
  let call;
  const from = await host(), called = new Promise((done) => { call = done; }), two = next();
  from.block = async (name) => { if (name === "/later.js" && from.now === site) await called; return false; };
  const p = await visit(from), kept = rebuilt(() => {}, two);
  for (const file of readdirSync(site)) if (plain(file) !== file) cpSync(join(site, file), join(kept, file));
  from.now = kept;
  call();
  await until(() => from.asked.includes("/sw.js"), "nothing was kept at all");
  await pause(1000);
  await p.asks("6*7", "42");
  assert.equal(await p.run("window.parts"), undefined);
  await p.done();
  const last = await visit(from);
  assert.equal(await last.build(), 2);
  await works(last, two);
  await last.keeps(wholeOf(two));
  await last.done();
});

for (const old of [false, true]) {
  check(`a page that nothing keeps gets ${old ? "its own parts" : "no part, and lives on,"} when the server ${old ? "still has" : "no longer has"} them`, async () => {
    let call;
    const from = await host(), called = new Promise((done) => { call = done; }), two = rebuilt(() => {}, next());
    from.block = async (name) => { if (name === "/later.js" || name === "/worker.js") await called; return false; };
    const p = await visit(from, { before: WITHOUT });
    await p.asks("6*7", "42");
    if (old) for (const file of readdirSync(site)) if (plain(file) !== file) cpSync(join(site, file), join(two, file));
    from.now = two;
    call();
    await until(() => from.asked.some((name) => plain(name) === "/later.js"), "the rest was not asked for");
    await p.asks(HEAVY, old ? DIGITS : "not offline.");
    await p.asks("6*8", "48");
    if (old) await until(async () => (await p.has()).some((name) => plain(name) === "/later.js"), "the rest did not come");
    await pause(300);
    assert.equal(await p.run("window.parts"), undefined, "a part of the new build runs on the old page");
    assert.deepEqual(from.asked.filter((name) => plain(name) !== name && !filesOf(site).includes(name)), []);
    await p.done((line) => !old && (line.startsWith("network:") && line.includes("404") || line.includes("icon from the Manifest")));
  });
}

for (const [who, before] of [["has no service workers", WITHOUT], ["refuses them", `ServiceWorkerContainer.prototype.register = () => Promise.reject(new DOMException("no", "SecurityError"));`],
  ["does not even let a page ask", `Object.defineProperty(Navigator.prototype, "serviceWorker", { get() { throw new DOMException("no", "SecurityError"); } });`]]) {
  check(`a browser that ${who} shows the page as ever, and says nothing`, async () => {
    const from = await host(), p = await visit(from, { before });
    await until(() => from.asked.some((name) => plain(name) === "/later.js"), "the rest was not fetched");
    await works(p, site);
    await pause(1500);
    assert.ok(!from.asked.includes("/sw.js"));
    assert.deepEqual(await p.run("caches.keys()"), []);
    await p.done();
  });
}

for (const [languages, name] of [["en-GB,en", "Calculator"], ["hu-HU,hu", "Számológép"], ["de-DE,hu", "Számológép"]]) {
  check(`on a home screen it is a ${name} for who reads ${languages}, and nobody is asked to put it there`, async () => {
    const from = await host(), p = await visit(from, { languages }), { errors, data } = await p.send("Page.getAppManifest"), said = JSON.parse(data);
    assert.deepEqual(errors, []);
    assert.deepEqual((await p.send("Page.getInstallabilityErrors")).installabilityErrors, []);
    assert.deepEqual([said.name, said.short_name, said.name_localized.hu, said.short_name_localized.hu, said.display, said.id], ["Calculator", "Calculator", "Számológép", "Számológép", "standalone", "/"]);
    // A telephone from Apple asks the page itself, when somebody puts it there.
    await until(() => p.run(`document.querySelector("head>meta[name=apple-mobile-web-app-title]")?.content === ${JSON.stringify(name)}`), "it has no name");
    /** The width and height of a picture, and whether anything can be seen through it: there a phone would put black. */
    const look = (file) => p.run(`(async () => { const image = new Image(); image.src = ${JSON.stringify(file)}; await image.decode(); const c = document.createElement("canvas"), pen = c.getContext("2d"); [c.width, c.height] = [image.naturalWidth, image.naturalHeight];
      pen.drawImage(image, 0, 0); const { data } = pen.getImageData(0, 0, c.width, c.height); let clear = false; for (let i = 3; i < data.length; i += 4) clear ||= data[i] < 255; return [c.width + "x" + c.height, clear]; })()`);
    const icons = Object.fromEntries(await Promise.all(said.icons.map(async ({ src, sizes, purpose = "any" }) => [`${sizes} ${purpose}`, await look(src)])));
    icons["180x180 touch"] = await look(await p.run(`document.querySelector("head>link[rel=apple-touch-icon]").href`));
    assert.deepEqual(Object.keys(icons).sort(), ["180x180 touch", "192x192 any", "512x512 any", "512x512 maskable"]);
    for (const [what, found] of Object.entries(icons)) assert.deepEqual(found, [what.split(" ")[0], false], what);
    assert.equal(await p.run(`(() => { const event = new Event("beforeinstallprompt", { cancelable: true }); dispatchEvent(event); return event.defaultPrevented; })()`), true);
    await p.done();
  });
}

if (!card) check("the pictures for a home screen show the calculator as it looks now", async () => {
  assert.deepEqual(await outdated(browser), [], "node tools/icons.mjs makes them anew: they are another one in");
});

if (!card) check("of the photographs those are kept that this browser has asked for, and those of the next build in their place", async () => {
  const lab = await browser.tab(), sheet = async (colour, width, height) => Buffer.from(await lab.run(`(() => { const c = document.createElement("canvas"); [c.width, c.height] = [${width}, ${height}]; const pen = c.getContext("2d"); pen.fillStyle = "${colour}"; pen.fillRect(0, 0, 9999, 9999); return c.toDataURL().split(",")[1]; })()`), "base64");
  const { HELD, HOURS, SHOTS, named } = await import("../web/src/shots.ts"), shots = {}, other = {};
  for (const hour of HOURS) for (const [shot, { width, height }] of Object.entries(SHOTS)) for (const held of [false, true]) {
    const size = held ? [HELD.width, HELD.height] : [width, height];
    shots[`${named(shot, hour, held)}.avif`] = await sheet("#5ab4c8", ...size.map(Math.round));
    other[`${named(shot, hour, held)}.avif`] = await sheet("#c8b45a", ...size.map(Math.round));
  }
  await lab.close();
  const one = rebuilt((folder) => photographs(folder, shots)), two = rebuilt((folder) => photographs(folder, other), one), from = await host(one);
  const AT = (hour) => ({ before: `Date.prototype.getHours = () => ${hour}; Date.prototype.getMinutes = () => 0;` }), seen = (p) => until(() => p.run(`!!document.querySelector(".over .still.seen")`), "there is no photograph");
  const these = (folder, ...wanted) => [...wholeOf(folder), ...filesOf(folder).filter((name) => wanted.some((shot) => [`/stills/${shot}.avif`, `/stills/${shot}-held.avif`].includes(plain(name))))];
  const morning = named("wide", 9.6, false), night = named("wide", 23, false), p = await visit(from, AT(10));
  await seen(p);
  await p.keeps(these(one, morning));
  assert.deepEqual(from.asked.filter((name, i) => from.asked.indexOf(name) !== i), [], "fetched twice");
  await p.done();
  from.cut = true;
  const alone = await visit(from, AT(10));
  await seen(alone);
  await alone.done();
  // At night there is another one, which this browser has never had. Without it the plain face is there.
  const dark = await visit(from, AT(23));
  await dark.asks("6*7", "42");
  await dark.done((line) => line.startsWith("network:") && line.includes("/stills/"));
  from.cut = false;
  const late = await visit(from, AT(23));
  await seen(late);
  await late.keeps(these(one, morning, night));
  await late.done();
  from.now = two;
  const old = await visit(from, AT(10));
  await seen(old);
  await old.gets(two);
  await old.done();
  from.cut = true;
  const last = await visit(from, AT(23));
  await seen(last);
  await last.keeps(these(two, morning, night));
  await last.done();
});

check("to look at the stores makes none", async () => {
  const p = await visit(await host());
  await p.keeps(wholeOf(site));
  // As if one were there when it is asked for, and gone when it is looked into.
  await p.run(`{ const really = globalThis.really = caches.keys.bind(caches); caches.keys = async () => [...await really(), "gone"]; caches.has = async () => true; }`);
  await p.stores();
  assert.equal(await p.run("really().then((names) => names.length)"), 1);
  await p.done();
});

check("a page of an old build that is alone keeps its files when the new one takes over before it has told that it stands", async () => {
  const from = await host(), first = await visit(from), two = next();
  await first.keeps(wholeOf(site));
  await first.done();
  from.now = two;
  const p = await visit(from), key = await p.run(`(() => { const { x, y, width, height } = document.querySelector(".key").getBoundingClientRect(); return { x: x + width / 2, y: y + height / 2 }; })()`);
  // While a key is held it tells nothing.
  await p.send("Input.dispatchMouseEvent", { type: "mousePressed", ...key, button: "left", clickCount: 1 });
  await p.gets(two);
  await p.send("Input.dispatchMouseEvent", { type: "mouseReleased", ...key, button: "left", clickCount: 1 });
  await pause(2500);
  assert.equal(await p.build(), 1);
  await works(p, site);
  assert.deepEqual(await p.wrong(site, wholeOf(site).filter((name) => plain(name) !== name)), []);
  await p.done();
  const last = await visit(from);
  assert.equal(await last.build(), 2);
  await last.keeps(wholeOf(two));
  await last.done();
});

// The browser's own cache has the page and the manifest of the build that the first visit began with. Behind another address they are not looked after there.
check("a first visit that was cut short is made good by the next one, also when there is a new build by then", async () => {
  const from = await host(), two = next();
  from.block = (name) => name === "/picture.js";
  const p = await visit(from, { path: "?a" });
  await until(async () => from.asked.some((name) => plain(name) === "/picture.js") && from.asked.includes("/sw.js") && !await p.run("navigator.serviceWorker.getRegistration().then((r) => !!r)"), "the first visit is not cut short");
  await p.done((line) => line.startsWith("network:"));
  from.block = () => false;
  from.now = two;
  const late = await visit(from, { path: "?a" });
  assert.equal(await late.build(), 2);
  await late.keeps(wholeOf(two));
  assert.deepEqual(await late.wrong(two), []);
  await late.done();
});

for (const [what, does] of [["refuses", REFUSES], ["neither answers nor refuses", HANGS]]) {
  check(`where the browser's store ${what} the page comes from the network, and so does the next build`, async () => {
    const from = await host(sick(does, rebuilt(() => {}))), first = await visit(from), two = next();
    await first.keeps(wholeOf(site));
    await first.done();
    for (let i = 0; i < 2; i++) {
      from.asked.length = 0;
      const p = await visit(from);
      assert.ok(from.asked.includes("/"));
      await works(p, site);
      assert.equal(await p.run(`fetch("/nothing.js").then((r) => r.status)`), 404);
      await p.done((line) => line.includes("/nothing.js"));
    }
    // What keeps this one finds a store that is well again.
    from.now = two;
    const p = await visit(from);
    assert.equal(await p.build(), 2);
    await works(p, two);
    // Who waits for such a store stays at work for minutes, and only then the next one comes in its place. Until then it is the network, as here.
    if (does === HANGS) return p.done();
    await p.gets(two);
    await p.done();
    const last = await visit(from);
    await last.keeps(wholeOf(two));
    await last.done();
  });
}

if (!card) check("a file that comes damaged is not kept, and is fetched again when the server has it whole", async () => {
  // Without a card nobody but what keeps the page asks for this one.
  const damaged = rebuilt(() => {}), from = await host(damaged), at = built(damaged, "picture.js"), lost = `/${at.split("/").at(-1)}`;
  writeFileSync(at, readFileSync(at).subarray(0, 5000));
  const p = await visit(from);
  await until(() => from.asked.includes(lost), "it was not even tried");
  await until(() => p.run(RESTS), "it is not given up");
  await pause(500);
  assert.ok(!(await p.stores()).flat().includes(lost), "it is kept");
  assert.equal(await p.run("navigator.serviceWorker.controller"), null);
  await p.done();
  from.now = site;
  const late = await visit(from);
  await late.keeps(wholeOf(site));
  assert.deepEqual(await late.wrong(site), []);
  await late.done();
});

check("where the browser's store takes its time and the network never answers, the page still comes from the store", async () => {
  const from = await host(sick(DAWDLES, rebuilt(() => {}))), first = await visit(from);
  await first.keeps(wholeOf(site));
  await first.done();
  from.block = () => new Promise(() => {});
  const p = await visit(from);
  await p.asks("6*7", "42");
  await p.asks(HEAVY, DIGITS);
  await p.done();
});

check("where the browser's store takes its time and the server has only an error to give, the page still comes from the store", async () => {
  const from = await host(sick(DAWDLES, rebuilt(() => {}))), first = await visit(from);
  await first.keeps(wholeOf(site));
  await first.done();
  from.now = join(site, "nothing");
  const p = await visit(from);
  await p.asks("6*7", "42");
  await p.asks(HEAVY, DIGITS);
  await p.done((line) => line.includes("404"));
});

/** Stores of somebody else at the same address, and one of a build from before the stores were called after the calculator. */
const OTHERS = ["other-app-v1", "photos"], EARLIER = "0123abcd";
const leaves = async (p) => { await p.run(`Promise.all(${JSON.stringify([...OTHERS, EARLIER])}.map(async (name) => (await caches.open(name)).put("/theirs", new Response(name))))`); };
const left = (p) => p.run(`caches.keys().then((names) => names.filter((name) => ${JSON.stringify([...OTHERS, EARLIER])}.includes(name)).sort())`);

check("what others keep at the same address stays when a new build comes, and an earlier one goes", async () => {
  const from = await host(), p = await visit(from), two = next();
  await p.keeps(wholeOf(site));
  await leaves(p);
  from.now = two;
  for (let i = 0; i < 2; i++) {
    await p.send("Page.reload");
    await pause(300);
    await until(() => p.run(`document.readyState === "complete"`), "it does not load");
    if (!i) await until(async () => await p.run(`caches.keys().then((names) => names.length)`) > 4 && await p.run(RESTS), "the next build does not come");
  }
  await until(async () => !(await left(p)).includes(EARLIER), "the earlier one stays");
  assert.deepEqual(await left(p), OTHERS);
  await p.done();
});

check("what others keep at the same address stays when the switch lets go of the page", async () => {
  const off = rebuilt(() => {}), from = await host(), first = await visit(from);
  letGo(off);
  await first.keeps(wholeOf(site));
  await leaves(first);
  await first.done();
  from.now = off;
  const p = await visit(from);
  await until(async () => (await p.run("caches.keys()")).length === OTHERS.length, "not all of the calculator goes, or more than that");
  assert.deepEqual(await left(p), OTHERS);
  await p.done();
});

check("what is the same in the next build is taken over from the last one, and not fetched again", async () => {
  const from = await host(), first = await visit(from), two = page();
  await first.keeps(wholeOf(site));
  // Else what the browser has of its own would hide it.
  await first.send("Network.clearBrowserCache");
  await first.done();
  from.now = two;
  from.asked.length = 0;
  const p = await visit(from);
  await p.gets(two);
  assert.deepEqual(from.asked.filter((name) => !isIcon(name) && name !== "/manifest.json").sort(), ["/", "/sw.js"]);
  await p.done();
});

check("a file that was damaged on the device does not go from an old build into the next", async () => {
  const from = await host(), first = await visit(from), two = page(), damaged = [built(site, "picture.js"), built(site, "keys-b.mp3")].map((file) => `/${file.split("/").at(-1)}`);
  await first.keeps(wholeOf(site));
  await first.run(`(async () => { const store = await caches.open((await caches.keys())[0]); for (const file of ${JSON.stringify(damaged)}) await store.put(file, new Response("half a fi")); })()`);
  await first.done();
  from.now = two;
  const p = await visit(from);
  await p.gets(two);
  await p.close();
  const last = await visit(from);
  assert.equal(await last.build(), 2);
  await last.keeps(wholeOf(two));
  assert.deepEqual(await last.wrong(two), []);
  await works(last, two);
  await last.done();
});

check("what the browser has lost of a build that is kept is fetched again", async () => {
  const from = await host(), first = await visit(from), keys = `/${built(site, "keys-b.mp3").split("/").at(-1)}`;
  await first.keeps(wholeOf(site));
  await first.run(`(async () => { for (const name of await caches.keys()) await caches.delete(name); })()`);
  await first.done();
  const second = await visit(from);
  await second.keeps(wholeOf(site));
  await second.run(`(async () => { const store = await caches.open((await caches.keys())[0]); await store.delete("/"); await store.delete(${JSON.stringify(keys)}); })()`);
  await second.done();
  const third = await visit(from);
  await third.keeps(wholeOf(site));
  assert.deepEqual(await third.wrong(site), []);
  await third.done();
  from.cut = true;
  const alone = await visit(from);
  await works(alone, site);
  await alone.done();
});

for (const [where, does] of [["", ""], [", also where the browser's store refuses", REFUSES], [", also where the browser's store never answers", HANGS]]) {
  check(`the switch lets go of the page${where}, and the next build is kept again`, async () => {
    const off = rebuilt(() => {}), from = await host(), first = await visit(from), two = next();
    letGo(off);
    if (does) sick(does, off);
    await first.keeps(wholeOf(site));
    await first.done();
    from.now = off;
    const p = await visit(from);
    await until(() => p.run("navigator.serviceWorker.getRegistration().then((r) => !r)"), "it is not let go");
    await works(p, site);
    await p.done();
    for (let i = 0; i < 2; i++) {
      from.asked.length = 0;
      const free = await visit(from);
      assert.ok(from.asked.includes("/"), "it does not come from the network");
      await works(free, site);
      await pause(1000);
      if (!does) assert.deepEqual(await free.stores(), []);
      await free.done();
    }
    from.now = two;
    const late = await visit(from);
    assert.equal(await late.build(), 2);
    await late.keeps(wholeOf(two));
    await late.done();
    from.cut = true;
    const alone = await visit(from);
    await works(alone, two);
    await alone.done();
  });
}

check("the switch leaves nothing behind, also when the only page is closed while it is at work", async () => {
  const off = rebuilt(() => {}), from = await host(), first = await visit(from);
  letGo(off);
  sick(takes(300), off);  // else it is over before anybody can close the page
  await first.keeps(wholeOf(site));
  await first.done();
  from.now = off;
  const p = await visit(from);
  await until(() => p.run(`navigator.serviceWorker.getRegistration().then((r) => r?.active?.state === "activating")`), "the switch does not come");
  await p.done();
  await pause(2000);
  for (let i = 0; i < 2; i++) {
    from.asked.length = 0;
    const free = await visit(from);
    assert.deepEqual((await free.stores()).map((store) => store.length), []);
    assert.ok(from.asked.includes("/"), "it is not let go");
    await free.asks("6*7", "42");
    await free.done();
  }
});

let failed = 0;
const began = Date.now();
async function hand() {
  for (let one = checks.shift(); one; one = checks.shift()) {
    const [name, work] = one, start = Date.now();
    try {
      await Promise.race([work(), pause(6 * WAIT).then(() => assert.fail("it never ends"))]);
      console.log(`ok    ${name} (${Date.now() - start} ms)`);
    } catch (error) {
      failed++;
      console.log(`FAIL  ${name}\n      ${error.message.replaceAll("\n", "\n      ")}`);
    }
  }
}
const all = checks.length;
await Promise.all(card ? [hand()] : [hand(), hand(), hand()]);
console.log(`${all - failed} of ${all} in ${Date.now() - began} ms`);
await browser.close();
process.exit(failed || !all ? 1 : 0);
