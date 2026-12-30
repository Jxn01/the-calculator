// The two textures of chance: evenly spread offsets for the rays, and the grain of the materials.

/** A small generator with a seed, so that every picture has the same grain. */
function dice(seed: number): () => number {
  let a = seed;
  return () => {
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export const SPREAD = 64;

/** A square of ranks in which neighbours differ as much as they can (void and cluster), so that few samples look like fine grain instead of clumps. */
export function spread(): Float32Array {
  const n = SPREAD, count = n * n, roll = dice(7);
  const reach = 7, weight = new Float32Array((2 * reach + 1) ** 2);
  for (let y = -reach; y <= reach; y++) for (let x = -reach; x <= reach; x++) weight[(y + reach) * (2 * reach + 1) + x + reach] = Math.exp(-(x * x + y * y) / 4.5);
  const set = new Uint8Array(count), energy = new Float32Array(count);
  const flip = (at: number, on: boolean): void => {
    set[at] = on ? 1 : 0;
    const cx = at % n, cy = (at - cx) / n, sign = on ? 1 : -1;
    for (let y = -reach, k = 0; y <= reach; y++) {
      const row = ((cy + y + n) % n) * n;
      for (let x = -reach; x <= reach; x++, k++) energy[row + ((cx + x + n) % n)]! += sign * weight[k]!;
    }
  };
  const find = (on: number): number => {  // the tightest cluster among the set ones, or the largest void among the others
    let best = -1, value = on ? -Infinity : Infinity;
    for (let i = 0; i < count; i++) if (set[i] === on && (on ? energy[i]! > value : energy[i]! < value)) { value = energy[i]!; best = i; }
    return best;
  };
  const start = count >> 4;
  for (let placed = 0; placed < start;) { const at = Math.floor(roll() * count); if (!set[at]) { flip(at, true); placed++; } }
  for (let i = 0; i < 4 * start; i++) {
    const from = find(1); flip(from, false);
    const to = find(0); flip(to, true);
    if (from === to) break;
  }
  const rank = new Float32Array(count), first = set.slice();
  for (let r = start - 1; r >= 0; r--) { const at = find(1); rank[at] = r; flip(at, false); }
  for (let i = 0; i < count; i++) if (first[i]) flip(i, true);
  for (let r = start; r < count; r++) { const at = find(0); rank[at] = r; flip(at, true); }
  return rank.map((r) => (r + 0.5) / count);
}

export const GRAIN = 256;

/** Blurs a square that repeats, with three passes of a running mean. */
function blur(field: Float32Array, radius: number): Float32Array {
  const n = GRAIN;
  let from: Float32Array = field, to: Float32Array = new Float32Array(n * n);
  for (let pass = 0; pass < 6; pass++) {
    const step = pass & 1 ? n : 1, other = pass & 1 ? 1 : n;
    for (let line = 0; line < n; line++) {
      let sum = 0;
      for (let k = -radius; k <= radius; k++) sum += from[line * other + ((k + n) % n) * step]!;
      for (let k = 0; k < n; k++) {
        to[line * other + k * step] = sum / (2 * radius + 1);
        sum += from[line * other + ((k + radius + 1) % n) * step]! - from[line * other + ((k - radius + n) % n) * step]!;
      }
    }
    [from, to] = [to, from === field ? new Float32Array(n * n) : from];
  }
  const mean = from.reduce((a, b) => a + b, 0) / from.length;
  const size = Math.sqrt(from.reduce((a, b) => a + (b - mean) ** 2, 0) / from.length);
  return from.map((v) => (v - mean) / size);
}

/** Four bytes a texel: the slope of a fine grain in x and y, soft clouds, and the height of the grain. */
export function grain(): Uint8Array {
  const n = GRAIN, roll = dice(11), noise = (): Float32Array => { const f = new Float32Array(n * n); for (let i = 0; i < f.length; i++) f[i] = roll() - 0.5; return f; };
  const fine = blur(noise(), 1), clouds = blur(noise(), 9), out = new Uint8Array(n * n * 4);
  const byte = (v: number): number => Math.round(Math.min(1, Math.max(0, v * 0.17 + 0.5)) * 255);
  for (let y = 0; y < n; y++) {
    for (let x = 0; x < n; x++) {
      const at = y * n + x;
      out[at * 4] = byte(fine[y * n + (x + 1) % n]! - fine[y * n + (x + n - 1) % n]!); out[at * 4 + 1] = byte(fine[((y + 1) % n) * n + x]! - fine[((y + n - 1) % n) * n + x]!);
      out[at * 4 + 2] = byte(clouds[at]!); out[at * 4 + 3] = byte(fine[at]!);
    }
  }
  return out;
}
