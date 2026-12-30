// A key on a rubber dome, and the finger that presses it. In millimetres, milliseconds and grams, so forces are in newtons and speeds in metres a second.
// The figures are those of measured things: the rubber dome of a keyboard's key, and fingertips that tap.

import { DEPTH } from "./layout.ts";

/** What the dome pushes back with, on the way down and on the way up, at every NODE of its travel. A key at rest stands on the second. */
const DOWN = [0, 0.26, 0.49, 0.6, 0.52, 0.41, 0.34, 0.42, 0.48, 0.5], BACK = [0, 0.065, 0.275, 0.345, 0.375, 0.27, 0.16, 0.31, 0.39, 0.42], NODE = 0.426;
/** From one of the two curves to the other in so much travel. */
const BEND = 0.11;
/** How deep a key goes. */
export const GROUND = DEPTH.travel;
/** One step in time. */
export const STEP = 0.04;

/** The stops: hard plastic at the four corners, below and above. */
const STIFF = 40, LOSS = 1.5;
/** How the dome holds a key level, and how the guide rubs: the part of a movement that is lost in a millisecond. */
const LEVEL = 6.3, RUB = 0.03, RUB_TURN = 0.5, GUIDE = 0.3;
/** A key that leans on its guide with less than this speed stays there. */
const LEANT = 0.05;
/** So far from a stop nothing can reach it in one step. */
const NEAR = 0.08;

/** A fingertip: its share of the finger's mass; its pulp, which gets stiffer the more it is pressed and lets most of that go again. And the muscle: with what it comes, how hard it presses, holds, and pulls away. */
const TIP = { mass: 9.6, soft: 0.25, stiffer: 2.48, quick: 0.82, fades: 0.3, comes: 0.3, push: 0.85, holds: 1, away: -0.25 };
/** A stroke takes its time: it begins with so many millimetres over that time; the muscle needs such a share of it to press, and to let go; and it holds back a finger that moves, the more the slower the stroke is meant to be. */
const COMES = 5, LOADS = 0.12, LETS = 0.5, BRAKE = 0.125;
/** And so much of that brake is left for a finger in the greatest hurry. A finger that was gone before the blow has this much calm at most when it lets go. */
const HASTE = 0.75, GONE = 0.9;
/** After the blow the muscle finds the force it holds with. */
const EASE = 18;
/** A touch is told when the finger is pressed on by so much already. */
const TOUCH = 0.4;

/** A corner on the ground, the key against its guide, a corner on the upper stop. */
export interface Blow { what: "ground" | "side" | "top"; /** Milliseconds since the last press, or since it was let go if that is later. */ at: number; /** Metres a second. */ speed: number; /** Where on the key, from its middle. */ x: number; y: number }

/** The dome's force at a depth, when it is by so much on the curve of the way down. */
export function rubber(depth: number, taken: number): number {
  const at = Math.max(0, Math.min(8.999, depth / NODE + 1)), i = Math.floor(at), f = at - i, back = BACK[i]! + (BACK[i + 1]! - BACK[i]!) * f;
  return back + (DOWN[i]! + (DOWN[i + 1]! - DOWN[i]!) * f - back) * taken;
}
/** On which curve it is after a little more of the way: 1 is the way down. */
export const bent = (taken: number, way: number): number => Math.min(1, Math.max(0, taken + way / BEND));

export class Key {
  /** How deep it is, and how it leans: how much deeper it is a millimetre further to the right, and further up. And how fast. */
  z = 0; p = 0; q = 0; vz = 0; vp = 0; vq = 0;
  readonly mass: number; readonly turnX: number; readonly turnY: number;
  still = true;
  /** While a blow is told: how much of the time that is just passing had gone by, in milliseconds. */
  gone = 0;
  /** Whether it has been on the ground, with any of its corners, since the finger came. */
  hit = false;
  /** How fast the last finger landed. */
  landed = 0;
  heard: ((b: Blow) => void) | null = null;
  private taken = 0;
  /** The finger: whether it is there, whether it wants down (1) or up (−1) and how far the muscle is with it; where it is and how fast; its pulp. */
  private near = false; private wants = 1; private will = 0; private tip = 0; private vt = 0; private x = 0; private y = 0; private pulp = 0; private quick = 0; private time = 60; private calm = 1; private next: { x: number; y: number; time: number; calm: number } | null = null;
  private left = Infinity; private over = 0; private clock = 0;
  private met = new Uint8Array(8);
  readonly w: number; readonly h: number; private readonly mostP: number; private readonly mostQ: number; private readonly side: number;

