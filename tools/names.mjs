// Gives every file of a built page a name that says what is in it, wherever it is asked for as well, and makes what keeps the page on a device from the list of them.
//   node tools/names.mjs FOLDER                 again, too, after a change in the folder
//   node tools/names.mjs --built FOLDER NAME    where the file of this plain name is
//   node tools/names.mjs --off FOLDER           puts in the place of what keeps the page what lets go of it: see tools/off.sh
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, readdirSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

/** What a browser asks for by the same name for ever: the page, what a home screen knows of it, and what keeps it. */
const FIXED = ["index.html", "manifest.json", "sw.js"], PHOTOS = "stills";
/** The pictures for a home screen. Only a phone needs them, when somebody puts the page there, and then there is a network: nobody has to keep them. */
const ICONS = /^icon-/;
const root = join(import.meta.dirname, ".."), HASH = "[0-9a-f]{8}";
const digest = (data) => createHash("sha256").update(data).digest("hex").slice(0, 8);

/** The name of a file, or a way to it, without the part that says what is in it. */
export const plain = (file) => file.replace(new RegExp(`\\.${HASH}(?=\\.\\w+$)`), "").replace(new RegExp(`((?:^|/)${PHOTOS}/)${HASH}/`), "$1");

/** Where the file of this plain name is in a built folder. */
export function built(folder, wanted) {
  const found = readdirSync(folder).filter((file) => plain(file) === wanted);
  if (found.length !== 1) throw new Error(`${found.length || "no"} files are a ${wanted} in ${folder}`);
  return join(folder, found[0]);
}

/** Finds a file by its plain name or by any that it has had, in the text of another one. */
const asked = (file) => { const [, stem, kind] = /^(.+)(\.\w+)$/.exec(file).map((part) => part.replace(/[.-]/g, "\\$&")); return new RegExp(`(?<![\\w.-])${stem}(?:\\.${HASH})?${kind}(?![\\w-])`, "g"); };

/** Names the photographs, all together. Gives the way to them, if there are any. */
function photographs(folder) {
  const all = join(folder, PHOTOS);
  if (!existsSync(all)) return "";
  const [inside] = readdirSync(all).filter((one) => new RegExp(`^${HASH}$`).test(one)), from = inside ? join(all, inside) : all;
  const shots = readdirSync(from).sort(), now = digest(shots.map((shot) => shot + digest(readFileSync(join(from, shot)))).join()), to = join(all, now);
  mkdirSync(to, { recursive: true });
  if (from !== to) for (const shot of shots) renameSync(join(from, shot), join(to, shot));
  if (inside && from !== to) rmSync(from, { recursive: true });
  return `${PHOTOS}/${now}/`;
}

/** What a file has to have to look like one that is asked for, in a text that the compiler has been over: quotes around it, or the end of a way before it. */
const NAMES = /(?<=["'`}/(])[\w-]+(?:\.[0-9a-f]{8})?\.(?:js|json|css|wasm|mp3|avif|png|svg|html)(?=["'`)])/g;

/** Compiles something of web/keeper to a folder's sw.js. */
const keeper = (source, folder, ...more) => execFileSync("esbuild", [join(root, "web/keeper", source), "--bundle", "--minify", "--format=iife", "--target=es2022", "--log-level=warning",
  `--outfile=${join(folder, "sw.js")}`, "--allow-overwrite", ...more], { stdio: ["ignore", "ignore", "inherit"] });

/** Has a named folder let go of the page wherever it is kept. The names of its files are still told in its sw.js, for whoever puts the next build in its place. */
export const letGo = (folder) => keeper("off.ts", folder, `--footer:js=// ${readdirSync(folder).filter((file) => plain(file) !== file).join(" ")}${existsSync(join(folder, PHOTOS)) ? ` ${PHOTOS}/${readdirSync(join(folder, PHOTOS))[0]}/` : ""}`);

/** Names every file in a folder. */
export function name(folder) {
  const now = new Map(readdirSync(folder).filter((file) => file !== PHOTOS && file !== "sw.js").map((file) => [plain(file), file])), done = new Map(), way = [], stills = photographs(folder);
  /** Finishes a file: first whatever it asks for, then what it says, and its own name last. Gives that. */
  const settle = (file) => {
    if (done.has(file)) return done.get(file);
    if (way.includes(file)) throw new Error(`they ask for each other: ${[...way, file].join(", ")}`);
    way.push(file);
    const from = join(folder, now.get(file));
    let data = readFileSync(from);
    if (/\.(js|html|json|css|svg)$/.test(file)) {
      const before = data.toString("utf8");
      for (const other of before.match(NAMES) ?? []) if (!now.has(plain(other)) && plain(other) !== "sw.js") throw new Error(`${file} asks for ${other}, which is not there`);
      let text = before;
      for (const other of now.keys()) if (other !== file && !FIXED.includes(other) && asked(other).test(text)) text = text.replace(asked(other), settle(other));
      if (stills) text = text.replace(new RegExp(`(?<![\\w.-])${PHOTOS}/(?:${HASH}/)?`, "g"), stills);
      if (text !== before) writeFileSync(from, data = Buffer.from(text));
    }
    const to = FIXED.includes(file) ? file : file.replace(/(?=\.\w+$)/, `.${digest(data)}`);
    if (to !== now.get(file)) renameSync(from, join(folder, to));
    way.pop();
    done.set(file, to);
    return to;
  };
  const fixed = Object.fromEntries(["index.html", "manifest.json"].map((file) => {
    settle(file);
    return [file === "index.html" ? "./" : file, digest(readFileSync(join(folder, file)))];
  }));
  const left = [...now.keys()].filter((file) => !done.has(file));
  if (left.length) throw new Error(`nobody asks for ${left.join(", ")}`);
  // The page's own code comes first: by it a page tells which build it is.
  const files = [...done].filter(([file, to]) => file !== to && !ICONS.test(file)).sort(([a], [b]) => (b === "main.js") - (a === "main.js") || (a < b ? -1 : 1)).map(([, to]) => to);
  const says = { BUILD: `calculator-${digest(JSON.stringify([files, fixed, stills]))}`, FILES: files, FIXED: fixed, STILLS: stills };
  keeper("sw.ts", folder, ...Object.entries(says).map(([what, value]) => `--define:${what}=${JSON.stringify(value)}`));
}

if (import.meta.main ?? process.argv[1] === import.meta.filename) {
  const [first, ...rest] = process.argv.slice(2);
  if (first === "--built") console.log(built(...rest)); else if (first === "--off") letGo(...rest); else name(first);
}
