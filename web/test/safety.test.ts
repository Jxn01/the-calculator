import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";

const MARKUP = /\b(?:innerHTML|outerHTML|insertAdjacentHTML|setHTMLUnsafe|createContextualFragment|DOMParser|srcdoc|document\.write(?:ln)?)\b/;

/** The files of a folder beside this one and of those in it that end like this, with what they say. */
function sources(folder: string, ending: string): [name: string, text: string][] {
  const from = new URL(folder, import.meta.url);
  return readdirSync(from, { recursive: true }).filter((name) => name.endsWith(ending)).map((name) => [name, readFileSync(new URL(name, from), "utf8")]);
}

test("no source file turns text into markup, since links hold anything", () => {
  assert.ok(MARKUP.test("answer.innerHTML = reply.entry"));
  const all = sources("../src/", ".ts");
  for (const known of ["face.ts", "picture/picture.ts", "sound/sound.ts"]) assert.ok(all.some(([name]) => name === known), known);
  for (const [name, text] of all) assert.equal(MARKUP.exec(text)?.[0], undefined, name);
});

test("no test looks at a clock, since this computer may be slow or busy: cost() says what work costs all the same", () => {
  const WALL = new RegExp([...["performance", "Date"].map((clock) => `\\b${clock}\\.now\\b`), ["cpu", "Usage"].join("")].join("|"));
  assert.ok(WALL.test(["const from = performance", "now();"].join(".")) && WALL.test(["const from = cpu", "Usage();"].join("")));
  const tests = [...sources("./", ".test.ts"), ...sources("../look/", ".test.ts")];
  assert.ok(tests.length >= 12);
  for (const [name, text] of tests) assert.equal(WALL.exec(text)?.[0], undefined, name);
});