  /** Half its width and height, and how it may lean: so steeply, and so deep at the edge. */
  constructor(w: number, h: number, slope: number, side: number) {
    this.w = w; this.h = h; this.side = side;
    this.mass = 0.5 + 0.0045 * 4 * w * h;
    this.turnX = this.mass * w * w / 2.5; this.turnY = this.mass * h * h / 2.5;
    this.mostP = Math.min(slope, side / w); this.mostQ = Math.min(slope, side / h);
  }

  /**
   * A finger comes, at a place seen from the middle, and means to be on the ground in about so many milliseconds. Every stroke is a whole one: it goes
   * to the ground even if the finger is gone before, and a finger that comes while the key is still low takes it on once it has risen half the way.
   * Calm: 1 for a finger that has all the time it wants, less for one that taps so fast that it hardly waits for the dome.
   */
  press(x: number, y: number, time: number, calm = 1): void {
    this.left = Infinity; this.still = false;
    if (this.near && (this.wants > 0 || this.z > GROUND / 2)) { this.next = { x, y, time, calm }; return; }
    this.next = null; this.near = true; this.hit = false; this.wants = 1; this.will = TIP.comes; this.time = time; this.calm = calm; this.x = x; this.y = y; this.clock = 0;
    this.vt = this.landed = COMES / time; this.tip = this.z + this.p * x + this.q * y + TOUCH;
    this.pulp = TIP.soft * (Math.exp(TIP.stiffer * TOUCH) - 1); this.quick = this.pulp * TIP.quick / 2;
  }

  /** The finger slides. Gives whether it is somewhere else now. */
  move(x: number, y: number): boolean {
    const { next } = this;
    if (next ? x === next.x && y === next.y : x === this.x && y === this.y) return false;
    if (next) { next.x = x; next.y = y; }
    else { this.x = x; this.y = y; if (this.near) this.still = false; }
    return true;
  }
  /** In so many milliseconds the finger wants up again. */
  lift(after: number): void { this.left = after; this.still = false; }

  /** One like it, in the same state, that nobody listens to. */
  copy(): Key {
    const k = Object.assign(Object.create(Key.prototype) as Key, this);
    k.met = this.met.slice(); k.heard = null;
    return k;
  }

  /** Lets time pass. */
  run(ms: number): void {
    if (this.still) return;
    this.over += ms;
    for (;;) {
      this.over -= this.go(Math.floor(this.over / STEP + 0.5)) * STEP;
      const { next, left } = this;
      if (this.still) this.over = 0;
      if (!next || this.wants > 0 || this.z > GROUND / 2) return;
      this.near = false; this.press(next.x, next.y, next.time, next.calm); this.left = left;
    }
  }


