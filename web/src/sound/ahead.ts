// What a key is about to do. Its way is decided when the finger lands or leaves, so its blows are known before they happen and can be heard on time.
import type { Key } from "../picture/dome.ts";

/** When, in milliseconds from now, and how fast, in metres a second. */
export interface Blow { at: number; speed: number }
export interface Press {
  /** The key lands on its board, and comes back against the case; null for what will not happen. */
  ground: Blow | null; top: Blow | null;
  /** Whether the first of its corners has been on the board already. The hardest may still be to come. */
  landed: boolean;
}

/** Longer than any stroke, in milliseconds. A key that is held is still by then. */
const FAR = 400;
/** Nobody hears a slower one, in metres a second. */
const FAINT = 0.012;

/** Runs a copy of the key until it rests. Ago: how many milliseconds ago the key was as it is. */
export function ahead(now: Key, ago = 0): Press {
  const key = now.copy(), press: Press = { ground: null, top: null, landed: now.hit };
  let ms = -ago;
  key.heard = ({ what, speed }) => {
    const at = ms + key.gone;
    if (what === "ground" && at < 0) press.landed = true;
    // Under a finger that has just come the key trembles against the case. It comes back only once it has been down.
    if (what === "side" || speed < FAINT || at < 0 || what === "top" && !key.hit) return;
    // Its corners land one after the other, and then it trembles: the hardest is what is heard.
    if (speed > (press[what]?.speed ?? 0)) press[what] = { at, speed };
  };
  if (ago % 1) { key.run(ago % 1); ms += ago % 1; }
  for (; ms < FAR && !key.still; ms++) key.run(1);
  return press;
}
