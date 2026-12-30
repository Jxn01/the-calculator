// The name of a built file says what is in it. Whoever has one name has one content, whatever is served by then, so parts of two builds never meet.
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { deepEqual, equal, notEqual, ok, throws } from "node:assert/strict";
import { built, letGo, name, plain } from "./names.mjs";

const SITE = {
  "index.html": '<link rel="manifest" href="manifest.json"><link rel="icon" href="icon.svg"><script type="module" src="main.js"></script>',
  "manifest.json": '{"icons":[{"src":"icon-192.png"}]}', "icon.svg": "<svg/>", "icon-192.png": "\x89PNG",
  "main.js": 'load("later.js");start("calc.wasm","worker.js")', "worker.js": "work()", "calc.wasm": "\0asm main.js",
  "later.js": 'import("sound.js");import(`./still.js`);register("sw.js")', "sound.js": "play(`${folder}keys-b.mp3`)", "keys-b.mp3": "click",
  "still.js": "show(`stills/${name}.avif`)", "stills/wide.avif": "wide", "stills/tall.avif": "tall",
};
const FIXED = ["index.html", "manifest.json", "sw.js"];
const hash = (data) => createHash("sha256").update(data).digest("hex").slice(0, 8);
const files = (folder) => readdirSync(folder, { recursive: true, withFileTypes: true }).filter((one) => one.isFile()).map((one) => join(one.parentPath, one.name).slice(folder.length + 1)).sort();
const text = (folder, file) => readFileSync(join(folder, file), "utf8");

/** Does something with a folder that has these files, named. */
function site(more, work) {
  const folder = mkdtempSync(join(tmpdir(), "names-"));
  try {
    for (const [file, data] of Object.entries({ ...SITE, ...more })) if (data !== null) { mkdirSync(join(folder, file, ".."), { recursive: true }); writeFileSync(join(folder, file), data, "latin1"); }
    return work(folder);
  } finally { rmSync(folder, { recursive: true, force: true }); }
}
const named = (more = {}) => site(more, (folder) => { name(folder); return Object.fromEntries(files(folder).map((file) => [plain(file), file])); });

test("every file is named after what is in it, except the three that are asked for by one name for ever", () => site({}, (folder) => {
  name(folder);
  const all = files(folder);
  deepEqual(all.map(plain).sort(), [...Object.keys(SITE), "sw.js"].sort());
  deepEqual(all.filter((file) => plain(file) === file), FIXED);
  for (const file of all) if (!FIXED.includes(file) && !file.startsWith("stills/")) equal(/\.([0-9a-f]{8})\.\w+$/.exec(file)[1], hash(readFileSync(join(folder, file))), file);
  equal(built(folder, "main.js"), join(folder, all.find((file) => plain(file) === "main.js")));
  throws(() => built(folder, "nothing.js"), /nothing\.js/);
}));

test("who asks for a file asks for it by that name", () => site({}, (folder) => {
  name(folder);
  const now = (file) => built(folder, file).slice(folder.length + 1);
  equal(text(folder, "index.html"), `<link rel="manifest" href="manifest.json"><link rel="icon" href="${now("icon.svg")}"><script type="module" src="${now("main.js")}"></script>`);
  equal(text(folder, "manifest.json"), `{"icons":[{"src":"${now("icon-192.png")}"}]}`);
  equal(text(folder, now("main.js")), `load("${now("later.js")}");start("${now("calc.wasm")}","${now("worker.js")}")`);
  equal(text(folder, now("later.js")), `import("${now("sound.js")}");import(\`./${now("still.js")}\`);register("sw.js")`);
  equal(text(folder, now("sound.js")), `play(\`\${folder}${now("keys-b.mp3")}\`)`);
  equal(readFileSync(built(folder, "calc.wasm"), "latin1"), SITE["calc.wasm"], "what is no text stays as it is");
}));

test("a change gives a new name to that file and to everything that leads to it, and to nothing else", () => {
  const before = named(), changed = (more) => { const after = named(more); return Object.keys(before).filter((file) => after[file] !== before[file]).sort(); };
  deepEqual(changed({}), []);
  deepEqual(changed({ "keys-b.mp3": "clack" }), ["keys-b.mp3", "later.js", "main.js", "sound.js"]);
  deepEqual(changed({ "worker.js": "rest()" }), ["main.js", "worker.js"]);
  deepEqual(changed({ "icon-192.png": "\x89PNG2" }), ["icon-192.png"]);
});