  /** Takes so many steps, or fewer if it comes to rest. All of it is in variables of its own: a press must cost next to nothing. */
  private go(steps: number): number {
    const { w, h, met, mass, turnX, turnY, mostP, mostQ, side, next, x: fx, y: fy } = this, { mass: heavy } = TIP, { time } = this, { exp, max, min, abs, sign } = Math;
    let { z, p, q, vz, vp, vq, taken, near, wants, will, tip, vt, pulp, quick, left, clock, hit } = this, n = 0, rests = false, calm = min(this.calm, next?.calm ?? 1);
    while (n < steps && !rests && !(next && wants < 0 && z <= GROUND / 2)) {
      // Hard stops need small steps. In the air between them three of these are one.
      const lean = abs(p) * w + abs(q) * h, close = z - lean < NEAR || z + lean > GROUND - NEAR, dt = close ? STEP : 3 * STEP;
      if (!close && n + 3 > steps) break;
      n += close ? 1 : 3; clock += dt; left -= dt;
      if (wants > 0 && hit && (left <= 0 || next)) { wants = -1; clock = 0; }
      taken = bent(taken, vz * dt);
      let f = -rubber(z, taken) - RUB * mass * vz, a = -LEVEL * p - RUB_TURN * turnX * vp, b = -LEVEL * q - RUB_TURN * turnY * vq;

      if (near) {
        const deep = tip - z - p * fx - q * fy, now = deep > 0 ? TIP.soft * (exp(TIP.stiffer * min(deep, 2.2)) - 1) : 0;
        quick += TIP.quick * (now - pulp) - quick * TIP.fades * dt;
        pulp = now;
        const push = deep > 0 ? max(0, pulp * (1 - TIP.quick) + quick) : 0;
        f += push; a += push * fx; b += push * fy;
        will += wants < 0 ? (TIP.away - will) * dt / (LETS * time * calm) : hit ? (TIP.holds - will) * dt / EASE : (TIP.push - will) * dt / (LOADS * time * calm);
        vt += (will - BRAKE * time * (HASTE + (1 - HASTE) * calm) * vt - push) / heavy * dt;
        tip += vt * dt;
        if (wants < 0 && deep < -1) near = false;
      }

      let touching = 0;
      if (!close) met.fill(0);
      else for (let i = 0; i < 4; i++) {
        const x = i & 1 ? w : -w, y = i & 2 ? h : -h, at = z + p * x + q * y, low = at > GROUND, k = low ? i : i + 4;
        if (!low && at >= 0) { met[i] = met[i + 4] = 0; continue; }
        const v = vz + vp * x + vq * y, push = low ? -max(0, STIFF * (at - GROUND) + LOSS * v) : max(0, -STIFF * at - LOSS * v);
        touching++;
        if (low && !hit) { hit = true; if (left <= 0) calm = min(calm, GONE); }
        f += push; a += push * x; b += push * y;
        if (!met[k]) { met[k] = 1; if (abs(v) > 0.01 && this.heard) { this.gone = n * STEP; this.heard({ what: low ? "ground" : "top", at: clock, speed: abs(v), x, y }); } }
      }

      vz += f / mass * dt; vp += a / turnX * dt; vq += b / turnY * dt;
      z += vz * dt; p += vp * dt; q += vq * dt;
      if (abs(p) > mostP) { p = sign(p) * mostP; vp *= abs(vp) * w < LEANT ? 0 : -GUIDE; if (vp && this.heard) { this.gone = n * STEP; this.heard({ what: "side", at: clock, speed: abs(vp) * w / GUIDE, x: sign(p) * w, y: 0 }); } }
      if (abs(q) > mostQ) { q = sign(q) * mostQ; vq *= abs(vq) * h < LEANT ? 0 : -GUIDE; if (vq && this.heard) { this.gone = n * STEP; this.heard({ what: "side", at: clock, speed: abs(vq) * h / GUIDE, x: 0, y: sign(q) * h }); } }
      const corner = (abs(p) * w + abs(q) * h) / side;
      if (corner > 1) { p /= corner; q /= corner; vp *= abs(vp) * w < LEANT ? 0 : GUIDE; vq *= abs(vq) * h < LEANT ? 0 : GUIDE; }

      // Slower than a thousandth of a millimetre in a millisecond at every corner, and nothing left that pushes.
      if (touching && abs(vz) + abs(vp) * w + abs(vq) * h < 4e-4 && abs(f) < 0.02) {
        if (near) rests = wants > 0 && !next && abs(will - TIP.holds) < 0.01 && abs(vt) < 4e-4 && left === Infinity;
        else if (abs(z) < 0.002 && abs(p) * w + abs(q) * h < 0.002) { z = p = q = taken = 0; rests = true; }
      }
    }
    if (rests) { vz = vp = vq = vt = 0; this.still = true; }
    Object.assign(this, { z, p, q, vz, vp, vq, taken, near, wants, will, tip, vt, pulp, quick, left, clock, hit, calm });
    return n;
  }
}
