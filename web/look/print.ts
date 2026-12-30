// How well the print on the tape can be read. The same tape once with nothing on it: what is darker with the text is ink, wherever the light and the paper put it.
import { TAPE } from "../src/picture/layout.ts";
import { DOTS, ROWS } from "../src/picture/letters.ts";
import { HOME_BAR, SIZES } from "./asks.ts";
import { held } from "./held.ts";
import { scene } from "./scenes.ts";

/** No sign may be fainter: a point that is not seen makes another number. */
export const LEAST = 1.8;
/** What is darker than the paper by less is no ink. */
const INK = 1.1;
/** How much light a screen gives for each value of a byte. */
const LIGHT = Array.from({ length: 256 }, (_, i) => (i / 255 <= 0.04045 ? i / 255 / 12.92 : ((i / 255 + 0.055) / 1.055) ** 2.4));
const light = (p: Uint8Array, i: number): number => 0.2126 * LIGHT[p[i * 4]!]! + 0.7152 * LIGHT[p[i * 4 + 1]!]! + 0.0722 * LIGHT[p[i * 4 + 2]!]!;

export interface Sign { x: number; y: number; /** The contrast of its darkest pixel to the paper. */ contrast: number }

/** Every sign by itself. What lies nearer to each other than so many pixels is one sign. Both pictures begin at the lower left corner; from there up to a row there is no tape. */
export function signs(bare: Uint8Array, printed: Uint8Array, width: number, near: number, from = 0): Sign[] {
  const height = bare.length / 4 / width, seen = new Uint8Array(width * height), ratio = new Float32Array(width * height), out: Sign[] = [];
  for (let i = from * width; i < ratio.length; i++) ratio[i] = (light(bare, i) + 0.05) / (light(printed, i) + 0.05);
  for (let i = from * width; i < ratio.length; i++) {
    if (seen[i] || ratio[i]! < INK) continue;
    const all = [i];
    let x = 0, y = 0, contrast = 0;
    seen[i] = 1;
    for (let n = 0; n < all.length; n++) {
      const j = all[n]!, column = j % width, row = (j - column) / width;
      x += column; y += row; contrast = Math.max(contrast, ratio[j]!);
      for (let b = Math.max(from, row - near); b <= Math.min(height - 1, row + near); b++) for (let a = Math.max(0, column - near); a <= Math.min(width - 1, column + near); a++) {
        const k = b * width + a;
        if (!seen[k] && ratio[k]! >= INK) { seen[k] = 1; all.push(k); }
      }
    }
    out.push({ x: x / all.length, y: height - 1 - y / all.length, contrast });
  }
  return out;
}

/** The dots of a sign that belong together: each is its column and eight times its row. */
type Dots = readonly number[];
const dotsOf = (sign: string): Dots => DOTS[sign]!.flatMap((bits, x) => Array.from({ length: ROWS }, (_, y) => y * 8 + x).filter((_, y) => (bits >> y) & 1)).sort((a, b) => a - b);
const columns = (dots: Dots): number[] => { const out = [0, 0, 0, 0, 0]; for (const at of dots) out[at % 8]! |= 1 << (at >> 3); return out; };
const touch = (a: number, b: number): boolean => Math.abs(a % 8 - b % 8) < 2 && Math.abs((a >> 3) - (b >> 3)) < 2;
/** What touches, at a corner as well, is one piece. */
export function pieces(dots: Dots): Dots[] {
  const left = new Set(dots), out: Dots[] = [];
  for (const first of dots) if (left.delete(first)) {
    const piece = [first];
    for (const at of piece) for (const next of left) if (touch(at, next)) { left.delete(next); piece.push(next); }
    out.push(piece.sort((a, b) => a - b));
  }
  return out;
}

/** A sign, and what may be read for it when a part of it is not seen: another sign, or what is left of it. */
export interface Taken { sign: string; as: string; /** The dots of that. */ dots: Dots; /** Dots that only the sign has, and dots that only the other has. */ lost: Dots; extra: Dots }

/**
 * Every sign with every other one from which it differs by so few dots, when they are laid over each other as well as they can be, and every two digits. And every
 * sign that consists of several pieces without each of them, and one with a tail without its tip.
 */
