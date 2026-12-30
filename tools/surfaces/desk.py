"""The top of an old school desk: scanned pine (CC0, Poly Haven, coated_pine), and what pupils have done to it."""
import sys, time
from common import *

PINE = SCANS + "coated_pine/"
G = Ground(-200, 200, -120, 120, .1); H, W = G.shape
CENTRE, TILT = (500, 352), .034  # millimetres in the scan, and how far the calculator lies askew to the grain
start = time.time()


def plain(it, down=78):
    """Without the second knot of the scan. It lies on the right edge, where the desk is mirrored, and two halves of a knot make a face. Wood from further down covers it."""
    across, up = G.x0 + (np.arange(W) + .5) * G.mm, G.y1 - (np.arange(H) + .5) * G.mm; rows = round(down / G.mm); top = slice(0, H - rows)
    share = ramp(1.12, .8, np.hypot((across[None, :] - 200) / 62, (up[top, None] - 58) / 40)).astype(np.float32)
    if it.ndim == 3: share = share[..., None]
    out = it.copy(); out[top] = it[top] * (1 - share) + it[rows:] * share; return out


def scan(name, mode="RGB"):
    k = 8192 / 740; c, s = np.cos(TILT), np.sin(TILT); im = Image.open(PINE + name).convert(mode); m = G.mm * k
    x0, y0 = CENTRE[0] * k, CENTRE[1] * k
    return plain(np.asarray(im.transform((W, H), Image.AFFINE, (m * c, -m * s, x0 - m * (c * W / 2 - s * H / 2), m * s, m * c, y0 - m * (s * W / 2 + c * H / 2)), Image.BICUBIC), np.float32) / 255)


col = linear(scan("diff-8k.jpg")); nor = scan("nor_gl-8k.jpg") * 2 - 1; rough = scan("rough-8k.jpg", "L"); disp = scan("disp-8k.jpg", "L")
slope = np.stack([-nor[..., 0], -nor[..., 1]], -1) / np.maximum(nor[..., 2:], .3) * .24; open_ = np.zeros((H, W), np.float32)
grey = col.mean(-1); base = nd.gaussian_filter(grey, 60); fine = grey / nd.gaussian_filter(grey, 6); streak = np.clip(grey / nd.gaussian_filter(grey, (25, 60)), .3, 2); pores = ramp(.95, .72, fine)
print("mean of the scan", col.reshape(-1, 3).mean(0), "rough", rough.mean(), "slope", slope.std())
# Lighter and yellower: varnish over beech and pine as schools had it. The dark stays dark, so the contrast is a little less than it was.
# Only as one would develop a photograph of it: brighter, and yellower, because schools had pine and beech under a clear coat. Its own light and dark stay as they are.
v = np.clip(screen(col) * 1.9, 0, None); v = np.where(v > .78, .78 + .22 * np.tanh((v - .78) / .22), v); l = v @ np.array([.4, .6, 0], np.float32)
# Its bright streaks are bare wood under a rough coat. Under a thick one they are hardly brighter than what is around them, and the dark ones a little less dark.
ratio = l / np.maximum(nd.gaussian_filter(l, (14, 40)), .05); calm = np.where(ratio > 1, 1 + .15 * np.tanh((ratio - 1) / .15 * .4), ratio ** .84); v = v * (calm / np.maximum(ratio, .05))[..., None]; l = l * calm / np.maximum(ratio, .05)
v = np.dstack([.80 * v[..., 0] + .20 * l * 1.25, .72 * v[..., 1] + .28 * l * 1.12, .36 * v[..., 2] + .66 * l ** 1.45]); v[..., 1] = np.minimum(v[..., 1], v[..., 0] * (.80 - .05 * ramp(.6, 1., v[..., 0]))); col = linear(np.clip(v, 0, 1) * np.array([.965, 1.055, .98], np.float32))
bare = np.array([.63, .42, .185], np.float32); dirt = np.array([.035, .024, .016], np.float32)  # wood without its varnish, and what gathers in it
x = (G.x0 + (np.arange(W) + .5) * G.mm).astype(np.float32)[None, :]; y = (G.y1 - (np.arange(H) + .5) * G.mm).astype(np.float32)[:, None]
# The knot: its cracks are open and dark, not filled and pale as they are in the scan. The filler is greyer than any wood in there.
knot = ramp(1.15, .85, np.hypot((x + 102) / 21, (y - 21) / 19)); filler = knot * ramp(6.3, 5.1, nd.gaussian_filter(col[..., 0], 1) / np.maximum(nd.gaussian_filter(col[..., 2], 1), 1e-3))
col *= (1 - filler)[..., None] + filler[..., None] * np.array([.2, .17, .16], np.float32); del knot, filler
fibre = disp - nd.gaussian_filter(disp, 9); fibre = np.clip(fibre / fibre.std(), -3, 3); torn = nd.gaussian_filter1d(fibre, 5, axis=1); torn /= torn.std(); grain = .62 * torn + .35 * noise((H, W), 60, 2.4, 1); soft = clouds((H, W), 90, 3)


