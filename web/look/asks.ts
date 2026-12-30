// What the tools here can be asked for. Something unknown stops them before a browser starts: a photograph of the wrong thing looks plausible.
import { SCENES } from "./scenes.ts";

export const SIZES: Record<string, readonly [width: number, height: number, dpr: number]> = { tiny: [480, 256, 1], phone: [390, 844, 3], hd: [1280, 720, 1], wide: [1920, 1022, 1], uhd: [3840, 2045, 1], "4k": [3840, 2160, 1] };
/** What a phone keeps for itself below, in CSS pixels. */
export const HOME_BAR = 34;
/** What else the page can be told about a photograph. */
export const SETTINGS = ["hour", "enough", "passes", "down", "on", "lean", "covered", "stub", "lines", "bottom", "brow", "dpr", "camera", "first"];

/** Gives the name back if it is one of those that are known. */
export function known(kind: string, name: string, names: readonly string[]): string {
  if (!names.includes(name)) throw new Error(`there is no ${kind} "${name}"; there is ${names.join(", ")}`);
  return name;
}

/** NAME=scene,size[,setting=value…] taken apart. */
export function shot(text: string): { name: string; size: string; scene: string; settings: string } {
  const [, name, rest] = /^([^=,/]+)=(.+)$/.exec(text) ?? [];
  if (!name || !rest) throw new Error(`"${text}" is not NAME=scene,size[,setting=value…]`);
  const [scene = "", size = "wide", ...more] = rest.split(",");
  for (const m of more) {
    known("setting", m.split("=")[0]!, SETTINGS);
    if (!/^[^=]+=[^=]+$/.test(m)) throw new Error(`"${m}" is not setting=value`);
  }
  return { name, scene: known("scene", scene, Object.keys(SCENES)), size: known("size", size, Object.keys(SIZES)), settings: more.map((m) => m.replace("/", ",")).join("&") };
}
