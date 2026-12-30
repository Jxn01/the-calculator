// Two checkouts can be at work at the same time. Neither may measure or serve what the other has built.
import { execFileSync } from "node:child_process";
import { cpSync, mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { equal, notEqual, ok } from "node:assert/strict";

const root = join(import.meta.dirname, "..");
const folder = (which, checkout, env = {}) =>
  execFileSync("bash", ["-c", 'source "$0/tools/env.sh"; echo "${!1}"', checkout, which], { encoding: "utf8", env: { ...process.env, ...env } }).trim();

// cargo tells sources apart by their place within the checkout and by their age. In a folder that two share, it takes what one has compiled for the other's.
for (const which of ["CALC_SITE", "CARGO_TARGET_DIR"]) test(`every checkout has a ${which} of its own, also from a shell that has worked in another one`, () => {
  const place = mkdtempSync(join(tmpdir(), "checkouts-"));
  try {
    for (const name of ["one/calculator", "two/calculator"]) cpSync(join(root, "tools/env.sh"), join(place, name, "tools/env.sh"));
    const here = folder(which, root), one = folder(which, join(place, "one/calculator")), two = folder(which, join(place, "two/calculator"));
    ok(here.length > 1);
    notEqual(one, two);
    notEqual(one, here);
    equal(folder(which, join(place, "two/calculator"), { [which]: one }), two);
  } finally { rmSync(place, { recursive: true, force: true }); }
});

test("no tool names the folder of the site itself", () => {
  for (const name of readdirSync(join(root, "tools"), { recursive: true })) {
    if (!/\.(sh|mjs|py)$/.test(name) || name === "env.sh" || name === "build.test.mjs") continue;
    const text = readFileSync(join(root, "tools", name), "utf8");
    ok(!/CALC_CACHE\/site|cache, "site"|cache\) \/ "site"/.test(text), name);
  }
});

/** The variables a line of a shell script deletes by, without stopping when they are empty. */
const bare = (line) => (/\brm\s+-\w*[rR]|\s--delete\b|\s-delete\b/.test(line) ? line.match(/\$(?!\{\w+:\?)(\w+|\{[^}]*\})/g) ?? [] : []);

test("no script deletes a folder by a variable that may be empty", () => {
  for (const line of ['rm -rf $R', 'rm -rf "$out"/x', 'rsync -a --delete "$N/" there/', 'find $D -delete', 'rm -r "${out}"', 'rm -fr -- "${a:?}/$b"']) ok(bare(line).length, line);
  for (const line of ['rm -rf -- "${out:?}"', "rm -rf /tmp/one", 'rm "$file"', 'cp -r "$a" "$b"']) equal(bare(line).length, 0, line);
  const scripts = execFileSync("git", ["-C", root, "ls-files", "*.sh"], { encoding: "utf8" }).split("\n").filter(Boolean);
  ok(scripts.includes("tools/build.sh"));
  for (const name of scripts) {
    for (const [at, line] of readFileSync(join(root, name), "utf8").split("\n").entries()) equal(bare(line).join(" "), "", `${name}:${at + 1}`);
  }
});