def paint(at, to, share):
    share = np.clip(share, 0, 1)[..., None]; col[at] = col[at] * (1 - share) + np.asarray(to, np.float32) * share


# 1. Where elbows lay for thirty years the varnish is thin, then gone: first on what stands out, along the grain, and the open wood has gone grey.
for (cx, cy, rx, ry, much) in ((-98, -58, 62, 30, 1.), (104, -66, 48, 24, .85), (-60, 78, 40, 13, .5), (150, 40, 34, 26, .6)):
    d = ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2; field = much * np.exp(-d) * 1.9 - 1.05 + .34 * grain + .3 * soft - .8 * pores
    gone = ramp(-.32, .42, field) * .92; thin = ramp(-.9, .0, field) * .35
    paint(np.s_[:, :], bare * (.36 + .52 * np.clip(streak, 0, 1.5) ** .8)[..., None] * np.array([.97, .96, .95], np.float32), gone * .8); col *= (1 + .16 * thin * (1 - gone))[..., None]
    rough = np.clip(rough + .28 * gone - .06 * thin, 0, 1); edge = np.exp(-((field + .1) / .16) ** 2) * .12; col *= (1 - edge)[..., None]
    open_ = np.maximum(open_, gone); g = np.gradient(nd.gaussian_filter(gone, 1.2)); slope[..., 0] += -.10 * g[1] / G.mm * .5; slope[..., 1] += .10 * g[0] / G.mm * .5
# Varnish fills what is fine and lies in slow waves of its own; only where it is gone the wood is as rough as it grew.
own = slope.copy(); slow = np.stack([nd.gaussian_filter(slope[..., i], 7) for i in (0, 1)], -1); wave = np.gradient(clouds((H, W), 45, 61)); slope = slow * .8 + (own - slow) * (.14 + .86 * nd.gaussian_filter(open_, 2))[..., None]
slope[..., 0] += .16 * wave[1] / wave[1].std() * .05; slope[..., 1] += .16 * wave[0] / wave[0].std() * .05; del own, slow, wave
# The pores of the wood itself, finer than the scan has them: short dark dashes along the grain, close together in the late wood.
dash = ramp(1.1, 2.3, noise((H, W), 13, .8, 43)) * ramp(-1.2, .8, noise((H, W), 160, 5, 44)); col *= (1 - .34 * dash)[..., None]; slope[..., 1] += .10 * (np.roll(dash, 1, 0) - np.roll(dash, -1, 0)); rough = np.clip(rough + .12 * dash, 0, 1)
fleck = ramp(1.5, 2.6, noise((H, W), 26, 1.1, 41)) * ramp(-.6, .9, noise((H, W), 90, 40, 42)); col *= (1 - .30 * fleck)[..., None]
print("worn", round(time.time() - start, 1))

# 2. Dirt lies in the pores, more of it where hands are, and a film that was never wiped away whole.
film = ramp(-.6, 1.5, clouds((H, W), 160, 9)); col *= (1 - .12 * pores * film)[..., None]; col *= 1 - film[..., None] * np.array([.05, .07, .10], np.float32)

high = np.zeros((H, W), np.float32)  # what is cut or pressed in, millimetres
bend = (.05 * noise((H, W), 30, 14, 31) + .02 * noise((H, W), 9, 3, 33), .05 * noise((H, W), 30, 14, 32) + .02 * noise((H, W), 9, 3, 34))