export function taken(few = 4): Taken[] {
  const all = Object.keys(DOTS).filter((sign) => /[^ \u{e000}-\u{f8ff}]/u.test(sign)), out: Taken[] = [];
  for (const sign of all) {
    const mine = dotsOf(sign), own = pieces(mine), tips = mine.filter((at) => at >> 3 === ROWS - 1 && own.some((piece) => piece.length < 7 && piece.includes(at))).map((at) => [at]);
    for (const part of new Set([...own.length > 1 ? own : [], ...tips])) out.push({ sign, as: `without ${part.map((at) => `${at % 8},${at >> 3}`).join(" ")}`, dots: mine.filter((at) => !part.includes(at)), lost: part, extra: [] });
    for (const other of all) {
      let least = Infinity, best: Dots = [];
      for (let down = -2; down < 3; down++) for (let across = -1; across < 2; across++) {
        const moved = dotsOf(other).map((at) => ({ x: at % 8 + across, y: (at >> 3) + down }));
        if (!moved.every(({ x, y }) => x >= 0 && x < 5 && y >= 0 && y < ROWS)) continue;
        const there = moved.map(({ x, y }) => y * 8 + x), same = there.filter((at) => mine.includes(at)).length, many = mine.length + there.length - 2 * same + (Math.abs(down) + Math.abs(across)) / 100;
        if (many < least) { least = many; best = there; }
      }
      // The same sign in another row is no other one.
      if (least >= 1 && (least < few + 0.5 || /\d\d/.test(sign + other))) out.push({ sign, as: other, dots: best, lost: mine.filter((at) => !best.includes(at)), extra: best.filter((at) => !mine.includes(at)) });
    }
  }
  return out;
}

/** Where a letter stands: the middle of a block of four dots at its top and of one at its foot, for the paper bends, and nowhere are all rows equally high. */
type Place = readonly [top: Sign, foot: Sign];
const TOP = String.fromCodePoint(0xf000);
DOTS[TOP] = [0, 3, 3, 0, 0];

/** How much darker it is with the ink than without, at the darkest of these dots. */
function at(without: Uint8Array, ink: Uint8Array, width: number, [top, foot]: Place, dots: Dots, dot: number): number {
  const height = ink.length / 4 / width, side = 0.7 * dot;
  let most = 0;
  for (const d of dots) {
    const down = ((d >> 3) - 0.5) / 5, x0 = top.x + (foot.x - top.x) * down + (d % 8 - 1.5) * dot, y0 = top.y + (foot.y - top.y) * down;
    for (let y = Math.ceil(y0 - side); y <= y0 + side; y++) for (let x = Math.ceil(x0 - side); x <= x0 + side; x++) {
      const i = (height - 1 - y) * width + x;
      most = Math.max(most, (light(without, i) + 0.05) / (light(ink, i) + 0.05));
    }
  }
  return most;
}

/** Signs in the order in which they are read. */
const read = (found: Sign[]): Sign[] => found.sort((a, b) => a.y - b.y).flatMap((_, i, all) => (i % TAPE.letters ? [] : all.slice(i, i + TAPE.letters).sort((a, b) => a.x - b.x)));

const SIGNS = "0123456789+−×÷=";
/** A full line, another one for each number. */
const line = (n: number): string => Array.from({ length: TAPE.letters }, (_, k) => SIGNS[(k * 7 + n * 5 + (n * k) % 3) % SIGNS.length]).join("");
/** Points alone, and of the other signs every second one at a time: so none touches another. */
const TEXTS: Record<string, (sign: string, place: number) => string> = { "of the points": () => ".", "of the commas": (_, i) => (i % 2 ? " " : ","), "of the other signs": (c, i) => (i % 2 ? " " : c), "of those between them": (c, i) => (i % 2 ? c : " ") };

