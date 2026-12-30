import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { CELLS, KEYS, MM, SOLAR, type KeyName } from "../src/picture/layout.ts";
import { CELL, COVER, NAME, SIGNS, legends, printed } from "../src/picture/legends.ts";
import { drawn, lean, legend, name, seat, seats } from "../src/plain.ts";

interface Pen { width: number; filled: boolean; lines: [number, number][][] }

/** What a browser makes of the paths of a drawing: short straight pieces, in units of the sheet. */
function pens(svg: string): Pen[] {
  return [...svg.matchAll(/<path([^>]*) d="([^"]*)"\/>/g)].filter(([, look]) => !look!.includes("tail")).map(([, look, d]) => ({
    width: Number(/stroke-width="([\d.]+)"/.exec(look!)![1]), filled: look!.includes("fill="),
    lines: d!.match(/M[^M]*/g)!.map((part) => {
      const [, start, way, ways] = /^M([^cl]*)([cl])([^z]*)/.exec(part)!, [first, numbers] = [start!, ways!].map((text) => text.match(/-?(\d+\.?\d*|\.\d+)/g)!.map(Number)) as [number[], number[]];
      const line = [first as [number, number]], step = way === "c" ? 6 : 2;
      for (let i = 0; i < numbers.length; i += step) {
        const [a, b] = line.at(-1)!, n = numbers.slice(i, i + step);
        for (let k = 1; k <= 12; k++) {
          const t = k / 12, s = 1 - t, at = (j: number): number => way === "c" ? 3 * s * s * t * n[j]! + 3 * s * t * t * n[j + 2]! + t ** 3 * n[j + 4]! : t * n[j]!;
          line.push([a + at(0), b + at(1)]);
        }
      }
      return line;
    }),
  }));
}

const atlas = legends();
/** How the picture prints a key at a place of its top, in units from the middle to the right and down: more than half is ink. */
function ink(name: KeyName, right: number, down: number): number {
  const p = printed(CELLS.indexOf(name)), { near } = seat(name), x = right * MM / near, y = -down * MM / near;
  const u = (x - p.turn * y - p.x) / (p.height * p.wide), v = (y + p.turn * x - p.y) / p.height + p.down;
  const [i, j] = [u, v].map((at) => Math.round((at / COVER + 0.5) * CELL - 0.5)) as [number, number];
  return i < 0 || j < 0 || i >= CELL || j >= CELL ? 0 : atlas.data[j * atlas.width + SIGNS.indexOf(name) * CELL + i]! / 255 + p.heavier;
}

test("every legend is drawn where the picture prints it, as large and as heavy", () => {
  for (const name of KEYS) {
    const box = [Infinity, Infinity, -Infinity, -Infinity], theirs = [...box], grow = (b: number[], x: number, y: number, by = 0): void => { [x - by, y - by, x + by, y + by].forEach((v, i) => { b[i] = i < 2 ? Math.min(b[i]!, v) : Math.max(b[i]!, v); }); };
    for (const { width, filled, lines } of pens(legend(name))) for (const line of lines) line.forEach(([x, y], i) => {
      const [fx, fy] = line[Math.max(0, i - 1)]!, [tx, ty] = line[Math.min(line.length - 1, i + 1)]!, l = Math.hypot(tx - fx, ty - fy), side = [(ty - fy) / l * width / 2, (fx - tx) / l * width / 2] as const;
      grow(box, x + side[0], y + side[1]); grow(box, x - side[0], y - side[1]);
      if (filled) return;
      // The middle of the pen is well inside, and so is most of what lies beside it; the ends are cut off straight.
      for (const part of i % 12 ? [-0.8, 0, 0.8] : [0]) if (i > 1 && i < line.length - 2) assert.ok(ink(name, x + side[0] * part, y + side[1] * part) > 0.5, `${name}: nothing is printed at ${x},${y}, ${part} beside`);
    });
    for (let x = -20; x <= 20; x += 0.1) for (let y = -20; y <= 20; y += 0.1) if (ink(name, x, y) > 0.5) grow(theirs, x, y);
    if (name !== ".") box.forEach((v, i) => assert.ok(Math.abs(v - theirs[i]!) < 0.5, `${name} reaches from and to ${box.map((n) => n.toFixed(1))} and not ${theirs.map((n) => n.toFixed(1))}`));
  }
});

test("the name stands on one line, in the picture's own letters", () => {
  const size = NAME.height / MM, reach = (letter: string, w: number): [number, number] => {  // from and to where the picture has ink on a level
    const own = Array.from({ length: CELL }, (_, i) => i).filter((i) => atlas.data[Math.round((w - 0.5) / COVER * CELL + CELL / 2 - 0.5) * atlas.width + SIGNS.indexOf(letter) * CELL + i]! / 255 + NAME.heavier > 0.5);
    return [own[0]!, own.at(-1)!].map((i) => ((i + 0.5) / CELL - 0.5) * COVER) as [number, number];
  };
  const filled = pens(name()).filter((pen) => pen.filled).flatMap((pen) => pen.lines);
  assert.equal(filled.length, 5);
  for (const [i, line] of filled.entries()) for (const [x, y] of line.filter((_, k) => k % 12 === 0)) {
    const { sign, x: middle } = NAME.letters[i < 2 ? 1 : 2]!, level = 0.5 - (y - SOLAR.height / 2) / size;
    assert.ok(Math.abs(level - Math.round(level)) < 0.02, `${sign} ends at ${level}`);
    const [from, to] = reach(sign, Math.round(level) ? 0.97 : 0.03), at = x / size - middle;
    assert.ok(at > from - 0.05 && at < to + 0.05, `${sign} reaches ${at}, and the picture's from ${from} to ${to}`);
  }
});

test("the page has a drawing on each key and for its name, and a seat for every key", () => {
  const page = drawn(readFileSync(new URL("../static/index.html", import.meta.url), "utf8")), keys = [...page.matchAll(/<button type="button" class="key[^>]*><span>(.*?)<\/span>/g)].map(([, inside]) => inside);
  assert.deepEqual(keys, KEYS.map(legend));
  assert.ok(/<div class="name" aria-hidden="true"><svg [^>]*>(<path [^>]*>)+<\/svg><\/div>/.test(page));
  assert.equal(seats().trim().split("\n").length, KEYS.length);
});

test("the rules are sent without what is only for their readers", () => {
  assert.equal(lean('/* Why. */\n.a,\n.b{\n  --x:1;\n/* so\n many */\n  color:red}\n\n.c::after{content:""}\n'), '.a,.b{--x:1;color:red}.c::after{content:""}');
  // Where a line ends between two words, they stay two.
  assert.equal(lean(".a{\n  inset:calc(1px + 2px)\n    0;\n}\n.a\n.b{margin:1px/* why */2px}"), ".a{inset:calc(1px + 2px) 0;}.a .b{margin:1px 2px}");
  const css = readFileSync(new URL("../static/style.css", import.meta.url), "utf8"), sent = lean(css);
  assert.ok(!/\/\*|\n/.test(sent));
  // Nothing else has gone: they are the same but for spaces beside these signs, where none is needed.
  const same = (text: string): string => text.replace(/\/\*[^]*?\*\//g, " ").replace(/\s+/g, " ").replace(/ ?([{};,]) ?/g, "$1").trim();
  assert.equal(same(sent), same(css));
  assert.ok(same(".a{inset:calc(1px)0}") !== same(".a{inset:calc(1px)\n0}"));
});