def carve(lines, wide, deep, age, ink=None, seed=0):
    """Cuts of a knife. age: 0 fresh and pale, 1 black with dirt. ink: somebody has gone over it with a pen."""
    for i, line in enumerate(lines):
        r = np.random.default_rng(seed * 100 + i); line = np.asarray(line)
        across = np.abs(np.gradient(line[:, 1])).sum() / (np.abs(np.gradient(line, axis=0)).sum() + 1e-6)  # across the grain it tears more
        at, d, t = G.near(line, wide * 2.4, bend)
        w = wide * (.62 + .5 * np.sin(np.pi * np.clip(t * .94 + .05, 0, 1)) ** .5 + .07 * np.interp(t, np.linspace(0, 1, 12), r.normal(0, 1, 12))) / 2; w = np.maximum(w, .1)
        u = d / w - (.02 + .05 * across) * np.clip(torn[at], -1.2, 2.2) * ramp(.3, .8, d / w); inside = ramp(1.12, .86, u); v = np.clip(1 - u, 0, 1); cut = deep * r.uniform(.75, 1.15) * v ** .8 * (1 + .1 * grain[at])
        chip = ramp(1.5, 1.05, u + .26 * noise(d.shape, 5, 3, seed * 7 + i) + .2 * grain[at]) * (1 - inside)  # the varnish has jumped off along the edge
        paint(at, bare * (.55 + .4 * streak[at])[..., None], chip * (.42 - .28 * age))
        wall = np.array([.50, .30, .115], np.float32) * (1.12 - .34 * age) * (.72 + .3 * streak[at] + .08 * noise(d.shape, 14, 1.6, seed + i))[..., None]; paint(at, wall, inside * .97)
        full = .42 if wide < .8 else .24; deepest = ramp(.62 - .16 * age - full, 1.02 - .1 * age - full, v + .09 * noise(d.shape, 16, 6, seed + i + 3) + .05 * torn[at]); paint(at, dirt * 1.6, inside * deepest * (.66 + .3 * age))
        if ink is not None: paint(at, ink, inside * ramp(.3, .75, v + .12 * soft[at]) * .7)
        high[at] = np.minimum(high[at], -cut); lip = .018 * np.exp(-((u - 1.15) / .16) ** 2) * (.5 + .5 * across); high[at] += lip * (cut == 0)
        rough[at] = rough[at] * (1 - inside) + .8 * inside