/** Tapes of so many lines, at hours at which the light is strong, weak or low: every sign that is in sight has to be found, and none may be faint. */
export async function prints(size = "hd", hours = [6.6, 7, 10.2, 13, 18.7, 19.2, 23], tapes = [1, 26, 52], steps = 4): Promise<string> {
  const h = await held({ passes: 32, enough: 128 }), [across, down, dpr] = SIZES[size]!, said: string[] = [];
  if (!h) return "FAILED: no graphics card";
  const { picture } = h, width = across * dpr, height = down * dpr;
  const list = taken(), seen = list.map(() => ({ contrast: Infinity, place: "never printed" })), changed = list.map(({ dots }, i) => { const name = String.fromCodePoint(0xe000 + i); DOTS[name] = columns(dots); return name; });
  let good = true, turn = 0;
  picture.resize(across, down, dpr, size === "phone" ? HOME_BAR : 0);
  picture.show(scene("idle", 0));
  const { room, tape: { width: wide }, display } = picture.places(), dot = wide * dpr / TAPE.width * TAPE.dot, from = Math.round(height - display.y * dpr + 50 * dot);
  /** A tape that is there at once: another one that has had fewer lines. */
  const shot = (tape: string[], hour: number): Uint8Array => {
    picture.show(scene("idle", 0, { hour, printed: Infinity })); picture.show(scene("idle", 0, { hour, tape, printed: tape.length }));
    // First the light turns to this hour.
    for (let i = 0; i < 4000 && (i < 9 || !picture.stats().still); i++) h.go(16, false);
    h.afresh();
    for (let i = 0; i < 400 && (i < 3 || !picture.stats().still); i++) h.go(16);
    return h.read(width, height);
  };
  for (const hour of hours) {
    const least = Object.fromEntries(Object.keys(TEXTS).map((name) => [name, { contrast: Infinity, place: "" }]));
    for (const lines of tapes) {
      // The newest line is still inside, and what is out of sight is left empty: so it is known how many signs there are.
      const near = Math.max(1, Math.round(2.05 * dot)), text = (f: (sign: string, place: number) => string): string[] => [...Array.from({ length: lines }, (_, n) => (n > lines - room ? [...line(n)].map(f).join("") : "")), ""], bare = shot(text(() => " "), hour);
      for (const [name, f] of Object.entries(TEXTS)) {
        const all = text(f), found = signs(bare, shot(all, hour), width, near, from), wanted = all.join("").replaceAll(" ", "").length, weak = found.reduce((a, b) => (b.contrast < a.contrast ? b : a), { x: 0, y: 0, contrast: Infinity });
        if (found.length !== wanted) { good = false; said.push(`${found.length} ${name} are found and not ${wanted}, on a tape of ${lines} at ${hour} h`); }
        if (weak.contrast < least[name]!.contrast) least[name] = { contrast: weak.contrast, place: `at ${Math.round(weak.x)}, ${Math.round(weak.y)} on a tape of ${lines}` };
        if (name !== "of the points" || found.length !== wanted) continue;
        // Then every sign is printed as it is, and what may be read for it, with the same blow at the same place: what of it is seen best tells them apart.
        const row = TAPE.letters, tops = signs(bare, shot(text(() => TOP), hour), width, near, from);
        if (tops.length !== wanted) { good = false; said.push(`${tops.length} tops`); continue; }
        const feet = read(found), places = read(tops).map((top, i): Place => [top, feet[i]!]);
        for (let step = 0; step < steps; step++, turn++) {
          const here = places.map((_, i) => (turn * places.length + i) % list.length);
          const shown = (f: (i: number) => string): Uint8Array => shot([...Array.from({ length: lines }, (_, n) => { const from = (n - lines) * row + places.length; return from < 0 ? "" : here.slice(from, from + row).map(f).join(""); }), ""], hour);
          const whole = shown((i) => list[i]!.sign), other = shown((i) => changed[i]!);
          here.forEach((i, k) => {
            const { lost, extra } = list[i]!, contrast = Math.max(at(other, whole, width, places[k]!, lost, dot), at(whole, other, width, places[k]!, extra, dot));
            if (contrast < seen[i]!.contrast) seen[i] = { contrast, place: `${hour} h, at ${Math.round(places[k]![1].x)}, ${Math.round(places[k]![1].y)} on a tape of ${lines}` };
          });
        }
      }
    }
    good &&= Object.values(least).every(({ contrast }) => contrast >= LEAST);
    said.push(`${hour} h: ${Object.entries(least).map(([name, { contrast, place }]) => `${contrast.toFixed(2)} ${name} (${place})`).join(", ")}`);
  }
  picture.stop();
  // What tells one sign from another has to be seen as well as a sign has.
  const weakest = seen.map(({ contrast, place }, i) => ({ contrast, said: `${contrast.toFixed(2)} ${list[i]!.sign} as ${list[i]!.as} (${place})` })).sort((a, b) => a.contrast - b.contrast);
  good &&= weakest[0]!.contrast >= LEAST;
  said.push(`of ${list.length} signs that could be read as something else, with what tells them apart, the least is ${weakest.slice(0, 3).map(({ said }) => said).join(", ")}`);
  return `${good ? "ok" : "FAILED"}: the least contrast of a printed sign has to be ${LEAST}\n    ${said.join("\n    ")}`;
}