test("the photographs were taken together and lie in one folder with one name", () => {
  const { "stills/wide.avif": wide, "stills/tall.avif": tall, "still.js": still } = named(), folder = /^stills\/[0-9a-f]{8}\//.exec(wide)[0];
  ok(tall.startsWith(folder));
  const other = named({ "stills/tall.avif": "small" });
  notEqual(other["stills/wide.avif"], wide);
  notEqual(other["still.js"], still);
  site({}, (place) => { name(place); equal(text(place, still), `show(\`${folder}\${name}.avif\`)`); });
});

test("a folder that has been named can be changed and named again", () => site({}, (folder) => {
  name(folder);
  const before = files(folder);
  name(folder);
  deepEqual(files(folder), before);
  writeFileSync(built(folder, "worker.js"), "rest()");
  // Fresh from the compiler it asks by plain names.
  writeFileSync(built(folder, "later.js"), SITE["later.js"]);
  name(folder);
  deepEqual(files(folder), Object.values(named({ "worker.js": "rest()" })).sort());
}));

test("what keeps the page has all of its files on its list, the page's own code first, and neither a photograph nor a picture for a home screen", () => site({}, (folder) => {
  name(folder);
  const listed = text(folder, "sw.js").match(/[\w-]+\.[0-9a-f]{8}\.\w+/g);
  equal(plain(listed[0]), "main.js");
  deepEqual([...listed].sort(), files(folder).filter((file) => plain(file) !== file && !/^(stills\/|icon-)/.test(file)));
  for (const file of ["index.html", "manifest.json"]) ok(text(folder, "sw.js").includes(`"${hash(readFileSync(join(folder, file)))}"`), file);
  ok(text(folder, "sw.js").includes(`"${files(folder).find((file) => file.startsWith("stills/")).slice(0, 16)}"`));
}));

test("what has to stay on the server beside the next build stands in the three files with a name for ever, also when the build lets go of the page", () => site({}, (folder) => {
  name(folder);
  const left = () => [...new Set(FIXED.flatMap((file) => text(folder, file).match(/[\w-]+\.[0-9a-f]{8}\.\w+|stills\/[0-9a-f]{8}\//g) ?? []))].sort();
  const all = [...new Set(files(folder).filter((file) => plain(file) !== file).map((file) => file.replace(/^(stills\/\w+\/).*/, "$1")))].sort();
  deepEqual(left(), all);
  letGo(folder);
  deepEqual(left(), all);
  ok(text(folder, "sw.js").includes("unregister"));
}));

test("another page is another build, also when nothing but the page itself has changed", () => {
  const list = (more) => site(more, (folder) => { name(folder); return text(folder, "sw.js"); });
  equal(list({}), list({}));
  const store = (more) => /open\("calculator-([0-9a-f]{8})"\)/.exec(list(more))?.[1] ?? /="calculator-([0-9a-f]{8})"/.exec(list(more))[1];
  notEqual(store({}), store({ "index.html": `${SITE["index.html"]}<p>` }));
});

test("a file that nobody asks for, one that is asked for and not there, or two that ask for each other, stop the build", () => {
  throws(() => named({ "left.js": "over()" }), /left\.js/);
  throws(() => named({ "worker.js": 'load("later.js")', "sound.js": 'load("worker.js")' }), /worker\.js|sound\.js/);
  throws(() => named({ "main.js": "load()" }), /later\.js|worker\.js/);
  for (const [file, more] of [["index.html", '<img src="missing.png">'], ["main.js", ';load("sonud.js")'], ["sound.js", ";play(`${folder}keys-c.mp3`)"], ["manifest.json", '["./icon-512.png"]'], ["main.js", ";load('gone.0123abcd.js')"]])
    throws(() => named({ [file]: SITE[file] + more }), /asks for (missing\.png|sonud\.js|keys-c\.mp3|icon-512\.png|gone\.0123abcd\.js)/, more);
  named({ "main.js": `${SITE["main.js"]};answer.json();"no.";"a.b"` });
});

test("the place of a photograph and of any other file is found again without its name's own part", () => {
  equal(plain("/main.0123abcd.js"), "/main.js");
  equal(plain("/stills/0123abcd/wide-960-held.avif"), "/stills/wide-960-held.avif");
  equal(plain("/keys-b.mp3"), "/keys-b.mp3");
  equal(plain("/main.0123abc.js"), "/main.0123abc.js");
});