def pen(lines, wide, colour, strong=.9, press=.02, seed=0, skip=.5):
    """A ballpoint: it presses a groove, skips over pores, and starts and ends with a blot now and then."""
    for i, line in enumerate(lines):
        r = np.random.default_rng(seed * 100 + i); at, d, t = G.near(line, wide * 2, (bend[0] * .25, bend[1] * .25)); n = max(3, len(line) // 14)
        flow = np.interp(t, np.linspace(0, 1, n), np.clip(r.normal(.9, .22, n), .25, 1.1)); w = wide / 2 * (.85 + .2 * flow)
        on = ramp(w * 1.25, w * .7, d) * flow * strong * (1 - skip * pores[at]) * np.clip(1.05 + .16 * noise(d.shape, 3, 2, seed + i), 0, 1.2)
        paint(at, colour, on); high[at] -= press * np.exp(-(d / (w * .9)) ** 2)


def pencil(lines, wide, strong=.5, seed=0):
    for i, line in enumerate(lines):
        at, d, t = G.near(line, wide * 2.5, (bend[0] * .2, bend[1] * .2)); tooth = np.clip(.55 + .5 * noise(d.shape, 2.4, 1.6, seed + i) + .35 * (fine[at] - 1) * 4, 0, 1)
        paint(at, (.075, .072, .07), ramp(wide * .75, wide * .25, d) * min(strong * 1.45, .95) * tooth); high[at] -= .008 * np.exp(-(d / wide) ** 2); rough[at] -= .08 * ramp(wide, 0, d)


BLUE, BLACK, RED = (.028, .045, .21), (.018, .018, .024), (.36, .025, .02)
arc = lambda cx, cy, r, a, b, n=40: [(cx + r * np.cos(t), cy + r * np.sin(t)) for t in np.linspace(a, b, n)]

# 3. The carvings. The S that every school has, right above.
def cool(x0, y0, k, turn):
    c, s = np.cos(turn), np.sin(turn); f = lambda pts: np.vstack([curve([(x0 + k * (px * c - py * s), y0 + k * (px * s + py * c)) for px, py in pts[i:i + 2]]) for i in range(len(pts) - 1)])
    return [f([(0, 6), (-2, 4.4), (-2, 2.2), (0, .4), (0, -2.2)]), f([(0, 6), (2, 4.4), (2, 2.3)]), f([(0, 4.4), (0, 2.2), (2, .4), (2, -2.2), (0, -3.8)]), f([(-2, .4), (-2, -2.2), (0, -3.8)]), f([(-2, .4), (-1.1, 1.2)]), f([(2, 2.2), (1.1, 1.3)])]
carve(cool(73, 41, 2.75, -.09), 1.5, .6, .8, seed=1)
# The house that is drawn without lifting the knife, and a cube. No names, letters, years or signs: somebody would ask whose they are.
def cut(points, way, seed):
    p = np.array(points, float) + np.random.default_rng(seed).normal(0, .28, (len(points), 2)); return [curve([p[a], p[b]]) for a, b in zip(way, way[1:])]
carve(cut([(-122.5, 47), (-112.8, 46.6), (-112.4, 55.8), (-122, 56.2), (-117.2, 62.6)], (0, 1, 2, 3, 0, 2, 4, 3, 1), 5), 1.25, .52, .9, seed=5)
cube = [(108, 55), (116.6, 55.3), (116.4, 63.6), (107.8, 63.4), (112.2, 58.9), (120.6, 59.2), (120.5, 67.4), (112, 67.3)]
carve(cut(cube, (0, 1, 2, 3, 0, 4, 5, 6, 7, 4), 6) + sum((cut(cube, w, 6) for w in ((1, 5), (2, 6), (3, 7))), []), .95, .4, .6, seed=6)
# Days counted in cuts, near the case.
for g in range(3): carve([curve([(-71 + 12.4 * g + 2.3 * i + rng.normal(0, .22), 13 + rng.normal(0, .5)), (-71.4 + 12.4 * g + 2.3 * i + rng.normal(0, .3), 5.3 + rng.normal(0, .5))]) for i in range(4 if g < 2 else 3)] + ([curve([(-73 + 12.4 * g, 6.6), (-62.4 + 12.4 * g, 11.9)])] if g < 2 else []), .62, .34, .95 - .12 * g, seed=10 + g)
carve(write("?", 52, 70, 8, -.1, seed=8), .8, .22, .9, seed=8)
print("carved", round(time.time() - start, 1))

# 4. What was written for the next test, in three hands.
pen(write("a²+b²=c²", 47, 6, 4.6, .05, .12, seed=20), .5, BLUE, .86, seed=20)
pen(write("sin30°=1/2", 50, -3.4, 3.7, .03, .16, seed=21), .42, BLUE, .8, seed=21)
pen(write("7x8=56", -72, -29, 5.2, -.06, .05, seed=22), .55, BLACK, .82, seed=22); pen([curve([(-73, -31), (-60, -31.6), (-48, -31.8)]), curve([(-72, -32), (-56, -32.3)])], .5, BLACK, .75, seed=23)
pencil(write("√2=1,4142", -112, -8, 5, .04, .1, seed=24), .5, .62, seed=24); pencil(write("π=3,1415926", -118, -17.5, 4.4, .02, .1, seed=25), .45, .5, seed=25)
pencil(write("6x7=?", 62, -63, 5, -.04, .1, seed=26), .5, .55, seed=26); pen(write("42", 80.5, -64, 6, .05, .05, seed=27), .6, RED, .8, seed=27)
# Noughts and crosses, played twice.
def game(cx, cy, k, turn, marks, colour, seed):
    r = np.random.default_rng(seed); c, s = np.cos(turn), np.sin(turn); f = lambda pts: [(cx + k * (px * c - py * s) + r.normal(0, .045), cy + k * (px * s + py * c) + r.normal(0, .045)) for px, py in pts]
    lines = [curve(f([(-1.5, .5), (0, .54), (1.55, .48)])), curve(f([(-1.5, -.5), (0, -.47), (1.5, -.54)])), curve(f([(-.5, 1.5), (-.46, 0), (-.52, -1.5)])), curve(f([(.5, 1.52), (.52, 0), (.47, -1.5)]))]
    for i, m in enumerate(marks):
        px, py = i % 3 - 1 + r.normal(0, .05), 1 - i // 3 + r.normal(0, .05)
        if m == "x": lines += [curve(f([(px - .3, py + .3), (px + .3, py - .28)])), curve(f([(px + .3, py + .3), (px - .3, py - .3)]))]
        if m == "o": lines.append(curve(f([(px + .28 * np.cos(t), py + .3 * np.sin(t)) for t in np.linspace(1.4, 7.9, 9)])))
    pen(lines, .5, colour, .85, seed=seed)
game(-61, 48, 5.2, .08, "xo.ox..ox", BLUE, 30); game(118, 14, 4.2, -.12, "o.xxo.x.o", BLACK, 31)
pen([curve(arc(-90, 58, r, a, a + 5.9, 14)) for r, a in ()], .5, BLUE, seed=33)
r = np.random.default_rng(34); go = np.linspace(0, 21, 90); wob = lambda k, by: by * np.interp(go, np.linspace(0, 21, k), r.normal(0, 1, k))
far = .3 + .5 * go + wob(15, .34) + .5 * np.sin(go * .31); spiral = np.stack([-108 + 1.12 * far * np.cos(go + wob(12, .09)) + wob(6, .5), -54 + .86 * far * np.sin(go + .16) + wob(6, .5)], 1); pen([curve(spiral)], .5, BLUE, .78, seed=34)
r = np.random.default_rng(35)  # squares filled in while somebody talked
for i in range(4):
    for j in range(4):
        x0, y0 = 128 + 3.4 * i, -26 - 3.4 * j
        if (i + j) % 2: pen([curve([(x0 + r.normal(0, .12), y0 - .35 * k + r.normal(0, .06)), (x0 + 3.2 + r.normal(0, .15), y0 - .35 * k + r.normal(0, .06))]) for k in range(10)], .36, BLACK, .72, .01, seed=200 + i * 9 + j)
pen([curve([(128 + 3.4 * i, -25.6), (128.1 + 3.4 * i, -39.8)]) for i in range(5)] + [curve([(127.7, -26 - 3.4 * i), (142, -26.1 - 3.4 * i)]) for i in range(5)], .42, BLACK, .8, seed=36)
print("written", round(time.time() - start, 1))

# 5. The compass: holes in a heap, and half a circle scratched through the varnish.
r = np.random.default_rng(40)
for i in range(58):
    cx, cy = (52 + r.normal(0, 4.2), 27 + r.normal(0, 3)) if i < 40 else (r.uniform(-140, 140), r.uniform(-78, 78)); w = r.uniform(.16, .42); at = G.box(cx - 2, cx + 2, cy - 2, cy + 2); a, b = G.grid(at); d = np.hypot(a - cx, b - cy) / w
    paint(at, bare, ramp(1.9, 1.2, d) * .45); paint(at, dirt, ramp(1.05, .55, d) * .96); high[at] -= .5 * ramp(1.1, .1, d); high[at] += .05 * np.exp(-((d - 1.35) / .25) ** 2)
def scrape(line, wide, strong, seed):
    at, d, t = G.near(line, .8, (bend[0] * .3, bend[1] * .3)); on = ramp(wide, wide * .3, d) * strong * np.clip(.75 + .5 * noise(d.shape, 8, 2, seed), 0, 1.1) * ramp(0, .03, t) * ramp(1, .93, t); paint(at, bare * 1.12, on); high[at] -= .05 * np.exp(-(d / wide) ** 2); rough[at] += .2 * on
scrape(curve(arc(98, -36, 21, .5, 3.9, 30)), .16, .8, 41); scrape(curve(arc(98, -36, 21.25, .6, 2.6, 24)), .12, .5, 42)
for i in range(150):  # keys, buckles, rulers: long and short, most of them faint
    cx, cy, a, long_ = r.uniform(-195, 195), r.uniform(-115, 115), r.normal(.25, .55) + (r.random() < .22) * 1.3, min(4 + r.exponential(9), 62); u = np.array([np.cos(a), np.sin(a)]) * long_ / 2; bow = r.normal(0, .035) * long_
    scrape(curve([(cx - u[0], cy - u[1]), (cx - u[1] * bow / long_, cy + u[0] * bow / long_), (cx + u[0], cy + u[1])]), r.uniform(.07, .17), min(.18 + r.exponential(.25), .95), 300 + i)
for i in range(70):  # dents: the grain is pressed shut, dirt has caught in some
    cx, cy, w = r.uniform(-195, 195), r.uniform(-115, 115), r.uniform(.3, 1.5); at = G.box(cx - 5, cx + 5, cy - 5, cy + 5); a, b = G.grid(at); turn = r.uniform(0, 3); q = np.hypot((a - cx) * np.cos(turn) + (b - cy) * np.sin(turn), ((b - cy) * np.cos(turn) - (a - cx) * np.sin(turn)) * r.uniform(1.2, 3)) / w + .12 * noise((b.shape[0], a.shape[1]), 8, 5, 500 + i)
    high[at] -= .14 * w * ramp(1.1, .1, q); col[at] *= (1 - r.uniform(.05, .35) * ramp(1.1, .4, q))[..., None]
# 6. The ink that ran out: soaked in along the grain, with a dark rim where it dried. And a ring from a glass.
def blot(cx, cy, size, colour, strong, seed):
    """Ink that stood on the varnish: tension keeps its edge round, it dries darkest there, and it creeps a hair along open grain."""
    at = G.box(cx - size * 1.9, cx + size * 1.9, cy - size * 1.9, cy + size * 1.9); px, py = G.grid(at); shape = (py.shape[0], px.shape[1]); a = np.arctan2(py - cy, px - cx); r = np.random.default_rng(seed)
    edge = 1 + min(1, .25 + size / 8) * sum(r.normal(0, .13 / k ** .8) * np.cos(k * a + r.uniform(0, 6.28)) for k in range(2, 8)); u = np.hypot(px - cx, (py - cy) * 1.12) / (size * .8 * edge) + (.035 * noise(shape, 9, 5, seed) + .03 * pores[at]) * min(1, size / 3)
    inside = ramp(1.02, .97, u); rim = np.exp(-((u - .95) / .045) ** 2); body = .74 + .1 * clouds(shape, 40, seed + 1) + .12 * pores[at]
    paint(at, colour, inside * np.clip(body + .3 * rim, 0, 1) * strong * 1.1); rough[at] += .1 * inside * (1 - rim)

blot(-83, -47, 6.2, (.012, .02, .085), .82, 50); blot(-73.5, -52.5, 1.5, (.012, .02, .085), .8, 53); blot(-93.5, -43.6, .9, (.012, .02, .085), .8, 56); blot(61, 55.5, 1.1, (.16, .012, .012), .7, 59)
at = G.box(80, 160, -10, 80); a, b = G.grid(at); ring = np.abs(np.hypot(a - 124, b - 41) - 31 - .3 * noise((b.shape[0], a.shape[1]), 80, 80, 61)); col[at] *= (1 - .30 * np.exp(-(ring / .8) ** 2) * ramp(-.9, .6, soft[at] + .3) - .05 * (np.hypot(a - 124, b - 41) < 31))[..., None]
print("pricked", round(time.time() - start, 1))

# 7. Relief: the scan's own, and what was cut in; and in every cut the light comes from less of the room.
smooth = nd.gaussian_filter(high, .6); g = np.gradient(smooth); slope[..., 0] += g[1] / G.mm; slope[..., 1] -= g[0] / G.mm
hollow = np.clip(nd.gaussian_filter(high, 5) - high, 0, 1); col *= (1 - .30 * np.clip(hollow / .3, 0, 1))[..., None]
rough = np.clip(rough, 0, 1)
np.savez(BAKED + "desk.npz", col=np.clip(col, 0, 1).astype(np.float16), slope=np.clip(slope, -1.5, 1.5).astype(np.float16), rough=rough.astype(np.float16))
print("desk", round(time.time() - start, 1), "s")
