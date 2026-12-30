// Springs, solved exactly, so that a picture drawn 60 times a second shows the same movement as one drawn 240 times.

export interface Spring { /** Where it is, how fast it moves in units a second, and where it is pulled to. */ at: number; speed: number; to: number }
export interface Stuff { /** Swings a second times 2π, and how much of a swing is lost: 1 comes back without passing its rest. */ pace: number; loss: number; /** Closer to rest than this it is at rest. */ near?: number }

export const spring = (at = 0): Spring => ({ at, speed: 0, to: at });
export const resting = (s: Spring): boolean => s.at === s.to && s.speed === 0;

/** Far less than anybody can see of a key or a camera. */
const NEAR = 2e-4;

/** Lets time pass, in seconds. A stop is a wall: what hits it stays there. */
export function pull(s: Spring, { pace, loss, near = NEAR }: Stuff, time: number, stop = Infinity): void {
  if (resting(s) || time <= 0) return;
  const away = s.at - s.to, part = Math.min(loss, 0.9999), slow = part * pace, turn = pace * Math.sqrt(1 - part * part);
  const e = Math.exp(-slow * time), c = Math.cos(turn * time), n = Math.sin(turn * time) / turn;
  s.at = s.to + e * (away * c + (s.speed + slow * away) * n);
  s.speed = e * (s.speed * c - (slow * s.speed + pace * pace * away) * n);
  if (s.at >= stop) { s.at = stop; s.speed = 0; if (s.to >= stop) s.to = stop; }
  if (Math.abs(s.at - s.to) < near && Math.abs(s.speed) < near * pace) { s.at = s.to; s.speed = 0; }
}
