// Puts small sites live in a folder of this computer, by the program that does it for the real one, and looks at them through a server like the real one.
import { execFile, execFileSync } from "node:child_process";
import { chmodSync, cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, readlinkSync, rmSync, statSync, symlinkSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { gzipSync } from "node:zlib";
import { deepEqual, equal, match, ok } from "node:assert/strict";
import { pause, serve } from "./chrome.mjs";
import { plain } from "./names.mjs";

// These pages are toys: a real place that stands in the environment is not for them.
for (const name of Object.keys(process.env)) if (name.startsWith("DEPLOY_")) delete process.env[name];

const root = join(import.meta.dirname, ".."), GIT = { GIT_CONFIG_GLOBAL: "/dev/null", GIT_CONFIG_SYSTEM: "/dev/null", GIT_AUTHOR_NAME: "a", GIT_AUTHOR_EMAIL: "a@a", GIT_COMMITTER_NAME: "a", GIT_COMMITTER_EMAIL: "a@a" };
const PAGE = {
  "index.html": '<title>1</title><link rel="stylesheet" href="style.css"><link rel="manifest" href="manifest.json"><script type="module" src="main.js"></script>',
  "manifest.json": '{"icons":[{"src":"icon-192.png"}]}', "icon-192.png": "a picture", "style.css": "main{color:red}", "main.js": 'load("later.js");load("worker.js")', "later.js": '"later 1"', "worker.js": '"worker 1"',
};
const BUILD = `#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "\${BASH_SOURCE[0]}")/env.sh"
cd "$CALC_ROOT"
rm -rf -- "\${CALC_SITE:?}"
mkdir -p "$CALC_SITE"
cp -r page/. "$CALC_SITE/"
[ ! -f names ] || node tools/names.mjs "$CALC_SITE"
`;

/** The other computer. */
const FAR = `#!/usr/bin/env bash
while [ $# -gt 0 ]; do case "$1" in -o|-l) shift 2;; -*) shift;; *) break;; esac; done
[ "\${1#somebody@}" = far.example ] || exit 255
shift
program="" what=rsync
if [ "$*" = "bash -s" ]; then program="$(cat)"; what="$(tail -n 1 <<<"$program" | cut -d " " -f 1)"; fi
echo "$what" >> "PLACE/asked"
at="$(wc -l < "PLACE/asked")" lost=0 when=""
[ ! -e "PLACE/lose" ] || read -r lost when < "PLACE/lose"
if [ "$lost" = "$what" ]; then lost="$at"; [ "$when" != "for good" ] || echo "all for good" > "PLACE/lose"; fi
if [ "$lost" = all ] || { [ "$lost" = "$at" ] && [ "$when" != after ]; }; then exit 255; fi
if [ -n "$program" ]; then bash -s <<<"$program"; else sh -c "$*"; fi
code=$?
[ ! -e "PLACE/after-$what" ] || source "PLACE/after-$what"
[ "$at $when" != "$lost after" ] || exit 255
exit "$code"
`;

/** A repository with a small site in it that is built and put live by the real programs, a place for it, and a server that shows what is live there. */
async function world(work) {
  const place = mkdtempSync(join(tmpdir(), "deploy-")), repo = join(place, "calculator"), site = join(place, "site"), bin = join(place, "bin"), closing = [];
  for (const folder of [bin, join(repo, "tools"), join(site, "releases")]) mkdirSync(folder, { recursive: true });
  for (const file of ["tools/deploy.sh", "tools/env.sh", "tools/off.sh", "tools/names.mjs", "web/keeper", ".gitignore"]) cpSync(join(root, file), join(repo, file), { recursive: true });
  const put = (file, text) => { mkdirSync(join(repo, file, ".."), { recursive: true }); writeFileSync(join(repo, file), text); };
  const program = (at, text) => { writeFileSync(at, text); chmodSync(at, 0o755); };
  program(join(repo, "tools/build.sh"), BUILD);
  program(join(repo, "tools/gate.sh"), '#!/usr/bin/env bash\necho "gate asked"\necho "it knows: $(env | grep -c ^DEPLOY_)"\n[ ! -e "$(dirname "$0")/../red" ]\n');
  put("names", "");
  for (const [file, text] of Object.entries(PAGE)) put(`page/${file}`, text);
  const git = (...how) => execFileSync("git", ["-C", repo, ...how], { encoding: "utf8", env: { ...process.env, ...GIT } }).trim();
  git("init", "-q", "-b", "main");
  const it = {
    place, repo, site, bin, put, program, git, url: await serve(join(site, "current")),
    /** Changes files and keeps them. Gives the short name of the commit. */
    commit: (files = {}) => { for (const [file, text] of Object.entries(files)) put(file, text); git("add", "-A"); git("commit", "-q", "--allow-empty", "-m", "a change"); return git("rev-parse", "--short", "HEAD"); },
    /** The next build: this part of the page is another one. */
    next: (number, file = "later.js") => it.commit({ [`page/${file}`]: `"${file} ${number}"`, "page/index.html": PAGE["index.html"].replace("1", number) }),
    env: () => ({ DEPLOY_HOST: "", DEPLOY_FOLDER: site, DEPLOY_URL: it.url }),
    /** Runs the program. Gives how it ended and what it said. */
    deploy: (...how) => it.start(...how).ended,
    start: (...how) => {
      let child;
      const ended = new Promise((done) => { child = execFile(join(repo, "tools/deploy.sh"), how, { cwd: place, env: { ...process.env, ...GIT, PATH: `${bin}:${process.env.PATH}`, CALC_CACHE: join(place, "cache"), ...it.env() } }, (error, out, err) => done({ code: error ? error.code ?? error.signal : 0, said: out + err })); });
      return { child, ended };
    },
    live: () => (existsSync(join(site, "current")) ? readlinkSync(join(site, "current")).replace(/^releases\//, "") : ""),
    releases: () => readdirSync(join(site, "releases")).sort(),
    /** The files of a release by their names without the part that says what is in them, or as they are. */
    files: (release = it.live(), as = (file) => file) => readdirSync(join(site, "releases", release), { recursive: true }).filter((file) => file !== ".release" && statSync(join(site, "releases", release, file)).isFile()).map(as).sort(),
    text: (file, release = it.live()) => readFileSync(join(site, "releases", release, file), "utf8"),
    /** From here on the place is on another computer: whatever is asked for goes to a shell there, as one line. */
    far: () => {
      const here = it.env;
      it.env = () => ({ ...here(), DEPLOY_HOST: "somebody@far.example" });
      program(join(bin, "ssh"), FAR.replaceAll("PLACE", place));
    },
    /** What the program has asked for there since the connection was last touched. */
    asked: () => (existsSync(join(place, "asked")) ? readFileSync(join(place, "asked"), "utf8").trim().split("\n") : []),
    /** The connection is lost at the so many-th thing that is asked for, or at the one by this name: before it is done, after it, or for good. */
    lose: (at, when = "before") => { writeFileSync(join(place, "lose"), `${at} ${when}\n`); rmSync(join(place, "asked"), { force: true }); },
    /** Something happens there each time when this has been done. */
    after: (what, does) => writeFileSync(join(place, `after-${what}`), `${does}\n`),
    /** Has another server between: it may change what the first one answers. */
    between: async (change) => {
      const inner = it.url, server = createServer(async ({ url, headers }, answer) => {
        const from = await fetch(new URL(url, inner)), said = { path: url, packs: headers["accept-encoding"] ?? "", status: from.status, headers: Object.fromEntries(from.headers), body: Buffer.from(await from.arrayBuffer()) };
        await change(said);
        if (said.breaks === "at once") return answer.destroy();
        if (said.breaks) { answer.writeHead(said.status, { ...said.headers, "content-length": said.body.length + 9 }); return answer.write(said.body, () => answer.destroy()); }
        delete said.headers["content-length"]; delete said.headers["transfer-encoding"];
        answer.writeHead(said.status, said.headers).end(said.body);
      });
      await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
      closing.push(() => { server.closeAllConnections(); server.close(); });
      it.url = `http://127.0.0.1:${server.address().port}/`;
      return () => { it.url = inner; };
    },
  };
  try {
    await work(it);
    // Whatever happened, nothing is left of the work on this computer.
    deepEqual(["", "sites", "targets"].flatMap((folder) => { try { return readdirSync(join(place, "cache", folder)); } catch { return []; } }).filter((one) => !["sites", "targets", "deploy.lock"].includes(one)), []);
    ok(!readdirSync(site).includes("current.new"));
  } finally { for (const close of closing) close(); rmSync(place, { recursive: true, force: true }); }
}
const went = ({ code, said }) => equal(code, 0, said), stopped = ({ code, said }, why) => { ok(code !== 0, said); match(said, why); };
/** The hashed files of a release by its own page. */
const own = (w, release) => [...new Set(["index.html", "manifest.json", "sw.js"].flatMap((file) => w.text(file, release).match(/[\w-]+\.[0-9a-f]{8}\.\w+/g) ?? []))].sort();
const FIXED = ["index.html", "manifest.json", "sw.js"];
/** What lies there when one of them is live and the other one was before it. */
const both = (w, ...releases) => [...new Set([...FIXED, ...releases.flatMap((release) => own(w, release))])].sort();

test("the first build goes live over one whose files have no names of their own, and all of that but its page stays beside it", () => world(async (w) => {
  const old = join(w.site, "releases/page-7");
  mkdirSync(join(old, "sounds"), { recursive: true });
  for (const [file, text] of [["index.html", "the old page"], ["calc.wasm", "old engine"], ["main.js", "old main"], ["sounds/key.mp3", "old sound"]]) writeFileSync(join(old, file), text);
  symlinkSync("releases/page-7", join(w.site, "current"));
  const one = w.commit();
  went(await w.deploy());
  equal(w.live(), one);
  deepEqual(w.files(), [...FIXED, ...own(w, one), "calc.wasm", "main.js", "sounds/key.mp3"].sort());
  ok(!w.text("index.html").includes("the old page"));
  equal(w.text("main.js"), "old main");
  equal(await (await fetch(w.url)).text(), w.text("index.html"));
  // With the next one they go: nobody asks for them any more.
  const two = w.next(2);
  went(await w.deploy());
  deepEqual(w.files(), [...new Set([...FIXED, ...own(w, one), ...own(w, two)])].sort());
  deepEqual(w.releases(), [one, two, "page-7"].sort());
}));

test("the files of the last build stay beside the next one, those of the one before go, three releases are kept, and none is touched that is not from here", () => world(async (w) => {
  mkdirSync(join(w.site, "releases/somebody-elses"));
  writeFileSync(join(w.site, "releases/somebody-elses/index.html"), "mine");
  mkdirSync(join(w.site, "releases/0123abc"));
  const names = [w.commit()];
  went(await w.deploy());
  for (const [number, file] of [[2, "later.js"], [3, "worker.js"], [4, "later.js"], [5, "later.js"]]) {
    names.push(w.next(number, file));
    went(await w.deploy());
    const [before, now] = names.slice(-2);
    equal(w.live(), now);
    deepEqual(w.files(), [...new Set([...FIXED, ...own(w, before), ...own(w, now)])].sort());
  }
  deepEqual(w.releases(), [...names.slice(-3), "somebody-elses", "0123abc"].sort());
}));

test("a build that is live already does not go live again, or the files of the one before would go for nothing", () => world(async (w) => {
  const one = w.commit();
  went(await w.deploy());
  w.commit({ "readme": "not of the page" });
  const { code, said } = await w.deploy();
  equal(code, 0, said);
  match(said, /live already/);
  deepEqual(w.releases(), [one]);
}));

test("only what is committed goes live, and only behind the gate", () => world(async (w) => {
  const one = w.commit(), { said } = await w.deploy();
  match(said, /gate asked/);
  // The gate runs these tests too, and they put pages live: it must not know where the real one is.
  match(said, /it knows: 0/);
  w.put("page/later.js", '"not committed"');
  match((await w.deploy()).said, /live already/);
  w.next(2);
  const red = w.commit({ red: "" });
  stopped(await w.deploy(), /gate/);
  equal(w.live(), one);
  deepEqual(w.releases(), [one]);
  const free = await w.deploy("--no-gate");
  went(free);
  ok(!free.said.includes("gate asked"));
  equal(w.live(), red);
  w.git("rm", "-q", "red");
  w.next(3);
  // Any commit can be named, also one that is not the newest.
  went(await w.deploy(one));
  equal(w.live(), `${one}-2`);
  equal(w.text("index.html"), w.text("index.html", one));
  stopped(await w.deploy("nothing-by-this-name"), /no commit/);
  stopped(await w.deploy("--no-gat"), /--no-gat/);
}));

test("a copy that is not whole never goes live", () => world(async (w) => {
  const one = w.commit();
  went(await w.deploy());
  const two = w.next(2), real = execFileSync("which", ["rsync"], { encoding: "utf8" }).trim();
  for (const harm of ['printf x >> "$there"/later.*.js', 'rm "$there"/worker.*.js', 'echo more > "$there"/more.js']) {
    w.program(join(w.bin, "rsync"), `#!/usr/bin/env bash\n"${real}" "$@" || exit\nthere="\${@: -1}"\n${harm}\n`);
    stopped(await w.deploy(), /not as it is here/);
    equal(w.live(), one);
    deepEqual(w.releases(), [one], "the copy is left there");
  }
  rmSync(join(w.bin, "rsync"));
  went(await w.deploy());
  equal(w.live(), two);
}));

test("what comes at the public address is compared too, and if anything is wrong there the last build is live again by itself", () => world(async (w) => {
  const one = w.commit(), first = await w.between((it) => { it.body = Buffer.from("another"); });
  stopped(await w.deploy(), /nothing is live again/);
  deepEqual([w.live(), w.releases()], ["", []]);
  first();
  went(await w.deploy());
  const two = w.next(2), lasting = "public, max-age=31536000, immutable";
  for (const [change, why] of [
    [(it) => { if (it.path.includes("later")) it.body = Buffer.from("another"); }, /later\.\w+\.js is not/],
    [(it) => { if (it.path === "/") it.body = Buffer.from("a page of somebody else"); }, /\/ is not what/],
    // What a browser gets is packed, and that may be another file there.
    [(it) => { if (it.path.includes("main") && it.packs.includes("gzip")) { it.body = gzipSync("an old one"); it.headers["content-encoding"] = "gzip"; } }, /main\.\w+\.js is not/],
    [(it) => { if (it.path.includes("worker")) it.status = 500; }, /worker\.\w+\.js is not.*500/],
    [(it) => { it.headers["cache-control"] = "no-cache"; }, /may not be kept/],
    [(it) => { if (it.path === "/sw.js") it.headers["cache-control"] = lasting; }, /sw\.js may be kept/],
    [(it) => { if (it.path === "/") it.headers["cache-control"] = lasting; }, /\/ may be kept/],
    [(it) => { if (it.status === 404) it.headers["cache-control"] = lasting; }, /not there/],
    [(it) => { if (it.status === 404) it.status = 200; }, /not there/],
  ]) {
    const away = await w.between((it) => { if (w.live() !== one) return change(it); }), end = await w.deploy();
    away();
    stopped(end, why);
    match(end.said, new RegExp(`${one} is live again`));
    equal(w.live(), one);
    deepEqual(w.releases(), [one]);
  }
  went(await w.deploy());
  equal(w.live(), two);
}));

test("who is not alone there changes nothing of the other one's", () => world(async (w) => {
  const one = w.commit();
  went(await w.deploy());
  w.next(2);
  // Somebody makes another release the live one in the meantime.
  const real = execFileSync("which", ["rsync"], { encoding: "utf8" }).trim();
  mkdirSync(join(w.site, "releases/another"));
  for (const file of ["index.html", "calc.wasm"]) writeFileSync(join(w.site, "releases/another", file), "of somebody else");
  w.program(join(w.bin, "rsync"), `#!/usr/bin/env bash\n"${real}" "$@" || exit\nln -sfn releases/another "${w.site}/current"\n`);
  stopped(await w.deploy(), /not live any more/);
  equal(w.live(), "another");
  deepEqual(w.releases(), [one, "another"].sort());
  rmSync(join(w.bin, "rsync"));
  // And from one computer only one goes at a time.
  let asked;
  const reached = new Promise((done) => { asked = done; }), away = await w.between((it) => { if (it.path.includes("later")) { asked(); return pause(1500); } }), slow = w.start();
  await reached;
  stopped(await w.deploy(), /another one/);
  went(await slow.ended);
  away();
}));

test("a file that has been damaged there does not go beside the next build, and does not stop it", () => world(async (w) => {
  const one = w.commit();
  went(await w.deploy());
  const lost = own(w, one).find((file) => plain(file) === "worker.js");
  writeFileSync(join(w.site, "releases", one, lost), "damaged");
  const two = w.next(2, "worker.js"), { code, said } = await w.deploy();
  equal(code, 0, said);
  match(said, new RegExp(`${lost} is damaged`));
  equal(w.live(), two);
  deepEqual(w.files(), [...new Set([...FIXED, ...own(w, one), ...own(w, two)])].filter((file) => file !== lost).sort());
}));

for (const [how, stop] of [
  ["", () => {}],
  [", also when nobody reads what it says any more", (child) => { child.stdout.destroy(); child.stderr.destroy(); }],
  [", also when he does it again and again", (child) => { const more = setInterval(() => child.kill("SIGINT"), 5); child.once("exit", () => clearInterval(more)); }],
]) {
  test(`who stops it before everything has been looked at leaves the last build live${how}`, () => world(async (w) => {
    const one = w.commit();
    went(await w.deploy());
    w.next(2);
    let asked;
    const reached = new Promise((done) => { asked = done; }), away = await w.between((it) => { if (it.path.includes("later")) { asked(); return pause(3000); } });
    const { child, ended } = w.start();
    await reached;
    ok(w.live() !== one, "it was not live yet");
    stop(child);
    child.kill("SIGTERM");
    const { code, said } = await ended;
    ok(code !== 0);
    if (!how) match(said, /is live again/);
    away();
    equal(w.live(), one);
    deepEqual(w.releases(), [one]);
  }));
}

test("what is wrong at the public address does not stay live either when nobody reads what it says any more", () => world(async (w) => {
  const one = w.commit();
  went(await w.deploy());
  w.next(2);
  let run;
  const away = await w.between((it) => { if (it.path.includes("later")) { run.child.stdout.destroy(); run.child.stderr.destroy(); it.body = Buffer.from("another"); } });
  run = w.start();
  ok((await run.ended).code !== 0);
  away();
  equal(w.live(), one);
  deepEqual(w.releases(), [one]);
}));

test("who stops it while the gate runs has not to wait, and nothing of the gate goes on", () => world(async (w) => {
  const pid = join(w.place, "pid");
  w.program(join(w.repo, "tools/gate.sh"), `#!/usr/bin/env bash\ncd "$(dirname "$0")/.."\n( trap "" INT; while :; do echo > "page/$RANDOM"; sleep .01; done ) >/dev/null 2>&1 &\necho $! > "${pid}"\nsleep 120\n`);
  w.commit();
  const { child, ended } = w.start(), began = Date.now();
  while (!existsSync(pid) || !readFileSync(pid, "utf8")) await pause(20);
  child.kill("SIGTERM");
  const { code } = await ended, took = Date.now() - began, part = Number(readFileSync(pid, "utf8"));
  let still = true;
  try { process.kill(part, "SIGKILL"); } catch { still = false; }
  ok(code !== 0);
  ok(took < 90000, "it went on to the end of the gate");
  ok(!still, "a part of the gate goes on");
  equal(w.live(), "");
}));

test("back to the release before, and forward again, each time with the files of the one that was live beside it", () => world(async (w) => {
  const one = w.commit();
  went(await w.deploy());
  stopped(await w.deploy("--rollback"), /no release before/);
  const two = w.next(2);
  went(await w.deploy());
  const page = (release) => w.text("index.html", release);
  for (const [to, from] of [[one, two], [two, one], [one, two]]) {
    const { code, said } = await w.deploy("--rollback");
    equal(code, 0, said);
    ok(!said.includes("gate asked"));
    match(w.live(), new RegExp(`^${to}(-\\d)?$`));
    for (const file of FIXED) equal(w.text(file), execFileSync("cat", [join(w.site, "releases", w.releases().find((name) => name.startsWith(to)), file)], { encoding: "utf8" }));
    const other = w.releases().find((name) => name.startsWith(from));
    deepEqual(w.files(), [...new Set([...FIXED, ...own(w, w.live()), ...own(w, other)])].sort());
    ok(page(w.live()) !== page(other));
    ok(w.releases().length <= 3);
  }
  // One that is damaged there does not come back.
  const last = w.releases().filter((name) => name !== w.live()).find((name) => name.startsWith(two)), now = w.live(), all = w.releases();
  writeFileSync(join(w.site, "releases", last, w.files(last).find((file) => plain(file) === "later.js" && own(w, last).includes(file))), "damaged");
  stopped(await w.deploy("--rollback"), /not whole/);
  equal(w.live(), now);
  deepEqual(w.releases(), all);
}));

test("what keeps nothing on a device never follows what does: nobody who has the page would ever leave it", () => world(async (w) => {
  mkdirSync(join(w.site, "releases/page-7"));
  for (const file of ["index.html", "calc.wasm"]) writeFileSync(join(w.site, "releases/page-7", file), "an old one");
  symlinkSync("releases/page-7", join(w.site, "current"));
  const one = w.commit();
  went(await w.deploy());
  stopped(await w.deploy("--rollback"), /page-7/);
  equal(w.live(), one);
  w.git("rm", "-q", "names");
  w.commit();
  stopped(await w.deploy(), /sw\.js/);
  equal(w.live(), one);
}));

test("the switch goes live in the same way, and the next build after it", () => world(async (w) => {
  const one = w.commit();
  went(await w.deploy());
  went(await w.deploy("--off"));
  equal(w.live(), `${one}-off`);
  ok(w.text("sw.js").includes("unregister"));
  equal(w.text("index.html"), w.text("index.html", one));
  const two = w.next(2);
  went(await w.deploy("--off", "--no-gate"));
  deepEqual(w.files(), [...new Set([...FIXED, ...own(w, one), ...own(w, `${two}-off`)])].sort());
  went(await w.deploy());
  equal(w.live(), two);
  ok(!w.text("sw.js").includes("unregister"));
}));

test("on another computer it is the same", () => world(async (w) => {
  w.far();
  const one = w.commit();
  went(await w.deploy());
  const two = w.next(2);
  went(await w.deploy());
  deepEqual(w.files(), both(w, one, two));
  went(await w.deploy("--rollback"));
  match(w.live(), new RegExp(`^${one}-2$`));
  ok(w.asked().includes("rsync") && w.asked().includes("needed"));
}));

test("whenever the connection is lost for a moment, the last build stays, or the next one is there with all that has to lie beside it", () => world(async (w) => {
  w.far();
  let before = w.commit(), number = 1;
  went(await w.deploy());
  const calls = w.asked().length;
  for (const when of ["before", "after"]) {
    for (let at = 1; at <= calls + 2; at++) {
      const now = w.next(++number), whole = own(w, before);
      w.lose(at, when);
      const { code, said } = await w.deploy("--no-gate"), what = `${w.asked()[at - 1]}, ${when} it was done: ${said}`;
      if (w.live() === before) { ok(code !== 0, what); continue; }
      equal(w.live(), now, what);
      equal(code, 0, what);
      deepEqual(w.files(), [...new Set([...FIXED, ...whole, ...own(w, now)])].sort(), what);
      before = now;
    }
  }
  ok(number > before.length, "it was never lost");
  // Also on the way back from a build that is wrong at the public address.
  w.lose(0);
  const now = w.next(++number), away = await w.between((it) => { if (w.live() !== before && it.path.includes("later")) it.body = Buffer.from("another"); });
  stopped(await w.deploy("--no-gate"), /is not what/);
  const steps = w.asked(), from = steps.indexOf("swap") + 1;
  ok(from > 0 && steps.length > from + 1);
  for (let at = from; at <= steps.length; at++) {
    for (const when of ["before", "after"]) {
      w.lose(at, when);
      const { code, said } = await w.deploy("--no-gate");
      ok(code !== 0);
      equal(w.live(), before, `${steps[at - 1]}, ${when} it was done: ${said}`);
    }
  }
  away();
  ok(now);
}));

test("nothing that can fail is asked for where nobody would hear of it", () => {
  // In a comparison, among the words of a command, behind < <( or beside "local" a failure only looks like an empty answer. In an assignment of its own it stops everything.
  const asks = "\\$\\((?:there|live|shows|number|sums|needed|about|free|ask|came) ?", heard = new RegExp(`(^\\s*|; |then |do |if ! )\\w+="${asks}[^()]*\\)"`, "g"), deaf = (line) => /<\s*<\(/.test(line) || new RegExp(asks).test(line.replace(heard, ""));
  for (const line of ['mapfile -t files < <(there needed "$folder")', '[ "$(live "$1")" != "$2" ] || return 1', 'holds "$(there sums "$folder")" "$mine" || die', 'echo "$(number "$1" "$one") $one"', '  local now="$(live "$1")"', 'a="$(ask "")"; [ "$(came)" = "$b" ]']) ok(deaf(line), line);
  for (const line of ['before="$(there live "$folder")" note=""', '    local now; now="$(live "$1")"', 'code="$(ask "$path")"; got="$(came)"', 'if ours "$1"; then of="$(number "$1" "$one")"; fi', 'holds "$lies" "$mine" || die']) ok(!deaf(line), line);
  const lines = readFileSync(join(root, "tools/deploy.sh"), "utf8").split("\n");
  ok(lines.filter((line) => new RegExp(asks).test(line)).length > 15);
  for (const [at, line] of lines.entries()) ok(!deaf(line), `${at + 1}: ${line}`);
});

test("a release that somebody has copied is his, whatever the copy has in it", () => world(async (w) => {
  const one = w.commit();
  went(await w.deploy());
  cpSync(join(w.site, "releases", one), join(w.site, "releases/my-copy"), { recursive: true });
  for (const number of [2, 3, 4, 5]) { w.next(number); went(await w.deploy("--no-gate")); }
  ok(w.releases().includes("my-copy"));
  ok(!w.releases().includes(one));
}));

test("runs that were broken off do not push out the release to which there has to be a way back", () => world(async (w) => {
  w.far();
  const one = w.commit();
  went(await w.deploy());
  for (const number of [2, 3, 4]) {
    w.next(number);
    w.lose("rsync", "for good");
    ok((await w.deploy("--no-gate")).code !== 0);
    equal(w.live(), one);
  }
  equal(w.releases().length, 4);
  w.lose(0);
  const five = w.next(5);
  went(await w.deploy("--no-gate"));
  equal(w.live(), five);
  went(await w.deploy("--rollback"));
  match(w.live(), new RegExp(`^${one}-`));
}));

test("the newest stay also when there have been more than nine, and what stands there for a number is never a command", () => world(async (w) => {
  const names = [w.commit()], told = join(w.site, "releases", names[0], ".release");
  went(await w.deploy());
  writeFileSync(told, readFileSync(told, "utf8").replace(/^number .*$/m, "number 8"));
  for (const number of [2, 3, 4]) { names.push(w.next(number)); went(await w.deploy("--no-gate")); }
  deepEqual(w.releases(), names.slice(1).sort());
  for (const number of [`a[$(touch ${join(w.place, "done")})]`, "", "08", "9".repeat(30)]) {
    const now = join(w.site, "releases", w.live(), ".release");
    writeFileSync(now, readFileSync(now, "utf8").replace(/^number .*$/m, () => `number ${number}`));
    names.push(w.next(names.length + 1));
    went(await w.deploy("--no-gate"));
    equal(w.live(), names.at(-1));
  }
  ok(!existsSync(join(w.place, "done")));
}));

test("a connection that breaks off once at the public address does not send a good build back", () => world(async (w) => {
  const one = w.commit();
  went(await w.deploy());
  const two = w.next(2), breaks = { worker: "at once", sw: "half way", nothing: 503 }, broken = [];
  const away = await w.between((it) => {
    const how = Object.keys(breaks).find((file) => it.path.startsWith(`/${file}.`));
    if (!how || broken.includes(how)) return;
    broken.push(how);
    if (breaks[how] === 503) it.status = 503; else it.breaks = breaks[how];
  });
  const end = await w.deploy();
  away();
  went(end);
  equal(broken.length, 3);
  equal(w.live(), two);
  ok(w.releases().includes(one));
}));

test("a build that is live already but damaged there goes live anew, with all that lay beside it, and the way back leads past the damaged one", () => world(async (w) => {
  const one = w.commit();
  went(await w.deploy());
  const two = w.next(2);
  went(await w.deploy());
  const lies = w.files(), hurt = own(w, two).find((file) => plain(file) === "later.js");
  writeFileSync(join(w.site, "releases", two, hurt), "damaged");
  const { code, said } = await w.deploy("--no-gate");
  equal(code, 0, said);
  equal(w.live(), `${two}-2`);
  ok(w.text(hurt) !== "damaged");
  deepEqual(w.files(), lies);
  match((await w.deploy("--no-gate")).said, /live already/);
  went(await w.deploy("--rollback"));
  match(w.live(), new RegExp(`^${one}-`));
}));

test("a folder that shows something else, or an address that shows another folder, is left as it is", () => world(async (w) => {
  const theirs = join(w.site, "releases/blog-3"), gated = ({ said }) => ok(!said.includes("gate asked"), "it asks only after the gate");
  mkdirSync(theirs);
  writeFileSync(join(theirs, "index.html"), "a diary");
  symlinkSync("releases/blog-3", join(w.site, "current"));
  const one = w.commit();
  const refused = await w.deploy();
  stopped(refused, /blog-3.*no calculator.*--first/s);
  gated(refused);
  equal(w.live(), "blog-3");
  deepEqual(w.releases(), ["blog-3"]);
  // Only who says that there has never been one gets past it.
  went(await w.deploy("--first"));
  equal(w.live(), one);
  // Nor does it leave anything where there is no place for releases at all.
  const page = join(w.place, "page"), { env } = w;
  mkdirSync(join(page, "htdocs"), { recursive: true });
  symlinkSync("htdocs", join(page, "current"));
  w.env = () => ({ ...env(), DEPLOY_FOLDER: page });
  stopped(await w.deploy("--first"), /does not lead to a release/);
  deepEqual(readdirSync(page).sort(), ["current", "htdocs"]);
  w.env = env;
  // From here on it knows its own. But the address may be another one's.
  w.next(2);
  let seen = false;
  const away = await w.between((it) => { seen ||= w.live() !== one; if (it.path === "/") it.body = Buffer.from("a diary"); }), other = await w.deploy(), back = await w.deploy("--rollback");
  away();
  stopped(other, /do not belong together/);
  gated(other);
  stopped(back, /do not belong together/);
  ok(!seen, "the other one was live for a moment");
  equal(w.live(), one);
}));

test("what comes with the wrong words from the server does not stay live", () => world(async (w) => {
  const one = w.commit();
  went(await w.deploy());
  w.next(2);
  for (const [path, header, value, why] of [
    [/^\/$/, "cache-control", "max-age=86400", /\/ may be kept/], [/^\/sw\.js$/, "cache-control", "max-age=86400", /sw\.js may be kept/], [/manifest/, "cache-control", "", /manifest\.json may be kept/],
    [/nothing/, "cache-control", "max-age=86400", /not there/],
    [/^\/$/, "content-type", "text/plain", /\/ comes as/], [/main/, "content-type", "text/plain", /main\.\w+\.js comes as/], [/style/, "content-type", "text/plain", /style\.\w+\.css comes as/],
  ]) {
    const away = await w.between((it) => { if (w.live() !== one && path.test(it.path)) { if (value) it.headers[header] = value; else delete it.headers[header]; } }), end = await w.deploy("--no-gate");
    away();
    stopped(end, why);
    equal(w.live(), one);
  }
}));

test("when it is stopped or cut off while it tidies up, it has told that the build is live", () => world(async (w) => {
  w.far();
  w.commit();
  went(await w.deploy());
  const two = w.next(2);
  w.lose("prune", "for good");
  const cut = await w.deploy("--no-gate");
  went(cut);
  match(cut.said, new RegExp(`live: ${two}`));
  match(cut.said, /older releases/);
  w.lose(0);
  const three = w.next(3);
  w.after("prune", "sleep 3");
  const { child, ended } = w.start("--no-gate");
  while (w.asked().at(-1) !== "prune") await pause(20);
  child.kill("SIGTERM");
  match((await ended).said, new RegExp(`live: ${three}`));
  equal(w.live(), three);
}));

test("everybody may read what is put there, whoever has built it, and the photographs of the last build stay as well", () => world(async (w) => {
  w.put("tools/build.sh", BUILD.replace("set -euo", "umask 077\nset -euo"));
  const one = w.commit({ "page/stills/wide.avif": "wide", "page/later.js": "show(`stills/${name}.avif`)" }), at = join(w.site, "releases", one);
  went(await w.deploy());
  const photograph = w.files().find((file) => file.startsWith("stills/"));
  const modes = ["", ...readdirSync(at, { recursive: true })].filter((file) => file !== ".release").map((file) => { const it = statSync(join(at, file)); return `${it.isFile() ? "file" : "folder"} ${(it.mode & 0o777).toString(8)}`; });
  deepEqual([...new Set(modes)].sort(), ["file 644", "folder 755"]);
  w.commit({ "page/stills/wide.avif": "wider" });
  went(await w.deploy("--no-gate"));
  equal(w.text(photograph), "wide");
  equal(w.files().filter((file) => file.startsWith("stills/")).length, 2);
}));

test("what goes wrong with its own files while those of the last build come beside them is noticed", () => world(async (w) => {
  w.far();
  const one = w.commit();
  went(await w.deploy());
  const two = w.next(2);
  w.after("copy", `echo more >> "${w.site}/releases/${two}/index.html"`);
  stopped(await w.deploy("--no-gate"), /not as it is here/);
  equal(w.live(), one);
  deepEqual(w.releases(), [one]);
}));

test("what has lost its mark is not deleted, not even what was only just begun", () => world(async (w) => {
  w.far();
  const one = w.commit();
  went(await w.deploy());
  const two = w.next(2);
  w.after("rsync", `echo mine > "${w.site}/releases/${two}/.release"; echo more >> "${w.site}/releases/${two}/index.html"`);
  stopped(await w.deploy("--no-gate"), /was not made here/);
  deepEqual([w.live(), w.releases()], [one, [one, two].sort()]);
}));

test("it never leads to a release that is gone", () => world(async (w) => {
  const one = w.commit();
  went(await w.deploy());
  const two = w.next(2), away = await w.between((it) => { if (it.path.includes("later")) { rmSync(join(w.site, "releases", one), { recursive: true, force: true }); it.body = Buffer.from("another"); } });
  stopped(await w.deploy("--no-gate"), /COULD NOT GO BACK/);
  away();
  equal(w.live(), two);
  ok(existsSync(join(w.site, "current/index.html")));
}));

test("where it goes to stands in the environment, or else in a file that is never committed, and never half in one and half in the other", () => world(async (w) => {
  const one = w.commit(), { DEPLOY_FOLDER, DEPLOY_URL } = w.env();
  w.env = () => ({});
  stopped(await w.deploy(), /DEPLOY_FOLDER/);
  writeFileSync(join(w.repo, ".env.deploy"), `DEPLOY_HOST=\nDEPLOY_FOLDER="${DEPLOY_FOLDER}"\nDEPLOY_URL="${DEPLOY_URL}"\n`);
  equal(w.git("status", "--short"), "");
  w.env = () => ({ DEPLOY_HOST: "far.example" });
  stopped(await w.deploy(), /DEPLOY_FOLDER/);
  w.env = () => ({ DEPLOY_FOLDER: "site", DEPLOY_URL });
  stopped(await w.deploy(), /DEPLOY_FOLDER/);
  w.env = () => ({ DEPLOY_FOLDER: `${DEPLOY_FOLDER}s`, DEPLOY_URL });
  stopped(await w.deploy(), /there is no/);
  w.env = () => ({});
  went(await w.deploy());
  equal(w.live(), one);
}));
