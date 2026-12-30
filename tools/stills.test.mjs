// What the photographs are counted as old by: whatever can be seen on them.
import { execFileSync } from "node:child_process";
import { appendFileSync, cpSync, mkdtempSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";
import { equal, notEqual } from "node:assert/strict";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url)), work = mkdtempSync(join(tmpdir(), "stills-test-"));
after(() => rmSync(work, { recursive: true, force: true }));
for (const part of ["tools/stills.mjs", "web/src", "web/surfaces"]) cpSync(join(root, part), join(work, part), { recursive: true });
const where = () => execFileSync(process.execPath, [join(work, "tools/stills.mjs"), "where"], { env: { ...process.env, CALC_CACHE: join(work, "cache") }, encoding: "utf8" }).trim();

test("new photographs are due when the picture or a surface has changed, and not before", () => {
  let last = where();
  equal(where(), last);
  for (const file of [...readdirSync(join(work, "web/surfaces")).filter((name) => name.endsWith(".avif")).map((name) => `web/surfaces/${name}`), "web/src/picture/shade.ts", "tools/stills.mjs"]) {
    appendFileSync(join(work, file), "\n");
    const now = where();
    notEqual(now, last, file);
    last = now;
  }
});
