// Drives the built page as a person does, by mouse, finger and keyboard, in a browser without a graphics card. With --card it has one, and the picture
// comes over the plain face while all of this happens; the card is shared, so take the lock for it.
//   node tools/e2e.mjs [--card] [part of a name ...]
import assert from "node:assert/strict";
import { existsSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { FINISH_MS, REST_MS } from "../web/src/calculator.ts";
import { Entry } from "../web/src/entry.ts";
import { HOLD_MS, KEYS } from "../web/src/keys.ts";
import { casts } from "../web/src/casts.ts";
import { hourly } from "../web/src/hour.ts";
import { NEARER, cupped } from "../web/src/roll.ts";
import { slower } from "../web/test/cost.ts";
import { ANSWER, DISPLAY, ENTRY, KEYS as PLACES, SHEET, SLOT, TAPE, frame, keyRect, laid, places, tapeLength } from "../web/src/picture/layout.ts";
import { COMMA, HELD, HOURS, ROLL, SHOTS, named } from "../web/src/shots.ts";
import { Core } from "../web/src/wasm.ts";
import { LEAST, signs } from "../web/look/print.ts";
import { built, launch, pause, photographs, plain, rebuilt, serve, site } from "./chrome.mjs";

const WAIT = Number(process.env.WAIT ?? 20_000);  // milliseconds for anything to be seen
const ROWS = Number(process.env.ROWS ?? 4);  // of things done at random
const card = process.argv.includes("--card"), only = process.argv.slice(2).filter((part) => part !== "--card");
// Without a card these look at the plain face: whether a build has photographs, which cover it, depends on the computer it was made on. Further down are some that all have.
const face = !card && existsSync(join(site, "stills")) ? rebuilt((folder) => photographs(folder)) : site, url = await serve(face), browser = await launch({ card }), checks = [], { exports } = await WebAssembly.instantiate(new WebAssembly.Module(readFileSync(built(site, "calc.wasm")))), engine = new Core(exports, "en");
/** The browser itself edits only with the numbers of keys. */
const NUMBERS = { Backspace: 8, End: 35, Home: 36, ArrowLeft: 37, ArrowRight: 39, Delete: 46 };
/** Whether a line in the console is the browser itself telling that this file did not come. */
const missed = (file) => (line) => line.startsWith("network:") && plain(line.trim()).endsWith(`/${file}`);
/** Nothing keeps such a page on the device: that would fetch everything there is, and here it is the page's own needs that are counted. */
const UNKEPT = "delete Navigator.prototype.serviceWorker;";
const check = (name, work) => { if (!only.length || only.some((part) => name.includes(part))) checks.push([name, work]); };

/** The page in a tab of its own, and hands for it. The browser says that an event has been sent before the page has dealt with it, so nothing here asks once
 *  after one: it waits until the page shows what it should, or has the page itself write down what it showed. */
async function page({ link = "", from = url, ...options } = {}) {
  // With a picture that is looked at it is always ten o'clock, so that the light is the same.
  if (card) options = { before: "Date.prototype.getHours = () => 10; Date.prototype.getMinutes = () => 0;", ...options };
  const { width = 1280, height = 720 } = options, tab = await browser.tab(options), { send, run } = tab, seen = places(width, height, 0), { unit, left, top } = frame(width, height);
  await tab.open(from + (link && `#${encodeURIComponent(link)}`));
  const LOOK = `({ entry: document.querySelector("#entry").value, answer: document.querySelector("#answer").textContent, hash: decodeURIComponent(location.hash.slice(1)),
    paper: document.querySelector("#paper").offsetHeight, down: [...document.querySelectorAll(".key")].flatMap((key, i) => key.classList.contains("down") ? [i] : []).join() })`;
  const look = () => run(LOOK);
  /** Waits until the page shows this. Says what it shows when it never does. */
  const until = async (wanted, what = "") => {
    const right = (now) => Object.entries(wanted).every(([name, value]) => (value instanceof RegExp ? value.test(now[name]) : now[name] === value));
    let now;
    for (const end = Date.now() + WAIT; Date.now() < end; await pause(15)) if (right((now = await look()))) return now;
    assert.fail(`${what} wanted ${Object.entries(wanted).map(([k, v]) => `${k} ${v}`).join(", ")}, seen ${JSON.stringify(now)}`);
  };
  const middle = ({ x, y, width: w, height: h }) => [x + w / 2, y + h / 2], at = (key) => middle(seen.keys[key]);
  const mouse = (type, [x, y], more = {}) => send("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons: type === "mouseReleased" ? 0 : 1, clickCount: 1, ...more });
  /** A finger at a moment of its own, in seconds: how long it stays then does not depend on how busy the computer is. */
  const finger = (timestamp, type, ...points) => send("Input.dispatchTouchEvent", { type, timestamp, touchPoints: points.map(([x, y], id) => ({ x, y, id })) });
  const touch = (type, ...points) => finger(undefined, type, ...points);
  // Both halves go out together, so that a slow moment of this program makes no hold of a tap.
  const click = (point, more) => Promise.all([mouse("mousePressed", point, more), mouse("mouseReleased", point, more)]);
  const tap = (point) => Promise.all([touch("touchStart", point), touch("touchEnd")]);
  const strike = (type, key, more = {}) => send("Input.dispatchKeyEvent", { type, key, code: NUMBERS[key] ? key : "", windowsVirtualKeyCode: NUMBERS[key], ...([...key].length === 1 && type === "keyDown" ? { text: key } : {}), ...more });
  const key = (name, more) => Promise.all([strike("keyDown", name, more), strike("keyUp", name, more)]);
  /** What a keyboard does that composes: the word it is at work on, and what it puts in at last. */
  const compose = (text, more) => send("Input.imeSetComposition", { text, selectionStart: text.length, selectionEnd: text.length, ...more }), put = (text) => send("Input.insertText", { text });
  await until({ entry: link || "", answer: link ? /./ : "0" }, "at the beginning");
  const [line, answer] = await run(`["#entry", "#answer"].map((id) => { const { x, y, width, height } = document.querySelector(id).getBoundingClientRect(); return [x + width / 2, y + height / 2]; })`);
  return {
    ...tab, look, until, at, mouse, touch, finger, click, tap, strike, key, compose, put, seen, unit,
    // All of it goes out at once: some of what the page does depends on how long nothing has followed.
    type: async (text) => { await Promise.all([...text].map((c) => key(c))); },
    line, answer,
    /** Waits until so many rows are printed, the empty one after each calculation among them. The plain paper is not drawn while a picture lies over it: then the paper on the screen has to end where it should, and beyond it is the desk. */
    rows: async (count) => {
      const long = tapeLength(count), tall = Math.ceil((Math.min(long, top / unit + TAPE.line) + NEARER + SLOT.y + 1.5) * unit);
      const white = async (up) => {
        const { data } = await browser.pixels(await tab.photo({ x: Math.round(left + (TAPE.x + TAPE.width / 4) * unit), y: Math.round(top - up * unit), width: 4, height: 2 }));
        return data[2] > 0.7 * data[0];
      };
      let now, since = Infinity;
      for (const end = Date.now() + WAIT; Date.now() < end; await pause(15)) {
        if (!await run(`!!document.querySelector(".over")`)) { if ((now = (await look()).paper) === tall) return; continue; }
        now = [await white(Math.min(long, top / unit) - 6), long + 20 < top / unit && await white(long + 16)];
        since = now[0] && !now[1] ? Math.min(since, Date.now()) : Infinity;
        if (Date.now() - since > 500) return;  // it did not only pass there on its way out
      }
      assert.fail(`${count} rows of the tape: ${typeof now === "number" ? `it is ${now} pixels tall and not ${tall}` : `there is paper near its end: ${now[0]}, and beyond it: ${now[1]}`}`);
    },
    /** Waits until these keys are down and no others. */
    down: (...keys) => until({ down: keys.map((key) => PLACES.indexOf(key)).join() }, `the keys that are down, here as numbers, after ${keys.join(" ") || "all came up"}:`),
    /** Does something, and gives what the page showed as soon as it had dealt with the event that comes of it, however long it takes until somebody asks. One of another key does not count. */
    soon: async (event, work, name = null) => {
      await run(`{ window.shown = null; const heard = (e) => {
        if (${JSON.stringify(name)} && e.key !== ${JSON.stringify(name)}) return;
        removeEventListener(${JSON.stringify(event)}, heard, true);
        queueMicrotask(() => setTimeout(() => { window.shown = ${LOOK}; }));
      }; addEventListener(${JSON.stringify(event)}, heard, true); }`);
      await work();
      for (const end = Date.now() + WAIT; Date.now() < end; await pause(15)) { const shown = await run("shown"); if (shown) return shown; }
      assert.fail(`the page never heard of ${event}`);
    },
    done: async () => { const { errors } = tab; await tab.close(); assert.deepEqual(errors, [], "the page has said something in the console"); },
  };
}

for (const [width, height, touch] of [[390, 844, true], [1280, 720], [1920, 1022], [3840, 2045]]) {
  check(`everything lies where the picture has it at ${width} × ${height}`, async () => {
    const p = await page({ width, height, touch });
    const found = await p.run(`[".key", ".glass", "#cells"].flatMap((all) => [...document.querySelectorAll(all)]).map((e) => {
      const { x, y, width, height } = e.getBoundingClientRect(); return [x + width / 2, y + height / 2]; })`);
    // The keys and the display lie where a finger finds them. Nobody touches the cells: they lie where the picture shows them, seen from above the middle.
    [...PLACES.map((key) => p.seen.keys[key]), p.seen.display, p.seen.solar].map(({ x, y, width: w, height: h }) => [x + w / 2, y + h / 2]).forEach((wanted, i, all) => {
      assert.ok(Math.hypot(found[i][0] - wanted[0], found[i][1] - wanted[1]) < (i === all.length - 1 ? p.unit : 0.5), `number ${i} is at ${found[i]} and not at ${wanted}`);
    });
    assert.deepEqual(await p.run("[document.documentElement.scrollWidth, document.documentElement.scrollHeight]"), [width, height]);
    await p.done();
  });
}

check("the light is that of the hour", async () => {
  for (const [hour, left] of [[10, false], [18, true], [23, false]]) {
    const p = await page({ before: `Date.prototype.getHours = () => ${hour}; Date.prototype.getMinutes = () => 0;` });
    const [ground, bar, shadow] = await p.run(`[getComputedStyle(document.body).backgroundColor, document.querySelector("meta[name=theme-color]").content, getComputedStyle(document.querySelector(".case")).boxShadow]`);
    const desk = `rgb(${hourly(hour).desk.join(", ")})`;
    assert.deepEqual([ground, bar.replaceAll(",", ", ")], [desk, desk]);
    // The last shadow in the list is the one on the desk: colour, to the right, down, and so on.
    const aside = parseFloat(shadow.split("rgb").at(-1).split(")")[1]);
    assert.ok(Math.abs(aside) > 10 && aside < 0 === left, `the shadow at ${hour}: ${shadow}`);
    await p.done();
  }
});

check("every key by mouse, pressed and held", async () => {
  const p = await page();
  for (const [key, { tap, hold }] of Object.entries(KEYS)) {
    await p.click(p.at("C"));
    await p.until({ entry: "" });
    const shown = await p.soon("pointerdown", () => p.mouse("mousePressed", p.at(key)));
    assert.equal(shown.entry, key === "." ? "0." : tap, `${key} went down`);
    await p.down(key);
    await p.until({ entry: hold }, `${key} is held:`);
    await p.mouse("mouseReleased", p.at(key));
    await p.down();
  }
  await p.done();
});

check("a sum by mouse, its tape, and what comes after", async () => {
  const p = await page();
  for (const key of "128×7") await p.click(p.at(key));
  await p.until({ entry: "128×7", answer: "896", hash: "128 × 7" });
  await p.click(p.at("="));
  await p.rows(3);
  for (const key of "+4") await p.click(p.at(key));
  await p.until({ entry: "896+4", answer: "900" });
  await p.click(p.at("="));
  await p.rows(6);
  await p.click(p.at("5"));
  await p.until({ entry: "5", answer: "5" });
  await p.done();
});

check("fingers: two at once, one that slides off, one that is held, one that swipes", async () => {
  const p = await page({ width: 390, height: 844, dpr: 3, touch: true, before: `window.stopped = null; let last = -1; const { setTimeout: set, clearTimeout: clear } = window;
    window.setTimeout = (work, ms, ...all) => { if (!stopped || ms !== ${HOLD_MS}) return set(work, ms, ...all); stopped.set(--last, work); return last; };
    window.clearTimeout = (id) => { if (!stopped?.delete(id)) clear(id); };` });
  await p.tap(p.at("7"));
  await p.until({ entry: "7" });
  await p.touch("touchStart", p.at("1"));
  await p.touch("touchMove", p.at("1"), p.at("2"));
  await p.touch("touchStart", p.at("1"), p.at("2"));
  await p.until({ entry: /^7(1|!)(2|²)$/ });
  await p.touch("touchEnd");
  // Off the key before it is held: what it typed stays. The time for that stands still here, or a busy computer could not be as quick, and passes at once.
  const [x, y] = p.at("3"), landed = Date.now() / 1000;
  await p.tap(p.at("C"));
  await p.until({ entry: "" });
  await p.run("stopped = new Map()");
  await p.finger(landed, "touchStart", [x, y]);
  await p.down("3");
  await p.finger(landed + 0.1, "touchMove", [x, y - 90 * p.unit]);
  await p.down();
  await p.run("for (const work of stopped.values()) work(); stopped = null");
  await p.touch("touchEnd");
  await p.until({ entry: "3" });
  await p.touch("touchStart", p.at("÷"));
  await p.until({ entry: "3√" });
  await p.touch("touchEnd");
  await p.tap(p.at("4"));
  await p.until({ entry: "3√4", answer: "6" });
  const [lx, ly] = p.line;
  await p.touch("touchStart", [lx, ly]);
  for (const dx of [15, 30, 60]) await p.touch("touchMove", [lx - dx, ly]);
  await p.touch("touchEnd");
  await p.until({ entry: "3√" });
  await p.done();
});

check("a quick tap is a tap, and a hold a hold, also when the page stands still meanwhile", async () => {
  const p = await page({ width: 390, height: 844, dpr: 3, touch: true, before: `window.busy = 0; window.ups = 0; addEventListener("pointerup", () => { window.ups++; });
    addEventListener("pointerdown", () => { for (const end = performance.now() + busy; performance.now() < end;); });` });
  await p.run("busy = 700");
  let ups = 0;
  for (const [stays, entry] of [[0.06, "7"], [0.5, "sin("], [0.06, "7"], [0.06, "7"], [0.06, "7"]]) {
    const landed = Date.now() / 1000;
    // Both are under way before the page has time for either.
    await Promise.all([p.finger(landed, "touchStart", p.at("7")), pause(60).then(() => p.finger(landed + stays, "touchEnd"))]);
    ups++;
    for (const end = Date.now() + WAIT; await p.run("ups") < ups; await pause(20)) assert.ok(Date.now() < end, "the finger did not come up");
    await pause(100);
    assert.equal((await p.look()).entry, entry, `a finger that was there for ${stays} s`);
    await p.key("Escape");
    await p.until({ entry: "" });
  }
  await p.done();
});

check("a key comes up when the system takes the finger away, and when somebody leaves the window", async () => {
  const p = await page({ width: 390, height: 844, dpr: 3, touch: true }), landed = Date.now() / 1000;
  await p.finger(landed, "touchStart", p.at("3"));
  await p.down("3");
  await p.finger(landed + 0.1, "touchCancel");
  await p.down();
  await pause(HOLD_MS * 1.5);
  await p.until({ entry: "3" }, "nobody holds it any more:");
  await p.strike("keyDown", "8");
  await p.down("8");
  await p.run(`dispatchEvent(new Event("blur")), 0`);
  await p.down();
  await p.done();
});

check("typing anywhere on the page", async () => {
  const p = await page();
  await p.run("document.activeElement.blur()");
  await p.type("12*3");
  await p.until({ entry: /^12[*×]3$/, answer: "36" });
  await p.key("Backspace");
  await p.type("4");
  await p.until({ answer: "48" });
  await p.key("Enter");
  await p.rows(3);
  await p.strike("keyDown", "/", { code: "NumpadDivide" });
  await p.down("÷");
  await p.strike("keyUp", "/", { code: "NumpadDivide" });
  await p.down();
  await p.type("6");
  await p.until({ entry: /^48[/÷]6$/, answer: "8" });
  await p.key("Escape");
  await p.until({ entry: "", answer: "0" });
  await p.done();
});

check("the caret, and the keys that move it", async () => {
  const p = await page();
  await p.type("128*7");
  // Between the 2 and the 8, four letters from the end.
  const [, y] = p.line, { display } = p.seen, right = display.x + display.width - (DISPLAY.x + DISPLAY.width - ENTRY.right) * p.unit;
  await p.click([right - 3.1 * 6 * ENTRY.dot * p.unit, y]);
  await p.type("0");
  await p.until({ entry: /^1208[*×]7$/, answer: "8456" });
  await p.key("Delete");
  await p.until({ entry: /^120[*×]7$/, answer: "840" });
  await p.key("End");
  await p.key("Delete");
  await p.until({ entry: "", answer: "0" });
  await p.done();
});

for (const where of ["in the entry line", "beside it"]) {
  check(`= on a keyboard finishes, or makes a statement, ${where}`, async () => {
    const p = await page();
    if (where === "beside it") await p.run("document.activeElement.blur()");
    await p.type("2+2=5");
    await p.until({ entry: "2+2=5", answer: "false." });
    await p.key("Escape");
    await p.type("2+2");
    const { entry, answer } = await p.soon("keyup", () => p.key("="));
    assert.deepEqual([entry, answer], ["2+2=", "4"], "it is text at first");
    await p.type("=");
    await p.rows(3);
    await p.type("*3");
    await p.until({ entry: "4*3", answer: "12" });
    // And by itself, when nothing follows.
    await p.type("=");
    await p.rows(6);
    await p.done();
  });
}

check("a = that was typed finishes nothing when the caret is moved after it", async () => {
  const p = await page(), { display } = p.seen, right = display.x + display.width - (DISPLAY.x + DISPLAY.width - ENTRY.right) * p.unit;
  // Between the 8 and the sign, three letters from the end. All of it goes out at once: it has to come before the entry is finished.
  await Promise.all([p.type("128*7="), p.click([right - 3 * 6 * ENTRY.dot * p.unit, p.line[1]])]);
  await p.until({ entry: /^128[*×]7=$/, answer: "896" });
  await pause(1.5 * FINISH_MS);
  await p.type("0");
  await p.until({ entry: /^1280[*×]7=$/, answer: "8960", paper: (await p.look()).paper });
  await p.key("Enter");
  await p.rows(3);
  await p.done();
});

check("one = too many on a phone's keyboard, which tells of no keys", async () => {
  const p = await page(), types = async (text) => { for (const letter of text) await p.send("Input.insertText", { text: letter }); };
  await types("2+2===");
  await p.until({ entry: "2+2", answer: "4" });
  await types("5");
  await p.until({ entry: "5", answer: "5" });
  await p.done();
});

for (const [languages, mark, comma] of [["hu-HU,hu", ",", ","], ["en-GB,en", ".", ","], ["en-US,en", ".", "."]]) {
  check(`the decimal key of the number pad sends ${comma} on a page in ${languages}`, async () => {
    const p = await page({ languages });
    await p.type("1");
    await p.key(comma, { code: "NumpadDecimal" });
    await p.type("234");
    await p.until({ entry: `1${mark}234`, answer: `1${mark}234` });
    await p.type("*2");
    await p.until({ answer: `2${mark}468` });
    assert.equal(await p.run(`(([key, tail]) => (tail.checkVisibility() ? "," : ".") + document.documentElement.lang)([...document.querySelectorAll(".point, .tail")])`), mark + languages.slice(0, 2));
    await p.done();
  });
}

check("numbers of other people are pasted", async () => {
  const p = await page(), read = async (text, answer) => {
    for (const inside of [true, false]) {
      await p.key("Escape");
      await p.until({ entry: "" });
      if (inside) {
        await p.click(p.line);
        await p.send("Input.insertText", { text });
      } else {
        await p.run(`{ document.activeElement.blur(); const clipboardData = new DataTransfer(); clipboardData.setData("text/plain", ${JSON.stringify(text)});
          document.body.dispatchEvent(new ClipboardEvent("paste", { clipboardData, bubbles: true, cancelable: true })); }`);
      }
      await p.until({ answer }, `${text}:`);
    }
  };
  await read("1 234 567,5", "1234567.5");
  await read("1,234,567.5", "1234567.5");
  await read("1.234.567,5", "1234567.5");
  await read("−12\n", "−12");
  await read("2 × 3", "6");
  // A fraction as it is copied from a page, and two cells of a table: not one number.
  await read("7\n100", "pardon?");
  await read("12\t345", "pardon?");
  await read("12 +\n3", "15");
  // The caret stands behind what was pasted, and the next letter goes there: at the end, in the middle, and where something was selected.
  for (const [from, to, text, entry] of [[5, 5, "6\n", "12+3467"], [2, 2, "\t345\n", "123457+34"], [0, 2, "8\n+9", "8  +97+34"]]) {
    await p.key("Escape");
    await p.click(p.line);
    await p.type("12+34");
    await p.until({ entry: "12+34" });
    await p.run(`document.querySelector("#entry").setSelectionRange(${from}, ${to})`);
    await p.send("Input.insertText", { text });
    await p.type("7");
    await p.until({ entry });
  }
  // Dropped with the mouse.
  await p.key("Escape");
  await p.until({ entry: "" });
  const [x, y] = p.line, data = { items: [{ mimeType: "text/plain", data: "7\n100" }], files: [], dragOperationsMask: 1 };
  for (const type of ["dragEnter", "dragOver", "drop"]) await p.send("Input.dispatchDragEvent", { type, x, y, data });
  await p.until({ entry: "7  100", answer: "pardon?" });
  await p.done();
});

/** Undoes a step, or does it again, and gives the entry after it. */
const step = async (p, key, command) => {
  const name = key.toLowerCase(), more = { code: `Key${key}`, windowsVirtualKeyCode: key.charCodeAt(0), modifiers: 2 };
  return (await p.soon("keyup", async () => { await p.strike("rawKeyDown", name, { ...more, commands: [command] }); await p.strike("keyUp", name, more); }, name)).entry;
};
const undo = (p) => step(p, "Z", "Undo"), redo = (p) => step(p, "Y", "Redo");
/** Goes on with one of them until nothing changes any more, and gives what was seen on the way. */
const walk = async (p, way) => {
  const seen = [];
  for (let last = (await p.look()).entry, still = 0; still < 3;) {
    const entry = await way(p);
    if (entry === last) still++;
    else { still = 0; seen.push(last = entry); }
  }
  return seen;
};

check("everything can be undone and done again, a step at a time, and nothing else is seen on the way", async () => {
  const p = await page();
  const paste = (from, to, text) => p.run(`document.querySelector("#entry").setSelectionRange(${from}, ${to})`).then(() => p.put(text));
  const deeds = [
    ["1 12 12* 12*3 12*34", () => p.type("12*34")],
    ["12*347", () => p.click(p.at("7"))],
    // The 7 was there only until the key had been held for long enough.
    ["12*347sin(", async () => { await p.mouse("mousePressed", p.at("7")); await p.until({ entry: "12*347sin(" }); await p.mouse("mouseReleased", p.at("7")); }],
    ["12*3458", () => paste(5, 10, "58\n")],
    ["1__6*3458", () => paste(0, 2, "1\t6")],
    ["_", () => p.click(p.at("C"))],
    ["2 2* 2*3", () => p.type("2*3")],
    ["2×3", () => p.key("Enter")],
    // A letter after a finished entry begins a new one, or goes on with the answer. The browser never has it behind the old entry.
    ["7", () => p.type("7")],
    ["2×3", () => p.key("ArrowUp")],
    ["2×3+ 2×3+1", () => p.type("+1")],
    ["7", () => p.key("Enter").then(() => p.type("7"))],
  ];
  // The key by mouse has the focus elsewhere, and an entry that is finished without looking different is no step.
  const was = [""];
  for (const [entries, work] of deeds) {
    const all = entries.split(" ").map((entry) => entry.replace(/^_$/, "").replaceAll("_", " "));
    await work();
    await p.until({ entry: all.at(-1) });
    was.push(...all);
  }
  assert.deepEqual(await walk(p, undo), was.slice(0, -1).reverse());
  assert.deepEqual(await walk(p, redo), was.slice(1));
  await p.until({ entry: "7", answer: "7" });
  // A letter that comes back is no new one, which would begin a new entry behind a finished one. And a "=" that comes back finishes nothing.
  await p.key("Escape");
  await p.type("2+23");
  await p.until({ entry: "2+23" });
  assert.equal(await undo(p), "2+2");
  await p.soon("keyup", () => p.key("Enter"), "Enter");
  assert.equal(await redo(p), "2+23");
  await p.until({ answer: "25" });
  await p.done();
});

/** What the entry in the browser's own menu does. */
const menu = async (p, command) => (await p.soon("keyup", async () => { await p.strike("rawKeyDown", command, { commands: [command] }); await p.strike("keyUp", command); }, command)).entry;
const caret = (p) => p.run(`[document.querySelector("#entry").selectionStart, document.querySelector("#entry").selectionEnd]`);

for (const [name, work, steps] of [
  ["letters", (p) => p.type("12*3"), ["12*", "12", "1", ""]],
  ["keys of the calculator", async (p) => { for (const key of "12+7") await p.click(p.at(key)); }, ["12+", "12", "1", ""]],
  ["letters and a key of the calculator", async (p) => { await p.type("12"); await p.click(p.at("7")); }, ["12", "1", ""]],
  ["a key of the calculator in the middle", async (p) => { await p.type("1234"); await p.key("ArrowLeft"); await p.key("ArrowLeft"); await p.click(p.at("7")); }, ["1234", "123", "12", "1", ""]],
  ["a finished entry", async (p) => { await p.type("2*3"); await p.key("Enter"); await p.type("78"); }, ["7", "2×3", "2*3", "2*", "2", ""]],
  ["C", async (p) => { await p.type("12"); await p.click(p.at("C")); }, ["12", "1", ""]],
]) {
  check(`the browser's own undo, as in its menu, leads back to the empty entry: ${name}`, async () => {
    const p = await page(), seen = [];
    await work(p);
    await p.soon("keyup", () => p.key("Shift"), "Shift");
    // Until it is grey, or nothing comes of it any more.
    while (await p.run(`document.queryCommandEnabled("undo")`)) {
      const before = (await p.look()).entry, entry = await menu(p, "Undo");
      if (entry === before) break;
      seen.push(entry);
    }
    assert.deepEqual(seen, steps);
    // And the keys lead on again.
    assert.equal(await redo(p), steps.at(-2));
    await p.done();
  });
}

check("into the text field goes only what is not there yet, and the caret is where it was", async () => {
  // Everything a page can do to a text field that others hear of: screen readers, and the keyboard of a phone.
  const p = await page({ before: `window.wrote = []; { const { prototype } = HTMLInputElement, { set, ...value } = Object.getOwnPropertyDescriptor(prototype, "value"), exec = Document.prototype.execCommand;
    Object.defineProperty(prototype, "value", { ...value, set(text) { wrote.push("all: " + text); set.call(this, text); } });
    Document.prototype.execCommand = function (name, shown, text) { const { value, selectionStart, selectionEnd } = document.activeElement; wrote.push(value.slice(selectionStart, selectionEnd) + ">" + text); return exec.call(this, name, shown, text); };
    for (const name of ["focus", "blur"]) { const real = HTMLElement.prototype[name]; HTMLElement.prototype[name] = function (...more) { if (this.id === "entry") wrote.push(name); return real.apply(this, more); }; }
    for (const name of ["select", "setSelectionRange"]) { const real = prototype[name]; prototype[name] = function (...more) { if (document.activeElement !== this) wrote.push(name); return real.apply(this, more); }; } }` });
  /** What was written while this was done. */
  const wrote = async (work) => { await p.run("wrote.length = 0"); await work(); await p.soon("keyup", () => p.key("Shift"), "Shift"); return p.run("wrote"); };
  assert.deepEqual(await wrote(() => p.type("12*34+5")), [], "letters the browser has put there itself");
  assert.deepEqual(await wrote(() => p.click(p.at("7"))), [">7"]);
  assert.deepEqual(await wrote(() => undo(p)), ["7>"]);
  assert.deepEqual(await wrote(() => p.click(p.at("="))), ["*>×"]);
  assert.deepEqual(await caret(p), [7, 7]);
  await p.run(`document.querySelector("#entry").setSelectionRange(2, 2)`);
  assert.deepEqual(await wrote(() => p.click(p.at("0"))), [">0"]);
  await p.until({ entry: "120×34+5" });
  assert.deepEqual(await caret(p), [3, 3]);
  await p.run(`document.querySelector("#entry").setSelectionRange(1, 6)`);
  assert.deepEqual(await wrote(() => p.click(p.at("9"))), ["20×34>9"]);
  assert.deepEqual([(await p.look()).entry, await caret(p)], ["19+5", [2, 2]]);
  // What was selected comes back selected.
  assert.deepEqual([await undo(p), await caret(p)], ["120×34+5", [1, 6]]);
  assert.deepEqual([await redo(p), await caret(p)], ["19+5", [2, 2]]);
  await p.done();
});

check("what the page writes into the text field itself is not taken for something typed, where a browser announces it as such", async () => {
  // WebKit does. Chrome only says so afterwards.
  const p = await page({ before: `{ const real = Document.prototype.execCommand; Document.prototype.execCommand = function (name, shown, data) {
    return document.activeElement.dispatchEvent(new InputEvent("beforeinput", { inputType: "insertText", data, bubbles: true, cancelable: true })) && real.call(this, name, shown, data); }; }` });
  await p.type("2*3");
  await p.key("Enter");
  await p.type("78");
  await p.until({ entry: "78", answer: "78" });
  assert.deepEqual(await walk(p, undo), ["7", "2×3", "2*3", "2*", "2", ""]);
  await p.done();
});

check("a finger on the keys never brings a phone's keyboard: the text field is neither entered nor selected", async () => {
  const p = await page({ touch: true, width: 390, height: 844, before: `window.did = []; for (const name of ["focus", "select", "setSelectionRange"]) { const { prototype } = name === "focus" ? HTMLElement : HTMLInputElement, real = prototype[name]; prototype[name] = function (...more) { if (this.id === "entry") did.push(name); return real.apply(this, more); }; }
    { const real = Document.prototype.execCommand; Document.prototype.execCommand = function (...more) { did.push("execCommand"); return real.apply(this, more); }; }` });
  for (const key of "2+2") await p.tap(p.at(key));
  await p.until({ entry: "2+2", answer: "4" });
  await p.tap(p.at("="));
  await p.tap(p.at("7"));
  await p.until({ entry: "7", answer: "7" });
  assert.deepEqual(await p.run("[did, document.activeElement.id]"), [[], ""]);
  // Somebody has typed on the phone's own keyboard. It goes with the first key, and nothing brings it back.
  await p.run(`document.querySelector("#entry").focus()`);
  await p.put("8");
  await p.until({ entry: "78" });
  await p.run("did.length = 0");
  await p.tap(p.at("9"));
  await p.until({ entry: "789" });
  await p.tap(p.at("C"));
  await p.until({ entry: "", answer: "0" });
  assert.deepEqual(await p.run("[did, document.activeElement.id]"), [[], ""]);
  await p.done();
});

check("undo and redo are where they are on the keyboard, whatever alphabet it writes", async () => {
  const p = await page();
  await p.type("12");
  await p.until({ entry: "12" });
  const press = async (name, code, more) => (await p.soon("keyup", async () => { for (const type of ["rawKeyDown", "keyUp"]) await p.strike(type, name, { code: `Key${code}`, windowsVirtualKeyCode: code.charCodeAt(0), modifiers: 2, ...more }); }, name)).entry;
  for (const [z, y] of [["z", "y"], ["я", "н"], ["ζ", "υ"]]) {
    assert.deepEqual([await press(z, "Z"), await press(z, "Z"), await press(y, "Y"), await press(z.toUpperCase(), "Z", { modifiers: 10 })], ["1", "", "1", "12"], z);
  }
  await p.done();
});

check("a key that is pressed while the focus is elsewhere can be undone as well, there and in the text field", async () => {
  const p = await page();
  await p.type("12*3");
  await p.until({ entry: "12*3" });
  await p.run(`{ const key = document.querySelector(".key"); key.focus(); key.click(); }`);
  await p.until({ entry: "12*37" });
  assert.deepEqual([await undo(p), await redo(p)], ["12*3", "12*37"]);
  await p.run(`document.querySelector("#entry").focus()`);
  await p.type("8");
  await p.until({ entry: "12*378" });
  // With the caret in the middle it is there again when the text field is entered. The key comes before the browser has told of the moved caret.
  await p.run(`{ const key = document.querySelector(".key"); document.querySelector("#entry").setSelectionRange(1, 1); key.focus(); key.click(); }`);
  await p.until({ entry: "172*378" });
  await p.run(`document.querySelector("#entry").focus()`);
  await p.type("5");
  await p.until({ entry: "1752*378" });
  assert.deepEqual([await undo(p), await undo(p)], ["172*378", "12*378"]);
  assert.deepEqual([await walk(p, undo), await walk(p, redo)], [["12*37", "12*3", "12*", "12", "1", ""], ["1", "12", "12*", "12*3", "12*37", "12*378", "172*378", "1752*378"]]);
  await p.until({ answer: "662256" });
  await p.done();
});

/** Writes down what the engine is asked, and when the text field is left. */
const SPY = `window.asked = []; window.left = 0; addEventListener("blur", (e) => { if (e.target.id === "entry") left++; }, true);
  { const real = WebAssembly.instantiate; WebAssembly.instantiate = async (module) => { const { exports } = await real(module), text = new TextDecoder();
    return { exports: { ...exports, eval: (at, long, ...more) => { asked.push(text.decode(new Uint8Array(exports.memory.buffer, at, long))); return exports.eval(at, long, ...more); } } }; }; }`;
/** A "=" that was typed finishes the entry when the test says so, however slow the computer is. */
const STILL = `window.finish = null; { const [set, clear] = [setTimeout, clearTimeout];
  window.setTimeout = (work, wait, ...more) => wait === ${FINISH_MS} ? (window.finish = () => { finish = null; work(); }, -1) : set(work, wait, ...more);
  window.clearTimeout = (id) => { if (id === -1) finish = null; else clear(id); }; }`;
/** What there is now: the text field, what the engine was asked last, and the upper line of the display, as a number that belongs to its points. */
const NOW = `(() => { const field = document.querySelector("#entry"), ink = document.querySelector("#ink"), { width, height } = ink, copy = new OffscreenCanvas(width, height >> 1).getContext("2d", { willReadFrequently: true });
  copy.drawImage(ink, 0, 0); const { data } = copy.getImageData(0, 0, width, height >> 1);
  let points = 0; for (let i = 3; i < data.length; i += 4) points = (points * 31 + data[i]) | 0;
  return { text: field.value, caret: [field.selectionStart, field.selectionEnd], within: document.activeElement === field, asked: asked.at(-1), points, left }; })()`;
/** What the engine makes of a text. A "=" at its end only says that it is finished, and how it is written then changes nothing. */
const reading = (text) => { const entry = new Entry("en"); entry.edit(text, text.length); return engine.eval(entry.question, 20, 2e6).entry.replace(/\s/g, ""); };

for (const [name, before, words, put, after, answer] of [
  ["a word after a finished entry", "2+2⏎", ["s", "si", "sin"], "sin(", "sin(", "4"],
  ["a word after C", "2+2C", ["s", "si", "sin"], "sin(", "sin(", "0"],
  ["a word after an error", "1/0⏎", ["p", "pi"], "pi", "pi", /^3\.14/],
  ["a word after an earlier entry that was fetched", "2+3⏎5⏎↑↑", ["p", "pi"], "pi", "2+3pi", /^11\.4/],
  ["a dead key and a digit after a finished entry", "2+2⏎", ["^"], "^2", "4^2", "16"],
  ["a dead key and a digit that become one sign", "2+2⏎", ["^"], "²", "4²", "16"],
  ["a dead key and a space", "2+2⏎", ["^"], "^", "4^", "4"],
  ["a dead key and a letter it joins with", "2+2⏎", ["^"], "â", "4â", "pardon?"],
  ["a dead key after an error", "1/0⏎", ["^"], "^2", "(1÷0)^2", "no."],
  ["a dead key in the middle of an entry", "2+2", ["^"], "^3", "2+2^3", "10"],
  ["a word that is broken off", "2+2⏎", ["s", "si", ""], null, "", "0"],
  ["a word that is broken off in an entry", "2+2", ["s", ""], null, "2+2", "4"],
  ["a sign that goes on with the answer, and is broken off", "2+2⏎", ["^", ""], null, "4", "4"],
]) {
  check(`composed by a keyboard: ${name}`, async () => {
    const p = await page({ before: SPY }), { left } = await p.run(NOW);
    for (const c of before) await p.key({ "⏎": "Enter", C: "Escape", "↑": "ArrowUp" }[c] ?? c);
    await p.soon("keyup", () => p.key("Shift"), "Shift");
    for (const word of words) {
      await p.soon("beforeinput", () => p.compose(word));
      const { text, caret } = await p.run(NOW);
      assert.ok(text.slice(0, caret[1]).endsWith(word), `${word} was composed, and there is ${text}`);
    }
    if (put !== null) await p.put(put);
    await p.until({ entry: after, answer });
    const now = await p.run(NOW);
    assert.equal(reading(now.asked), reading(after));
    assert.equal(now.left, left, "the text field was left on the way, which would end the word");
    await p.done();
  });
}

check("a key of the calculator ends the word that a keyboard is at work on, which would go on with it otherwise", async () => {
  const p = await page({ before: SPY }), { left } = await p.run(NOW);
  await p.compose("s");
  await p.until({ entry: "s" });
  await p.click(p.at("7"));
  await p.until({ entry: "s7" });
  assert.equal((await p.run(NOW)).left, left + 1);
  assert.equal(await p.run("document.activeElement.id"), "entry", "and the text field has the focus again");
  await p.compose("+");
  await p.put("+2");
  await p.until({ entry: "s7+2" });
  // It does so as well when it changes nothing but that the entry is finished.
  await p.key("Escape");
  await p.type("2+");
  await p.compose("3");
  await p.until({ entry: "2+3", answer: "5" });
  await p.soon("pointerup", () => p.click(p.at("=")));
  assert.equal((await p.run(NOW)).left, left + 2);
  await p.compose("+");
  await p.put("+1");
  await p.until({ entry: "5+1", answer: "6" });
  // A word that has begun and has no letter yet cannot be put in twice, and goes on.
  await p.soon("pointerup", () => p.click(p.at("=")));
  await p.run(`{ const entry = document.querySelector("#entry"); entry.dispatchEvent(new CompositionEvent("compositionstart")); entry.dispatchEvent(new FocusEvent("focusin", { bubbles: true })); }`);
  assert.equal((await p.run(NOW)).left, left + 2);
  await p.done();
});

/** Composes as WebKit does it, which has the word selected meanwhile, and takes it away before it puts in what became of it. Gives the field after each step, with its selection. */
const AS_WEBKIT = `(async (word, put) => {
  const field = document.querySelector("#entry"), seen = [], send = (type, data) => field.dispatchEvent(new CompositionEvent(type, { data, bubbles: true }));
  // Chrome leaves out the names it does not know.
  const event = (type, inputType, more) => Object.defineProperty(new InputEvent(type, { ...more, bubbles: true }), "inputType", { value: inputType });
  const change = (inputType, data, cancelable, from, to, mode) => {
    if (!field.dispatchEvent(event("beforeinput", inputType, { data, cancelable }))) return;
    field.setRangeText(data ?? "", from(), to(), mode);
    field.dispatchEvent(event("input", inputType, { data }));
  };
  const rest = async () => { await new Promise((done) => setTimeout(done)); seen.push([field.value, field.selectionStart, field.selectionEnd].join()); }, start = () => field.selectionStart, end = () => field.selectionEnd;
  // What was selected goes before the word begins.
  if (start() < end()) change("deleteByComposition", null, true, start, end, "end");
  send("compositionstart", ""); send("compositionupdate", word);
  change("insertCompositionText", word, false, start, end, "select");
  await rest();
  change("deleteCompositionText", null, false, () => end() - word.length, end, "end");
  await Promise.resolve();
  change("insertFromComposition", put, true, start, end, "end");
  send("compositionend", put);
  await rest();
  return seen;
})`;
check("composed as WebKit does it: the word stays selected as long as it is composed, and what is between is no step", async () => {
  const p = await page();
  await p.type("2");
  await p.until({ entry: "2" });
  assert.deepEqual(await p.run(`${AS_WEBKIT}("^", "^2")`), ["2^,1,2", "2^2,3,3"]);
  assert.deepEqual(await walk(p, undo), ["2^", "2", ""]);
  await p.type("2+2");
  await p.until({ entry: "2+2" });
  await p.soon("keyup", () => p.key("Enter"), "Enter");
  assert.deepEqual(await p.run(`${AS_WEBKIT}("^", "^2")`), ["4^,1,2", "4^2,3,3"]);
  assert.deepEqual(await walk(p, undo), ["4^", "2+2", "2+", "2", ""]);
  // In the place of what was selected.
  await p.type("6392");
  await p.until({ entry: "6392" });
  await p.run(`document.querySelector("#entry").setSelectionRange(1, 3)`);
  await p.soon("keyup", () => p.key("Shift"), "Shift");
  assert.deepEqual(await p.run(`${AS_WEBKIT}("s", "sin")`), ["6s2,1,2", "6sin2,4,4"]);
  assert.deepEqual([await undo(p), await undo(p), await caret(p)], ["6s2", "6392", [1, 3]]);
  await p.done();
});

check("a suggestion takes the place of a whole word, also in a finished entry", async () => {
  const p = await page({ before: SPY }), field = `document.querySelector("#entry")`;
  const starts = async () => { await p.key("Escape"); await p.type("2pi"); await p.until({ entry: "2pi" }); await p.key("Enter"); await p.until({ entry: "2 π" }); await p.type("2*pi"); await p.until({ entry: "2*pi" }); };
  // By a keyboard that composes, one that puts it over a selection, and one that only tells of it.
  for (const way of [
    async () => { await p.compose("pie", { replacementStart: 2, replacementEnd: 4 }); await p.put("pie"); },
    async () => { await p.run(`${field}.setSelectionRange(2, 4)`); await p.put("pie"); },
    () => p.run(`{ const field = ${field}; field.setRangeText("pie", 2, 4, "end"); field.dispatchEvent(new InputEvent("input", { inputType: "insertReplacementText", data: "pie", bubbles: true })); }`),
  ]) {
    await starts();
    await way();
    await p.until({ entry: "2*pie" });
    assert.equal((await p.run(NOW)).asked, "2*pie");
  }
  // Finished, and with nothing to tell the two apart but how it comes in.
  await p.key("Escape");
  await p.type("2e");
  await p.key("Enter");
  await p.until({ entry: "2 e" });
  await p.run(`{ const field = ${field}; field.setRangeText("exp", 2, 3, "end"); field.dispatchEvent(new InputEvent("input", { inputType: "insertReplacementText", data: "exp", bubbles: true })); }`);
  await p.until({ entry: "2 exp" });
  await p.done();
});

for (let seed = 1; seed <= ROWS; seed++) {
  check(`whatever is done, text field, display and engine have the same text, and undo gives exactly what was there before: row ${seed}`, async () => {
    const p = await page({ before: SPY + STILL }), did = [], drawn = new Map();
    /** What was there, a step at a time with its caret, and which of these it is now. */
    let was = [], at = -1;
    let state = seed * 7919;
    const random = (n) => { state = (state * 1103515245 + 12345) % 2 ** 31; return Math.floor(state / 2 ** 31 * n); }, one = (list) => list[random(list.length)];
    /** The word that the keyboard is at work on, and what stands before and behind it. */
    let word = "", around = null;
    let now;
    /** Waits until the page has dealt with everything, and looks. A key without a meaning goes behind the others: when the page has heard of that, it has heard of all before. */
    const rest = async () => { await p.soon("keyup", () => p.key("Shift"), "Shift"); now = await p.run(NOW); };
    /** What does several things comes to rest between them, so that everything that was there is known. */
    const and = async (work) => {
      await work;
      await rest();
      if (now.text !== was[at]?.text) was = [...was.slice(0, ++at), null];
      // Without the focus the text field does not know where the caret is.
      was[at] = { text: now.text, caret: now.within ? now.caret : null };
    };
    await and();
    /** Goes a step back or on, which has to give exactly what was there, and finishes nothing. */
    const go = async (by, work) => {
      await work;
      await rest();
      const from = at;
      at = Math.min(Math.max(at + by, 0), was.length - 1);
      const row = `${did.slice(-9).join(", ")}: there is ${JSON.stringify(now.text)}`;
      assert.deepEqual({ text: now.text, caret: was[at].caret && now.caret }, was[at], `${row}, and that is not the step ${by < 0 ? "before" : "after"}`);
      if (at !== from) assert.equal(await p.run("!!finish"), false, `${row}, and a = that has come back will finish it`);
    };
    const put = async (text) => { await p.put(text); word = ""; around = null; };
    const compose = async (letters) => {
      const first = !around;
      word = letters;
      await and(p.compose(word));
      const head = now.text.slice(0, now.caret[1] - word.length), tail = now.text.slice(now.caret[1]);
      if (first) around = [head, tail];
      assert.deepEqual([head + word + tail, head, tail], [now.text, ...around], `${did.join(" ")}, and ${word} is composed`);
      if (!word) around = null;
    };
    const DEEDS = {
      type: async () => { const key = one([..."0123456789+-*/^()"]); await p.key(key); return key; },
      mouse: async () => { const key = one([..."789÷456×−123+0."]); await p.click(p.at(key)); word = ""; around = null; return key; },
      // It is one step, and what the key typed first is none.
      held: async () => { const key = one([..."789456×−123+0."]); await p.mouse("mousePressed", p.at(key)); await pause(HOLD_MS + 60); await p.mouse("mouseReleased", p.at(key)); word = ""; around = null; return key; },
      "=": async () => { await and(p.key("=")); if (!random(3)) await p.run("finish?.()"); },
      "= by mouse": async () => { await p.click(p.at("=")); word = ""; around = null; },
      C: async () => { await p.click(p.at("C")); word = ""; around = null; },
      Enter: () => p.key("Enter"), Backspace: () => p.key("Backspace"), ArrowUp: () => p.key("ArrowUp"), ArrowDown: () => p.key("ArrowDown"), ArrowLeft: () => p.key("ArrowLeft"),
      select: async () => { const [a, b] = [random(now.text.length + 1), random(now.text.length + 1)].sort((x, y) => x - y); await p.run(`document.querySelector("#entry").setSelectionRange(${a}, ${b})`); return `${a}-${b}`; },
      paste: async () => { const text = one(["34\n", "7\n8", "+2\t", "9"]); await p.put(text); return JSON.stringify(text); },
      away: async () => { await p.run(`document.activeElement.blur()`); if (random(2)) await and(p.key(one([..."12+"]))); if (random(2)) await and(p.click(p.at("4"))); await p.run(`document.querySelector("#entry").focus()`); },
      composed: async () => { await compose(word + one([..."sinpe"])); return word; },
      "dead ^": async () => { await compose("^"); const text = one(["^2", "²", "^", "â", ""]); if (text) await put(text); else await compose(""); return text || "broken off"; },
      "broken off": async () => { if (word) await compose(""); },
      undo: () => go(-1, undo(p)), redo: () => go(1, redo(p)), "the browser's undo": () => go(-1, menu(p, "Undo")),
      "undo, something new, redo": async () => { await go(-1, undo(p)); await go(-1, undo(p)); await and(p.key(one([..."123+"]))); await go(1, redo(p)); },
      "= that comes back": async () => { await and(p.key("=")); await and(p.key(one([..."123"]))); await go(-1, undo(p)); },
    };
    // Those that a keyboard at work on a word does not come between.
    const quiet = ["composed", "broken off", "mouse", "held", "= by mouse", "C"], often = ["type", "type", "type", "mouse", "Enter", "composed", "composed", "dead ^", "undo", "undo", "redo", "the browser's undo", "undo, something new, redo", "= that comes back"];
    for (let i = 0; i < 90; i++) {
      const name = random(2) ? one(often) : one(Object.keys(DEEDS));
      if (word && !quiet.includes(name)) { await and(put(word)); did.push("put in"); }
      did.push(name);
      const more = await DEEDS[name]();
      if (typeof more === "string") did[did.length - 1] += ` ${more}`;
      await and();
      if (name === "type") assert.equal(now.text[now.caret[1] - 1], more, `${did.slice(-9).join(", ")}: there is ${JSON.stringify(now.text)}`);
      const row = `${did.slice(-9).join(", ")}: there is ${JSON.stringify(now.text)}`;
      assert.equal(reading(now.asked ?? ""), reading(now.text), `${row}, and the engine was asked ${now.asked}`);
      const place = `${now.text}|${now.caret}`, points = drawn.get(place);
      // A long entry can be shown from different letters on, and what a picture lies over is not drawn.
      if (now.text.length < 14 && !card) { assert.ok(points === undefined || points === now.points, `${row}, and the display shows something else`); drawn.set(place, now.points); }
    }
    await p.done();
  });
}

check("earlier entries come back", async () => {
  const p = await page();
  await p.type("6*7");
  await p.key("Enter");
  await p.key("Escape");
  await p.type("9");
  await p.key("ArrowUp");
  await p.until({ entry: /^6[*×]7$/, answer: "42" });
  await p.key("ArrowDown");
  await p.until({ entry: "9", answer: "9" });
  await p.done();
});

check("a link opens with its answer", async () => {
  const p = await page({ link: "2^1000" });
  await p.until({ entry: "2^1000", answer: "1071508607…" });
  await p.run(`location.hash = "#20!"`);
  await p.until({ entry: "20!", answer: /^2432902008/ });
  // Another link, in the moment in which a busy page is about to write what was typed into the address and has not yet been told of the link.
  const typed = await p.run(`{ const { port1, port2 } = new MessageChannel(); port1.onmessage = () => { location.hash = "#7^2"; }; port2.postMessage(0);
    document.execCommand("insertText", false, "+1");
    for (const end = performance.now() + 600; performance.now() < end;); document.querySelector("#entry").value; }`);
  assert.equal(typed, "20!+1");
  await p.until({ entry: "7^2", answer: "49", hash: "7^2" });
  await p.down();
  await p.done();
  // And back to where nothing was.
  const from = await page();
  await from.run(`location.hash = "#20!"`);
  await from.until({ entry: "20!", answer: /^2432902008/ });
  await from.run("history.back()");
  await from.until({ entry: "", answer: "0", hash: "" });
  await from.done();
});

check("markup is only text, in a link and in what is pasted", async () => {
  const markup = `<img src=x onerror="hurt=1">`, before = "window.hurt = 0;", p = await page({ link: markup, before });
  const hurt = () => p.run(`[hurt, document.querySelectorAll("img, [onerror]").length]`);
  await p.until({ entry: markup, answer: "pardon?" });
  await p.key("Enter");
  assert.deepEqual(await hurt(), [0, 0]);
  await p.key("Escape");
  await p.send("Input.insertText", { text: markup });
  await p.until({ entry: markup, answer: "pardon?" });
  await p.key("Escape");
  await p.run(`{ document.activeElement.blur(); const clipboardData = new DataTransfer(); clipboardData.setData("text/plain", ${JSON.stringify(markup)}); clipboardData.setData("text/html", ${JSON.stringify(markup)});
    document.body.dispatchEvent(new ClipboardEvent("paste", { clipboardData, bubbles: true, cancelable: true })); }`);
  await p.until({ entry: markup, answer: "pardon?" });
  await p.run(`(async () => { while (!document.querySelector("[role=status]").textContent) await new Promise((done) => { setTimeout(done, 10); }); })()`);
  assert.deepEqual(await hurt(), [0, 0]);
  // This is what would be seen if it were more than text. The page's own rules stop the script even then.
  await p.run(`document.body.insertAdjacentHTML("beforeend", ${JSON.stringify(markup)})`);
  assert.deepEqual(await hurt(), [0, 1]);
  await pause(100);
  p.errors.splice(0);
  await p.done();
});

for (const [file, entry, answer] of [["calc.wasm", "6×7", "42"], ["worker.js", "5+√(40002!)+√(40003!)", /^\d{10}…$/]]) {
  check(`without ${file} it says so, and with the next entry it is fetched again`, async () => {
    let missing = true;
    const p = await page({ from: await serve(face, (name) => missing && name === `/${file}`) }), types = (text) => p.send("Input.insertText", { text });
    await types(entry);
    await p.until({ entry, answer: "not offline." });
    missing = false;
    await p.key("Escape");
    await types(entry);
    await p.until({ entry, answer });
    assert.ok(p.errors.splice(0).every(missed(file)));
    await p.done();
  });
}

check("the exact form, and back", async () => {
  const p = await page({ link: "1/3+1/6*√(2)" });
  const { answer } = await p.until({ answer: /^0\.569/ });
  await p.click(p.answer);
  await p.until({ answer: /√/ });
  await p.click(p.answer);
  await p.until({ answer });
  await p.done();
});

/** What a screen reader finds on a page. */
const told = async (p) => (await p.send("Accessibility.getFullAXTree")).nodes.filter(({ ignored, role }) => !ignored && !/^(generic|none|StaticText|InlineTextBox)$/.test(role.value)).map(({ role, name }) => `${role.value} ${name?.value}`);

for (const [languages, title, entry, mark, signs] of [["en-GB,en", "Calculator", "Entry", "decimal point", ["divided by", "clear", "times", "minus", "plus", "equals"]],
  ["hu-HU,hu", "Számológép", "Művelet", "tizedesvessző", ["osztva", "törlés", "szorozva", "mínusz", "plusz", "egyenlő"]]]) {
  check(`a screen reader finds everything by its name on a page in ${languages}`, async () => {
    const p = await page({ languages, link: "128*7" }), [divided, clear, times, minus, plus, equals] = signs;
    await p.run(`(async () => { while (!document.querySelector("[role=status]")) await new Promise((done) => { setTimeout(done, 10); }); })()`);
    assert.deepEqual(await told(p), [`RootWebArea ${title}`, `main ${title}`, "status ", `textbox ${entry}`, "button 896", ...["7", "8", "9", divided, clear, "4", "5", "6", times, minus, "1", "2", "3", plus, equals, "0", mark].map((name) => `button ${name}`)]);
    await p.done();
  });
}

check("a screen reader is told of every answer once", async () => {
  const p = await page();
  /** Does something, and gives what was said until nothing more came for longer than an entry takes to rest. */
  const heard = async (work) => {
    await work();
    for (let before = -1, end = Date.now() + WAIT; Date.now() < end; await pause(1000)) { const now = await p.run("said.length"); if (now === before) break; before = now; }
    return p.run("said.splice(0)");
  };
  await p.until({ entry: "" });
  await p.run(`(async () => { let line; while (!(line = document.querySelector("[role=status]"))) await new Promise((done) => { setTimeout(done, 10); });
    window.said = []; new MutationObserver(() => { if (line.textContent) said.push(line.textContent); }).observe(line, { childList: true, characterData: true, subtree: true }); })()`);
  assert.deepEqual(await heard(() => p.type("128*7")), ["896"], "after a rest");
  assert.deepEqual(await heard(() => p.key("Enter")), [], "it has been said already");
  assert.deepEqual(await heard(async () => { await p.type("1/3"); await p.key("Enter"); }), [`0.${"3".repeat(19)} and so on`], "after =");
  assert.deepEqual(await heard(() => p.click(p.answer)), ["1/3"], "the exact form");
  assert.deepEqual(await heard(async () => { await p.key("Escape"); await p.type("4"); await p.key("Enter"); }), ["4"]);
  assert.deepEqual(await heard(async () => { await p.key("Escape"); await p.type("2+2"); await p.key("Enter"); }), ["4"], "the same answer to something else");
  assert.deepEqual(await heard(async () => { await p.key("Escape"); await p.type("1/0"); }), ["no."]);
  await p.done();
});

for (const [lacks, before] of [["vector instructions", "WebAssembly.validate = () => false"], ["container units", "CSS.supports = () => false"], ["WebAssembly", "delete window.WebAssembly"]]) {
  check(`a browser without ${lacks} is told that it is too old`, async () => {
    for (const [width, height, touch, languages, says] of [[1280, 720, false, "en-GB,en", "This calculator needs a newer browser."], [390, 844, true, "de,hu,en", "Ehhez a számológéphez újabb böngésző kell."]]) {
      const tab = await browser.tab({ width, height, touch, languages, before: `${before}; window.made = 0; for (const name of ["instantiate", "compile"]) if (window.WebAssembly) WebAssembly[name] = () => { window.made++; };` });
      await tab.open(url);
      const { display } = places(width, height, 0), [text, made, left, top, right, bottom] = await tab.run(`(() => {
        const line = document.querySelector("#old"), words = document.createRange(); words.selectNodeContents(line);
        const { left, top, right, bottom } = words.getBoundingClientRect(); return [line.textContent, made, left, top, right, bottom]; })()`);
      assert.deepEqual([text, made], [says, 0]);
      assert.ok(left > display.x && top > display.y && right < display.x + display.width && bottom < display.y + display.height, `the words lie at ${[left, top, right, bottom]}, and the display at ${Object.values(display)}`);
      assert.deepEqual(tab.errors, []);
      await tab.close();
    }
  });
}

check("words come only when the entry has rested", async () => {
  const p = await page();
  await p.type("8");
  await p.until({ answer: "8" });
  await p.run(`{ window.said = []; new MutationObserver(() => said.push([performance.now() - since, document.querySelector("#answer").textContent])).observe(document.querySelector("#answer"), { childList: true, characterData: true, subtree: true });
    addEventListener("keydown", () => { window.since = performance.now(); }, true); }`);
  await p.type("/0");
  await p.until({ answer: "no." });
  const said = await p.run("said");
  assert.deepEqual(said.map(([, text]) => text), ["no."]);
  assert.ok(said[0][0] >= REST_MS, `the word came after ${said[0][0]} ms`);
  await p.done();
});

check("= over an answer that is late", async () => {
  const p = await page();
  await p.type("41+1");
  await p.until({ answer: "42" });
  await p.click(p.line);
  await p.click(p.line, { clickCount: 2 });
  // Both in one go, or the answer could be there before the key. It takes a second or two, so that the entry stands alone on the tape until then.
  const entry = "√(200000!)+√(200001!)", now = await p.run(`(async () => {
    document.execCommand("insertText", false, ${JSON.stringify(entry)});
    document.activeElement.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true, cancelable: true }));
    await new Promise((done) => { setTimeout(done); });
    return [document.querySelector("#entry").value, document.querySelector("#answer").textContent];
  })()`);
  assert.deepEqual(now, [entry, "42"], "the older answer is still there, and the entry has not become it");
  await p.rows(1);
  await p.until({ entry, answer: "5341518518…" });
  await p.rows(9);
  await p.done();
});

check("a heavy sum is overtaken by a light one", async () => {
  const p = await page(), began = Date.now();
  // How long one like it takes when it is left alone, on this computer and just now.
  await p.send("Input.insertText", { text: "5+√(40002!)+√(40003!)" });
  await p.until({ answer: /^\d{10}…$/ });
  const long = Date.now() - began;
  await p.key("Escape");
  await p.type("5");
  await p.until({ entry: "5", answer: "5" });
  const now = await p.soon("input", () => p.send("Input.insertText", { text: "+√(40000!)+√(40001!)" }));
  assert.deepEqual([now.entry, now.answer], ["5+√(40000!)+√(40001!)", "5"], "it is no heavy sum any more");
  await p.key("Escape");
  await p.type("1+1");
  await p.until({ entry: "1+1", answer: "2" });
  // It does not come back either: it would be ready by now.
  await pause(1.5 * long);
  assert.equal((await p.look()).answer, "2");
  await p.done();
});

/** Draws a hundred thousand digits along, and gives the longest the page stood still for it, in milliseconds. */
async function drawn() {
  const p = await page({ link: "√2" }), places = 100_000;
  const long = BigInt(places + 5100), square = 2n * 10n ** (2n * long);
  let root = 14142135623730952n * 10n ** (long - 16n);  // Newton's way, from above
  for (let next = root; (next = (root + square / root) >> 1n) < root;) root = next;
  const digits = String(root), cell = ANSWER.width * p.unit, [x, y] = p.answer;
  await p.until({ answer: "1.4142135623…" });
  await p.run(`{ window.longest = 0; let last = performance.now(); const tick = () => { const now = performance.now(); longest = Math.max(longest, now - last); last = now; setTimeout(tick); }; tick(); }`);
  // It stops where digits are missing for the moment, and goes on when they are there.
  for (let at = 0, end = Date.now() + WAIT; at < places;) {
    assert.ok(Date.now() < end, `only ${at} digits have come`);
    await p.send("Input.dispatchMouseEvent", { type: "mouseWheel", x, y, deltaX: 5000 * cell, deltaY: 0 });
    const { answer } = await p.until({ answer: /^…\d{10}…$/ }), now = digits.indexOf(answer.slice(1, 11), at);
    assert.ok(now >= at, `${answer} does not come after place ${at}`);
    at = now;
  }
  const longest = await p.run("longest");
  await p.key("Escape");
  await p.type("2+2");
  await p.until({ entry: "2+2", answer: "4" });
  await p.done();
  return longest;
}

check("a hundred thousand digits of √2, and the page goes on answering", async () => {
  // On a busy machine the page also stands still while others have the processor. That is by chance, and what it does itself comes every time.
  const pauses = [];
  do pauses.push(Math.round(await drawn() / slower())); while (pauses.at(-1) >= 200 && pauses.length < 3);
  assert.ok(pauses.at(-1) < 200, `the page stood still for ${pauses.join(", ")} ms`);
  if (process.env.TIMES) console.log(`the longest the page stood still: ${pauses.join(", ")} ms`);
});

check("nothing runs while nobody does anything", async () => {
  const p = await page({ before: `window.runs = 0; for (const name of ["requestAnimationFrame", "setTimeout"]) { const real = window[name]; window[name] = (...all) => { window.runs++; return real(...all); }; }` });
  await p.type("12*12");
  await p.until({ answer: "144" });
  assert.ok(await p.run("runs") > 0);
  // Before the picture is there the page may rest as well, and that is not the rest that is meant.
  if (card) for (const end = Date.now() + WAIT; !await p.run(`!!document.querySelector("#picture.seen")`); await pause(30)) assert.ok(Date.now() < end, "the picture did not come");
  // The whole picture takes its time to come, and the leaves in it a while to hang still again.
  let before = -1;
  for (const end = Date.now() + WAIT; Date.now() < end; await pause(1000)) { const now = await p.run("runs"); if (now === before) break; before = now; }
  assert.equal(await p.run("runs"), before, "something still runs");
  await p.done();
});

/** What a part of the page looks like: light and dark, or its colour. */
const photo = async (p, { x, y, width, height }) => browser.pixels(await p.photo({ x: Math.round(x), y: Math.round(y), width: Math.round(width), height: Math.round(height) }));
const greys = ({ data }) => Array.from({ length: data.length / 4 }, (_, i) => data[4 * i] + data[4 * i + 1] + data[4 * i + 2]);
const mean = (list) => list.reduce((sum, v) => sum + v, 0) / list.length;
const alike = (one, other) => {
  const a = greys(one), b = greys(other), ma = mean(a), mb = mean(b);
  const dot = (f, mf, g, mg) => f.reduce((sum, v, i) => sum + (v - mf) * (g[i] - mg), 0);
  return dot(a, ma, b, mb) / Math.sqrt(dot(a, ma, a, ma) * dot(b, mb, b, mb));
};
const colour = ({ data }) => [0, 1, 2].map((c) => mean(Array.from({ length: data.length / 4 }, (_, i) => data[4 * i + c])));
/** A photograph of the whole window as a thing to walk over: the colour at a place in units of the sheet, and from there, one way, how far it is to something. */
const walker = ({ data, width }, { unit, left, top }) => {
  const at = (x, y) => {
    const [a, b] = laid(x - SHEET.width / 2, SHEET.height / 2 - y), px = left + (a + SHEET.width / 2) * unit - 0.5, py = top + (SHEET.height / 2 - b) * unit - 0.5, i = Math.floor(px), j = Math.floor(py);
    return [0, 1, 2].map((c) => [[i, j], [i + 1, j], [i, j + 1], [i + 1, j + 1]].reduce((sum, [u, v]) => sum + data[(v * width + u) * 4 + c] * (1 - Math.abs(px - u)) * (1 - Math.abs(py - v)), 0));
  };
  /** How much the light changes over a little more than a unit. */
  const step = (x, y, dx, dy) => { const a = at(x - 0.6 * dx, y - 0.6 * dy), b = at(x + 0.6 * dx, y + 0.6 * dy); return Math.max(...a.map((v, c) => Math.abs(Math.log((v + 6) / (b[c] + 6))))); };
  return {
    at,
    /** To where it changes the most: the streaks of the wood are steps as well, but smaller ones. */
    toStep: ([x, y], [dx, dy], longest) => every(0, longest, 0.1).map((v) => [v, step(x + dx * v, y + dy * v, dx, dy)]).reduce((best, one) => (one[1] > best[1] ? one : best))[0],
    /** To where it gets darker the most. */
    toDark([x, y], [dx, dy], longest) {
      const fall = (v) => { const light = (k) => Math.max(...at(x + dx * (v + k), y + dy * (v + k))) + 6; return light(-0.6) / light(0.6); };
      return every(0, longest, 0.1).reduce((best, v) => (fall(v) > fall(best) ? v : best), 0);
    },
  };
};
const median = (list) => list.toSorted((a, b) => a - b)[Math.floor(list.length / 2)], every = (from, to, by) => Array.from({ length: Math.floor((to - from) / by) + 1 }, (_, i) => from + i * by);
/** The outline of the case and of its keys on such a photograph, in units: the middle of many ways in from outside. In the morning every side of the case ends in a hard step. */
const outline = ({ toStep, toDark }) => {
  const { width: w, height: h } = SHEET, d = Math.SQRT1_2, along = (points, way, longest) => median(points.map((p) => toStep(p, way, longest))), corner = (x, y, dx, dy) => along(every(-2, 2, 0.5).map((k) => [x + k * dy, y - k * dx]), [dx, dy], 30);
  const out = {
    "the left of the case": 18 - along(every(60, h - 28, 20).map((y) => [-18, y]), [1, 0], 25), "the right of the case": 18 - along(every(60, h - 28, 20).map((y) => [w + 18, y]), [-1, 0], 25),
    "the back of the case": 10 - along([24, 25, 26, w - 26, w - 25, w - 24].map((x) => [x, -10]), [0, 1], 20), "the front of the case": 23 - along(every(40, w - 40, 20).map((x) => [x, h + 23]), [0, -1], 25),
    "its left corner in front": -corner(-9, h + 14.3, d, -d), "its right corner in front": -corner(w + 9, h + 14.3, -d, -d), "its left corner at the back": -corner(-9, -2.1, d, d), "its right corner at the back": -corner(w + 9, -2.1, -d, d),
  };
  for (const key of PLACES) {
    const { x, y, width, height } = keyRect(key), side = (p, way) => 4 - median([0.3, 0.5, 0.7].map((k) => toDark(p(k), way, 4)));
    out[`the left of the key ${key}`] = side((k) => [x - 4, y + k * height], [1, 0]); out[`the right of the key ${key}`] = side((k) => [x + width + 4, y + k * height], [-1, 0]);
    out[`the back of the key ${key}`] = side((k) => [x + k * width, y - 4], [0, 1]); out[`the front of the key ${key}`] = side((k) => [x + k * width, y + height + 4], [0, -1]);
  }
  return out;
};
/** How much light is left on the boards right beside the case, of what they have a finger's breadth further out: to the left, where the sun gets to them, and to the right and in front, in the shadow. */
const foot = ({ at }) => {
  const { width: w, height: h } = SHEET, light = (p) => Math.max(...at(...p)) ** 2.2, left = (points, out) => median(points.map((p) => light(out(p, 7.5)) / light(out(p, 16)))), rows = every(60, h - 60, 12), columns = every(40, w - 40, 12);
  return { "on the left": left(rows, (y, out) => [-out, y]), "on the right": left(rows, (y, out) => [w + out, y]), "in front": left(columns, (x, out) => [x, h + 5.3 + out]) };
};
/** Where lid and tub meet, on the two walls in the shadow: the darkest and the brightest of it, against the wall above. */
const seam = ({ at }) => {
  const { width: w, height: h } = SHEET, light = (points, out) => median(points.map((p) => Math.max(...at(...out(p))) ** 2.2));
  const across = (points, out, from, to) => { const wall = light(points, (p) => out(p, from - 1.5)), all = every(from, to, 0.25).map((v) => light(points, (p) => out(p, v)) / wall); return [Math.min(...all), Math.max(...all)]; };
  return { "on the right": across(every(120, h - 110, 4), (y, v) => [w + v, y], 2, 3.75), "in front": across(every(60, w - 60, 4), (x, v) => [x, h + v], 4, 6.5) };
};
/** Where the middle of every printed line is, in pixels from the top of such a photograph of the tape: how much of each row is a good deal darker than its own paper, which a fold is not. */
const lines = ({ data, width }) => {
  const height = data.length / 4 / width, ink = every(0, height - 1, 1).map((y) => { const row = every(0, width - 1, 1).map((x) => data[(y * width + x) * 4 + 1]), paper = row.toSorted((a, b) => a - b)[Math.floor(width * 0.8)]; return mean(row.map((v) => Math.max(0, 1 - v / paper - 0.15))); });
  const out = [], most = Math.max(...ink);
  for (let from = 0; from < height; from++) if (ink[from] > most * 0.15) {
    let to = from; while (ink[to] > most * 0.15) to++;
    const all = every(Math.max(from - 1, 0), Math.min(to, height - 1), 1); out.push(all.reduce((sum, y) => sum + y * ink[y], 0) / all.reduce((sum, y) => sum + ink[y], 0)); from = to;
  }
  return out;
};
/** The part of the paper where two printed lines and an empty one end. */
const newest = (width, height) => { const { x, y, width: wide, height: high } = places(width, height, 3).tape; return { x: x + wide * 0.4, y: Math.max(y, 0), width: wide * 0.55, height: high + Math.min(y, 0) - 1 }; };
/** Where the two printed lines are, in pixels of the page from the top of that part, once the paper lies still. */
const atRest = async (p, part) => {
  let now = [], before;
  for (const end = Date.now() + WAIT; now.length !== 2 || `${now}` !== `${before}`; await pause(200)) {
    assert.ok(Date.now() < end, `${now.length} printed lines are found on the paper`);
    const picture = await photo(p, part); before = now; now = lines(picture).map((v) => v * part.width / picture.width);
  }
  return now;
};
/** Where the last four digits of an answer are. */
const digits = ({ seen: { display: { x, y, width, height } } }) => ({ x: x + width * 0.55, y: y + height * 0.48, width: width * 0.4, height: height * 0.38 });
const inside = ({ x, y, width, height }, by) => ({ x: x + by, y: y + by, width: width - 2 * by, height: height - 2 * by });

if (!card) {
  check("the points of a division sign are seen on the plain paper", async () => {
    const [divided, less] = await Promise.all(["÷", "−"].map(async (sign) => {
      const p = await page(), part = newest(1280, 720), { x, width } = places(1280, 720, 3).tape;
      await p.put(`8888888${`${sign}1`.repeat(9)}`);
      await p.key("Enter");
      await p.rows(3);
      const [first] = await atRest(p, part), line = await photo(p, { x, y: Math.round(part.y + first) - 6, width, height: 13 });
      await p.done();
      return line;
    }));
    const points = signs(less.data, divided.data, divided.width, 1).map(({ contrast }) => contrast);
    assert.equal(points.length, 18, "two of each sign");
    assert.ok(Math.min(...points) >= LEAST, `the faintest has a contrast of ${Math.min(...points).toFixed(2)}`);
  });

  check("nothing is fetched twice", async () => {
  const asked = [], from = await serve(face, (name) => { asked.push(name); return false; }), p = await page({ from, link: "√2" });
  for (const end = Date.now() + WAIT; !asked.includes("/later.js"); await pause(30)) assert.ok(Date.now() < end, "the rest was not fetched");
  await pause(300);
  assert.ok(asked.includes("/calc.wasm"));
  assert.deepEqual(asked.filter((name, i) => asked.indexOf(name) !== i), []);
  await p.done();
});

check("without a card nobody waits for the picture", async () => {
    const asked = [], p = await page({ before: UNKEPT, from: await serve(face, (name) => { asked.push(name); return false; }) });
    await pause(1500);
    assert.ok(asked.includes("/main.js") && asked.includes("/later.js"));
    assert.ok(!asked.some((name) => name.includes("picture")), `${asked}`);
    await p.done();
  });

  // The real photographs are taken with a card. These have the same names and places but only colours, which tell what of which is seen.
  const RED = [255, 0, 0], GREEN = [0, 200, 0], BLUE = [0, 0, 255], LIGHT = [250, 240, 120], ground = (hour) => [60 + 15 * HOURS.indexOf(hour), 180, 200];
  /** In the place of the picture, for a browser that is made to believe in a card: it shows nothing, and fails when it is told to. */
  const PICTURE = `let frames = 0; export const brow = () => [0, 0, 0]; export async function open(canvas, { failed }) { window.fail = failed;
    return { show() {}, resize() {}, listen() {}, stop() {}, stats: () => ({ frames: frames++ }) }; }`;
  const CARD = `{ const { getContext } = HTMLCanvasElement.prototype; HTMLCanvasElement.prototype.getContext = function (kind, ...how) {
    return kind === "webgl2" ? { getExtension: () => null, getParameter: () => "a graphics card" } : getContext.call(this, kind, ...how); }; }`;
  let made;
  const sample = () => (made ??= (async () => {
    const shots = {}, lab = await browser.tab(), paint = async (name, { width, height }, colours) => {
      const text = await lab.run(`(() => { const sheet = document.createElement("canvas"), pen = sheet.getContext("2d"); [sheet.width, sheet.height] = [${Math.round(width)}, ${Math.round(height)}];
        for (const [colour, ...place] of ${JSON.stringify(colours)}) { pen.fillStyle = \`rgb(\${colour})\`; pen.fillRect(...place); } return sheet.toDataURL().split(",")[1]; })()`);
      shots[`${name}.avif`] = Buffer.from(text, "base64");
    };
    for (const hour of [9.6, 23]) for (const shot of Object.keys(SHOTS)) {
      await paint(named(shot, hour, false), SHOTS[shot], [[ground(hour), 0, 0, 9999, 9999]]);
      const column = COMMA.x - HELD.x;
      await paint(named(shot, hour, true), HELD, [[RED, 0, 0, column, 9999], [GREEN, column, COMMA.up - HELD.y, 99, 90], [BLUE, column, COMMA.held - HELD.y, 99, 90], [LIGHT, ROLL.x - HELD.x, ROLL.y - HELD.y, 99, 999]]);
    }
    await lab.close();
    return rebuilt((folder) => {
      photographs(folder, shots);
      // This one asks for no pictures of desk and case.
      writeFileSync(built(folder, "picture.js"), PICTURE);
      for (const file of readdirSync(folder)) if (file.endsWith(".avif")) rmSync(join(folder, file));
    });
  })());
  const covers = (p, layer = ".still") => p.run(`!!document.querySelector(".over ${layer}.seen")`);
  const comes = async (p, layer) => { for (const end = Date.now() + WAIT; !await covers(p, layer); await pause(30)) assert.ok(Date.now() < end, "the photograph did not come"); };
  /** A page without a card, once its photograph is there. */
  const still = async ({ missing, ...options } = {}) => {
    const asked = [], p = await page({ from: await serve(await sample(), (name) => { asked.push(name); return name === missing; }), before: AT(10), ...options });
    await comes(p);
    return [p, asked];
  };
  const AT = (hour) => `window.hour = ${hour}; Date.prototype.getHours = () => Math.floor(window.hour); Date.prototype.getMinutes = () => 0;`;
  /** Waits until a part of the page has this colour. */
  const turns = async (p, part, wanted, what, about = 6) => {
    let now;
    for (const end = Date.now() + WAIT; Date.now() < end; await pause(20)) if (Math.max(...(now = colour(await photo(p, part))).map((v, i) => Math.abs(v - wanted[i]))) < about) return;
    assert.fail(`${what} should be ${wanted} and is ${now.map(Math.round)}`);
  };

  check("without a card there is a photograph, and nothing is fetched that it does not need", async () => {
    const [p, asked] = await still({ before: UNKEPT + AT(10) });
    for (const end = Date.now() + WAIT; !asked.includes("/printer.mp3"); await pause(30)) assert.ok(Date.now() < end, "the sound was not fetched");
    await pause(1000);
    assert.deepEqual(asked.filter((name) => /picture|still|sound|mp3/.test(name)).map((name) => name.replace(/keys-\w+/, "keys")).sort(), ["/keys.mp3", "/printer.mp3", "/sound.js", "/still.js", "/stills/wide-960-held.avif", "/stills/wide-960.avif"]);
    await turns(p, { x: 20, y: 20, width: 200, height: 600 }, ground(9.6), "the desk");
    await p.done();
  });

  check("a screen reader finds on a photograph what it finds on the plain face", async () => {
    const line = `(async () => { while (!document.querySelector("[role=status]")) await new Promise((done) => { setTimeout(done, 10); }); })()`;
    const [p] = await still({ link: "128*7" }), bare = await page({ link: "128*7" });
    for (const one of [p, bare]) await one.run(line);
    assert.deepEqual(await told(p), await told(bare));
    await p.done();
    await bare.done();
  });

  // Which event of a finger that comes up lets a page sound is not the same everywhere. Here it is only the one, as it could be on a phone.
  for (const only of ["pointerup", "touchend", "click"]) {
    check(`the first touch wakes the sound where only ${only} can`, async () => {
      // Only Safari counts what happens within the event and nothing after it, and it is known by this.
      const [p, asked] = await still({ touch: true, before: `${AT(10)} window.GestureEvent = class {}; window.sound = { made: 0, runs: 0, plays: 0 }; {
        let now = "";
        for (const name of ["pointerdown", "touchstart", "pointerup", "touchend", "mousedown", "mouseup", "click"]) addEventListener(name, () => { now = name; setTimeout(() => { now = ""; }); }, true);
        window.AudioContext = class extends AudioContext {
          #may = false;
          constructor(...how) { super(...how); sound.made++; super.suspend(); }
          get state() { return this.#may ? super.state : "suspended"; }
          resume() { this.#may ||= now === "${only}"; return this.#may ? super.resume().then(() => { sound.runs++; }) : new Promise(() => {}); }
        };
        const start = AudioBufferSourceNode.prototype.start;
        AudioBufferSourceNode.prototype.start = function (...when) { sound.plays++; return start.apply(this, when); };
      }` }), heard = (what) => p.run(`sound.${what}`), end = Date.now() + WAIT;
      while (!asked.includes("/printer.mp3")) { assert.ok(Date.now() < end, "the sound was not fetched"); await pause(20); }
      assert.equal(await heard("made"), 0, "nobody has touched anything");
      await p.tap(p.at("8"));
      while (!await heard("runs")) { assert.ok(Date.now() < end, "it sleeps on"); await pause(20); }
      const before = await heard("plays");
      await p.tap(p.at("5"));
      while (await heard("plays") === before) { assert.ok(Date.now() < end, "it is awake and says nothing"); await pause(20); }
      await p.done();
    });
  }

  check("a photograph whose keys go down, with digits and paper over it", async () => {
    const [p] = await still(), key = inside(p.seen.keys["8"], 8 * p.unit), beside = inside(p.seen.keys["9"], 0), lcd = digits(p);
    assert.equal(await p.run(`getComputedStyle(document.querySelector("#sheet")).opacity`), "0", "what is below is still drawn");
    const { x, y, width } = p.seen.tape;
    await turns(p, { x: x + 9 * p.unit, y: y - 2 * p.unit, width: width / 4, height: 3 * p.unit }, LIGHT.map((value) => value * 0.85), "the torn end of the tape before, which stands up and gets less light", 14);
    await p.mouse("mousePressed", p.at("8"));
    await turns(p, key, RED, "a held key");
    await turns(p, beside, ground(9.6), "the key beside it");
    await p.mouse("mouseReleased", p.at("8"));
    await turns(p, key, ground(9.6), "a key that came up");
    await p.key("Escape");
    await p.until({ answer: "0" });
    const empty = mean(greys(await photo(p, lcd)));
    await p.type("8*1111");
    await p.until({ answer: "8888" });
    for (const end = Date.now() + WAIT; mean(greys(await photo(p, lcd))) > empty - 60; await pause(30)) assert.ok(Date.now() < end, "the digits are not seen");
    await p.key("Enter");
    const paper = { x: x + 9 * p.unit, y: y - 28 * p.unit, width: width / 4, height: 10 * p.unit };
    await turns(p, paper, LIGHT.map((value) => value * 0.97), "the paper, in the light that falls on it: it still rises a little");
    await p.done();
  });

  check("the tape comes out of a photograph with its lines printed, and nothing of them is seen on the case", async () => {
    const [p] = await still(), { unit, left, top } = frame(1280, 720);
    // In every frame: how much is drawn on the case below the slot, and of the print, how far up it is seen, in units from the back of the body.
    await p.run(`{ window.shown = []; const sheet = document.querySelectorAll(".still canvas")[3], box = sheet.getBoundingClientRect(), wide = Math.round(${TAPE.width * unit});
      const own = document.createElement("canvas"), pen = own.getContext("2d", { willReadFrequently: true }), row = (units) => Math.round(${top} + units * ${unit} - box.top), up = row(0), below = row(${SLOT.y + 4});
      [own.width, own.height] = [wide, row(${SLOT.y + 40})];
      const tick = () => {
        pen.clearRect(0, 0, wide, own.height); pen.drawImage(sheet, Math.round(box.left - ${left + TAPE.x * unit}), 0);
        const above = pen.getImageData(0, 0, wide, up).data, dark = above.findIndex((v, i) => i % 4 === 0 && above[i + 3] === 255 && v < 190);
        shown.push([pen.getImageData(0, below, wide, own.height - below).data.some((v, i) => i % 4 === 3 && v), dark < 0 ? 0 : up - Math.floor(dark / 4 / wide)]);
        requestAnimationFrame(tick);
      }; tick(); }`);
    await p.type("8*1111");
    await p.until({ answer: "8888" });
    await p.key("Enter");
    for (const end = Date.now() + WAIT; (await p.run("shown")).at(-1)[1] < 32 * unit; await pause(100)) assert.ok(Date.now() < end, "the tape did not come out");
    const shown = await p.run("shown");
    assert.ok(shown.every(([on]) => !on), `there is print on the case in ${shown.filter(([on]) => on).length} of ${shown.length} frames`);
    await p.done();
  });

  check("on a photograph the point is a comma where people write one", async () => {
    const [p] = await still({ languages: "hu-HU,hu" }), key = inside(p.seen.keys["."], 8 * p.unit);
    await turns(p, key, GREEN, "the key with the comma");
    await p.mouse("mousePressed", p.at("."));
    await turns(p, key, BLUE, "the same key, held");
    await p.mouse("mouseReleased", p.at("."));
    await turns(p, key, GREEN, "the same key, let go");
    await p.done();
  });

  check("one photograph is fetched for a visit, and another when the window turns or somebody comes back at another hour", async () => {
    const [p, asked] = await still(), desk = { x: 4, y: 300, width: 40, height: 200 }, sent = () => asked.filter((name) => name.startsWith("/stills/") && !name.includes("held")).join();
    const size = (width, height) => p.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
    const sees = async (hidden, hour) => { await p.run(`window.hour = ${hour}; window.gone = ${hidden}; document.dispatchEvent(new Event("visibilitychange")); 0`); await pause(100); };
    await p.run(`Object.defineProperty(document, "hidden", { get: () => !!window.gone }); 0`);
    await sees(false, 14);
    await size(1500, 900);
    await pause(200);
    assert.equal(sent(), "/stills/wide-960.avif", "for who stays, and for a window that grows a little");
    await turns(p, desk, ground(9.6), "the desk");
    await sees(true, 14);
    await sees(false, 23);
    await turns(p, desk, ground(23), "the desk at night");
    await size(720, 1000);
    for (const end = Date.now() + WAIT; !asked.includes("/stills/tall-2300-held.avif"); await pause(30)) assert.ok(Date.now() < end, `the tall one was not fetched, only ${sent()}`);
    await turns(p, { x: 4, y: 4, width: 30, height: 900 }, ground(23), "the desk of a tall window");
    assert.equal(await p.run(`document.querySelector(".still").children.length`), 1);
    await p.done();
  });

  check("a photograph that fails when another one is wanted already takes nothing away", async () => {
    const asked = [], gone = {}, lost = new Promise((done) => { gone.first = done; }), given = new Promise((done) => { gone.second = done; });
    const p = await page({ before: AT(10), from: await serve(await sample(), async (name) => { asked.push(name); if (name.includes("/wide-")) await lost; if (name.includes("/tall-")) await given; return name.includes("/wide-"); }) });
    const until = async (right, what) => { for (const end = Date.now() + WAIT; !await right(); await pause(20)) assert.ok(Date.now() < end, what); };
    await until(() => asked.includes("/stills/wide-960.avif"), "no photograph was asked for");
    await p.send("Emulation.setDeviceMetricsOverride", { width: 720, height: 1000, deviceScaleFactor: 1, mobile: false });
    await until(() => asked.some((name) => name.includes("/tall-")), "the tall one was not asked for");
    gone.first();
    await until(() => p.errors.some((line) => line.includes("/wide-960.avif")), "the first one did not fail");
    await pause(100);
    gone.second();
    await comes(p);
    await turns(p, { x: 4, y: 4, width: 30, height: 900 }, ground(9.6), "the desk of a tall window");
    assert.ok(p.errors.splice(0).every((line) => line.startsWith("network:") && line.includes("/wide-")));
    await p.done();
  });

  check("where the picture cannot be fetched there is a photograph", async () => {
    const [p, asked] = await still({ missing: "/picture.js", before: AT(10) + CARD });
    assert.ok(asked.includes("/picture.js"));
    assert.ok(p.errors.splice(0).every(missed("picture.js")));
    await p.done();
  });

  check("a picture that fails, also more than once, leaves a photograph", async () => {
    const p = await page({ from: await serve(await sample()), before: AT(10) + CARD });
    await comes(p, "#picture");
    await p.run("fail()");
    await comes(p);
    await p.run(`window.layer = document.querySelector(".still"); fail()`);
    assert.ok(await p.run("layer.isConnected && !!layer.closest('.over')"), "the photograph went as well");
    await p.done();
  });

  check("a photograph fades in, and is simply there for who wants less motion", async () => {
    for (const calm of [false, true]) {
      // What is seen of it in every frame.
      const [p] = await still({ calm, before: `${AT(10)} window.shown = []; const tick = () => { const layer = document.querySelector(".still"); if (layer) shown.push(Number(getComputedStyle(layer).opacity)); requestAnimationFrame(tick); }; requestAnimationFrame(tick);` });
      // The frame in which the plain face goes may not have been written down yet.
      let shown;
      for (const end = Date.now() + WAIT; (shown = await p.run("shown")).at(-1) !== 1; await pause(15)) assert.ok(Date.now() < end, `the photograph is seen by ${shown.at(-1)} of 1`);
      if (calm) assert.deepEqual(shown.filter((part) => part > 0 && part < 1), []);
      assert.equal(await p.run(`parseFloat(getComputedStyle(document.querySelector(".still")).transitionDuration)`), calm ? 0 : 0.25);
      await p.done();
    }
  });

  check("keys on a photograph go down over several frames, and at once for who wants less motion", async () => {
    for (const calm of [false, true]) {
      const [p] = await still({ calm });
      // How much of the held photograph is seen in the middle of the key, in every frame.
      await p.run(`{ window.shown = []; const pad = document.querySelectorAll(".still canvas")[1], { left, top } = pad.getBoundingClientRect(), [x, y] = ${JSON.stringify(p.at("8"))};
        const pen = document.createElement("canvas").getContext("2d", { willReadFrequently: true });
        const tick = () => { pen.clearRect(0, 0, 1, 1); pen.drawImage(pad, left - x, top - y); shown.push(pen.getImageData(0, 0, 1, 1).data[3]); requestAnimationFrame(tick); }; tick(); }`);
      let between = [];
      // On a busy computer a whole press can pass between two frames, so there is more than one try. A key that jumps does so in each of them.
      for (let tries = calm ? 1 : 12; tries && !between.length; tries--) {
        await p.run("{ shown.length = 0; }");
        await p.mouse("mousePressed", p.at("8"));
        for (const end = Date.now() + WAIT; !(await p.run("shown")).includes(255); await pause(30)) assert.ok(Date.now() < end, "the key is not seen to be down");
        await p.mouse("mouseReleased", p.at("8"));
        for (const end = Date.now() + WAIT; (await p.run("shown")).at(-1); await pause(30)) assert.ok(Date.now() < end, "the key is not seen to come up");
        between = (await p.run("shown")).filter((part) => part > 0 && part < 255);
      }
      if (calm) assert.deepEqual(between, []); else assert.ok(between.length, "it was there at once, every time");
      await p.done();
    }
  });

  check("a photograph that cannot be fetched is not missed", async () => {
    const p = await page({ from: await serve(await sample(), (name) => name.startsWith("/stills/")) });
    await p.type("6*7");
    await p.until({ answer: "42" });
    for (const end = Date.now() + WAIT; await p.run(`performance.getEntriesByType("resource").every(({ name }) => !name.includes("/stills/")) || !!document.querySelector(".still")`); await pause(30)) assert.ok(Date.now() < end, "it still waits for the photograph");
    await p.type("+1");
    await p.until({ answer: "43" });
    await p.click(p.at("="));
    await p.rows(3);
    assert.ok(p.errors.splice(0).every((line) => line.startsWith("network:") && line.includes("/stills/")));
    await p.done();
  });
} else {
  const seen = (p) => p.run(`document.querySelector("#picture.seen") !== null && !document.querySelector("#picture").getAnimations().length`);
  const wait = async (p, wanted) => {
    for (const end = Date.now() + WAIT; (await seen(p)) !== wanted; await pause(30)) assert.ok(Date.now() < end, wanted ? "the picture did not come" : "the picture did not go");
  };
  /** A page whose picture waits until it is called. */
  const late = async (options) => {
    let call;
    const called = new Promise((done) => { call = done; });
    return [await page({ ...options, from: await serve(face, async (name) => { if (name === "/picture.js") await called; return false; }) }), call];
  };
  /** Waits until a part of the page looks like this photograph, or like another one: the card draws when it has the time. */
  const becomes = async (p, part, before, right, what) => {
    let how;
    for (const end = Date.now() + WAIT; Date.now() < end; await pause(50)) {
      how = alike(before, await photo(p, part));
      if (right(how)) { if (process.env.TIMES) console.log(`${what}: ${how.toFixed(2)}`); return; }
    }
    assert.fail(`${what}: it stays ${how.toFixed(2)} alike`);
  };
  const LIKE = (how) => how > 0.8, UNLIKE = (how) => how < 0.7;

  check("the picture comes over an entry that has begun and a key that is held", async () => {
    const [p, call] = await late(), lcd = digits(p);
    for (const key of "128×7") await p.click(p.at(key));
    await p.until({ answer: "896" });
    const before = await photo(p, lcd);
    await p.mouse("mousePressed", p.at("0"));
    await p.until({ entry: "128×7°" });
    // Nothing happens any more that would show the picture by itself what there is to see.
    await pause(REST_MS * 1.5);
    call();
    await wait(p, true);
    const held = await photo(p, p.seen.keys["0"]), beside = await photo(p, p.seen.keys["1"]);
    await p.mouse("mouseReleased", p.at("0"));
    // A key at rest is only a little higher than one that is held, and its large zero still covers most of itself. Held on, it stays 0.95 alike whatever the picture does.
    await becomes(p, p.seen.keys["0"], held, (how) => how < 0.88, "the key that was held, when it is let go");
    // By now it may be the whole picture, which has dust and reflections that the first has not.
    await becomes(p, p.seen.keys["1"], beside, LIKE, "the key beside it");
    await p.key("Backspace");
    await p.until({ entry: "128×7", answer: "896" });
    await becomes(p, lcd, before, LIKE, "the answer the plain face had");
    await p.click(p.at("C"));
    await p.type("7+4");
    await p.until({ answer: "11" });
    await becomes(p, lcd, before, UNLIKE, "another answer");
    await p.done();
  });

  check("the plain face has the colours of the picture that comes", async () => {
    for (const hour of [7, 10, 18, 23]) {
      const [p, call] = await late({ before: `Date.prototype.getHours = () => ${hour}; Date.prototype.getMinutes = () => 0;` });
      await p.type("12*3");
      await p.key("Enter");
      await p.rows(3);
      const { x, y, width, height } = p.seen.display, tape = p.seen.tape, parts = {
        "the reflector": { x: x + 20 * p.unit, y: y + 20 * p.unit, width: 100 * p.unit, height: 20 * p.unit }, "the body": { x, y: y + height + 7 * p.unit, width: width / 2, height: 8 * p.unit },
        ...Object.fromEntries(["7", "÷", "C"].map((key) => [`the key ${key}`, inside(p.seen.keys[key], 5 * p.unit)])),
        // The paper is bent, and a low sun comes from one side.
        "the left of the paper": { x: tape.x + 12 * p.unit, y: tape.y - 30 * p.unit, width: 20 * p.unit, height: 12 * p.unit }, "the right of the paper": { x: tape.x + tape.width - 7 * p.unit, y: tape.y - 9 * p.unit, width: 4 * p.unit, height: 6 * p.unit },
      };
      const plain = [];
      for (const part of Object.values(parts)) plain.push(colour(await photo(p, part)));
      call();
      await wait(p, true);
      for (const [i, [name, part]] of Object.entries(parts).entries()) {
        const drawn = colour(await photo(p, part)), off = Math.max(...drawn.map((v, c) => Math.abs(v - plain[i][c])));
        if (process.env.TIMES) console.log(`${hour} h, ${name}: ${plain[i].map(Math.round)} and ${drawn.map(Math.round)}`);
        assert.ok(off < 24, `${name} at ${hour} h is ${plain[i].map(Math.round)} and then ${drawn.map(Math.round)}`);
      }
      await p.done();
    }
  });

  /** First comes the short picture and then the whole one, which has the wear and lies still at last. */
  const both = async (p, part) => {
    const first = await photo(p, part), far = (a, b) => a.data.reduce((sum, v, i) => sum + Math.abs(v - b.data[i]), 0) / a.data.length;
    let last = first;
    for (const end = Date.now() + WAIT; ; await pause(500)) { const now = await photo(p, part), rests = far(now, last) < 0.2 && far(now, first) > 1; last = now; if (rests) break; assert.ok(Date.now() < end, "the whole picture did not come to rest"); }
    return [["the first picture", first], ["the whole picture", last]];
  };

  check("what is printed stands at the same height in the plain face and in the picture, before it is whole and after", async () => {
    for (const [width, height, dpr] of [[1280, 720, 1], [390, 844, 3]]) {
      const [p, call] = await late({ width, height, dpr });
      await p.type("8888.8888*8888.8888");
      await p.key("Enter");
      await p.rows(3);
      const part = newest(width, height), plain = await atRest(p, part);
      call();
      await wait(p, true);
      for (const [name, picture] of await both(p, part)) {
        const drawn = lines(picture).map((v) => v * part.width / picture.width);
        if (process.env.TIMES) console.log(width, name, plain.map((v) => v.toFixed(2)).join(" "), "and", drawn.map((v) => v.toFixed(2)).join(" "));
        assert.equal(drawn.length, 2, `${drawn.length} printed lines are found in ${name}`);
        for (const [i, at] of drawn.entries()) assert.ok(Math.abs(at - plain[i]) < 0.5, `a printed line is ${(at - plain[i]).toFixed(2)} pixels lower in ${name} than in the plain face, at ${width} x ${height}`);
      }
      await p.done();
    }
  });

  check("the case and its keys end in the picture where they end in the plain face, it stands on the boards, and its seam is dark", async () => {
    const width = 1920, height = 1022, place = frame(width, height), whole = { x: 0, y: 0, width, height }, [p, call] = await late({ width, height });
    // The case in one colour and without its shadow, so that only its own edge is measured. That of a key is part of its opening.
    await p.run(`document.styleSheets[0].insertRule(".case{background:#f0f!important;box-shadow:none!important}", document.styleSheets[0].cssRules.length)`);
    const plain = outline(walker(await photo(p, whole), place));
    await p.run(`document.styleSheets[0].deleteRule(document.styleSheets[0].cssRules.length - 1)`);
    call();
    await wait(p, true);
    const drawings = await both(p, whole);
    for (const [name, picture] of drawings) {
      const drawn = outline(walker(picture, place)), off = Object.entries(plain).map(([part, at]) => [part, drawn[part] - at]);
      if (process.env.TIMES) console.log(name, off.map(([part, by]) => `${part} ${by.toFixed(1)}`).join(", "));
      for (const [part, by] of off) assert.ok(Math.abs(by) < (part.endsWith("case") || part.includes("corner") ? 2 : 3), `${part} is ${by.toFixed(1)} units further out in ${name} than in the plain face`);
      const left = foot(walker(picture, place));
      if (process.env.TIMES) console.log(name, Object.entries(left).map(([side, of]) => `${side} ${of.toFixed(2)}`).join(", "));
      for (const [side, of] of Object.entries(left)) assert.ok(of < (side === "on the left" ? 0.97 : 0.7), `${of.toFixed(2)} of the light is left ${side} right beside the case in ${name}: it does not stand on the boards`);
      // The first picture has no seam yet.
      if (picture === drawings.at(-1)[1]) for (const [side, [dark, bright]] of Object.entries(seam(walker(picture, place)))) {
        if (process.env.TIMES) console.log(`the seam ${side}: ${dark.toFixed(2)} to ${bright.toFixed(2)}`);
        assert.ok(dark < 0.85 && bright < 1.08, `the seam of the case ${side} has ${dark.toFixed(2)} to ${bright.toFixed(2)} of the light of the wall: it is no dark line`);
      }
    }
    await p.done();
  });

  // On a photograph this shadow is not photographed but calculated, and it has to be the one that is drawn here.
  check("the shadow of the paper on the case has the colour that is calculated for a photograph", async () => {
    const width = 1920, height = 1022, { unit, left, top } = frame(width, height);
    const p = await page({ width, height, before: "window.hour = 17; Date.prototype.getHours = () => Math.floor(hour); Date.prototype.getMinutes = () => Math.round(hour % 1 * 60);" });
    /** The middle of the shadow at this hour, in units. It can reach far beyond the case: more than so many from the paper there is its round corner, and then the desk. */
    const strip = ({ falls }) => {
      const right = TAPE.x + TAPE.width, reach = (edge) => falls(edge, 8, cupped(edge) + 0.3)[0] - edge, edge = reach(right) > 0 ? right : TAPE.x, wide = Math.sign(reach(edge)) * Math.min(Math.abs(reach(edge)), 22);
      return { x: edge + Math.min(0.3 * wide, 0.75 * wide), y: 6, width: 0.45 * Math.abs(wide), height: 4 };
    };
    const part = (cast) => { const { x, y, width: w, height: h } = strip(cast); return { x: left + x * unit, y: top + y * unit, width: w * unit, height: h * unit }; };
    // The case is seen from 5.6 units beside its sheet and from 1.3 below the back of it, with corners of 28.
    const corner = 28 - 5.6 - Math.sqrt(28 ** 2 - (28 + 1.3 - 6) ** 2);
    for (let quarter = 0; quarter < 96; quarter++) { const { x, width: w } = strip(casts(quarter / 4)); assert.ok(x > corner + 1 && x + w < SHEET.width - corner - 1, `at ${quarter / 4} it would be read beside the case, from ${x} to ${x + w}`); }
    const apart = (one, other) => Math.max(...one.map((v, i) => Math.abs(v - other[i])));
    await p.type("12*3");
    await p.key("Enter");
    await p.rows(3);
    // The first picture leaves out the light that things give each other: this shadow is blue in it. What counts is the whole one, which comes over it later;
    // so first the plain face has to be gone, on which it is not blue either.
    await wait(p, true);
    const evening = part(casts(17));
    for (let now, end = Date.now() + 2 * WAIT; !now || now[0] < now[2] + 15; await pause(200)) { assert.ok(Date.now() < end, `the whole picture did not come: ${now?.map(Math.round)}`); now = colour(await photo(p, evening)); }
    for (const hour of [17, 18, 19.2, 7.5, 8.2]) {
      await p.run(`window.hour = ${hour}; document.dispatchEvent(new Event("visibilitychange"))`);
      const cast = casts(hour), place = part(cast);
      let now = colour(await photo(p, place));
      // The light takes two seconds to turn.
      for (let since = Date.now(), end = since + WAIT; Date.now() - since < 2500 && Date.now() < end; await pause(200)) { const next = colour(await photo(p, place)); if (apart(next, now) > 1.5) since = Date.now(); now = next; }
      if (process.env.TIMES) console.log(`${hour} h: ${now.map(Math.round)} in the picture, ${cast.body} on a photograph`);
      assert.ok(apart(now, cast.body) < 12, `at ${hour} it is ${now.map(Math.round)} in the picture and ${cast.body} on a photograph`);
    }
    await p.done();
  });

  check("the plain face is there again when the card fails, and nothing is lost", async () => {
    const p = await page();
    await wait(p, true);
    await p.type("12*12");
    await p.key("Enter");
    await p.run(`window.lose = document.querySelector("#picture").getContext("webgl2").getExtension("WEBGL_lose_context"); lose.loseContext()`);
    await wait(p, false);
    await p.type("+1");
    await p.until({ entry: "144+1", answer: "145" });
    await pause(100);
    const plain = await photo(p, digits(p));
    assert.ok(mean(greys(plain)) > 300, "the plain display is seen");
    await p.rows(3);
    await p.run("lose.restoreContext()");
    await wait(p, true);
    await becomes(p, digits(p), plain, LIKE, "the answer the plain face had while the card was away");
    await p.done();
  });

  check("keys and printer are heard", async () => {
    // How long each sound is that was played, in seconds.
    const p = await page({ before: `window.heard = []; const start = AudioBufferSourceNode.prototype.start; AudioBufferSourceNode.prototype.start = function (...all) { heard.push(this.buffer.duration); return start.apply(this, all); };` });
    await wait(p, true);
    // The recordings come last: until then a key is silent.
    for (const end = Date.now() + WAIT; !(await p.run("heard.length")); await pause(100)) { assert.ok(Date.now() < end, "no key is heard"); await p.click(p.at("7")); }
    await pause(500);
    const keys = await p.run("heard.splice(0)");
    await p.click(p.at("="));
    for (const end = Date.now() + WAIT; Math.max(...await p.run("heard"), 0) < 2 * Math.max(...keys); await pause(50)) assert.ok(Date.now() < end, "the printer is not heard");
    if (process.env.TIMES) console.log("keys", keys, "with the printer", await p.run("heard"));
    await p.done();
  });

  check("a picture that cannot be fetched is not missed", async () => {
    const p = await page({ from: await serve(face, (name) => name === "/picture.js") });
    await p.type("6*7");
    await p.until({ answer: "42" });
    await pause(300);
    assert.equal(await seen(p), false);
    assert.ok(p.errors.splice(0).every(missed("picture.js")));
    await p.done();
  });
}

let failed = 0;
const began = Date.now(), line = [...checks];
async function hand() {
  for (let next = line.shift(); next; next = line.shift()) {
    const [name, work] = next, start = Date.now();
    try {
      await work();
      console.log(`ok    ${name} (${Date.now() - start} ms)`);
    } catch (error) {
      failed++;
      console.log(`FAIL  ${name}\n      ${error.message.replaceAll("\n", "\n      ")}`);
    }
  }
}
await Promise.all(card ? [hand()] : [hand(), hand(), hand()]);
console.log(`${checks.length - failed} of ${checks.length} in ${Date.now() - began} ms`);
await browser.close();
process.exit(failed || !checks.length ? 1 : 0);
