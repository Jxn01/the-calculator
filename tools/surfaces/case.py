"""The case, its keys and its window after forty years: grain of the mould, yellowed skin, rubbed corners, dirt in every seam. Scuffs and stains are scanned (CC0, Poly Haven, blue_metal_plate)."""
import json, sys, time
from PIL import ImageDraw
from common import *

S = json.load(open(BAKED + "shape.json")); G = Ground(-38, 38, -65.5, 65.5, .05); H, W = G.shape; start = time.time()
x = (G.x0 + (np.arange(W) + .5) * G.mm).astype(np.float32)[None, :]; y = (G.y1 - (np.arange(H) + .5) * G.mm).astype(np.float32)[:, None]
px = lambda mm: mm / G.mm
n = lambda mm, seed, tall=None: noise((H, W), px(mm), px(tall) if tall else None, seed)
c = lambda mm, seed, octaves=4: clouds((H, W), px(mm), seed, octaves)
PLATE = Image.open(SCANS + "blue_metal_plate/diff-8k.jpg").convert("L")


def plate(x0, y0, x1, y1, shape, flat=40, turn=0):
    """A part of the scan, in 1640ths of it, spread over a field; without its slow changes, and with a spread of 1."""
    im = PLATE.crop(tuple(round(v * 8192 / 1640) for v in (x0, y0, x1, y1))); im = im.rotate(turn, expand=True) if turn else im
    a = np.asarray(im.resize((shape[1], shape[0]), Image.LANCZOS), np.float32); a = a - nd.gaussian_filter(a, flat); return np.clip(a / a.std(), -6, 9)


def slab(cx, cy, hx, hy, r): qx, qy = np.abs(x - cx) - hx + r, np.abs(y - cy) - hy + r; return np.minimum(np.maximum(qx, qy), 0) + np.hypot(np.maximum(qx, 0), np.maximum(qy, 0)) - r


def hairs(count, where, long_, wide, strong, seed, turn=None, spread=.5, curl=.05, bunch=0, reach=1.):
    """Fine lines, thrown by chance: where(r) gives a place. The stronger ones lie above. In bunches of so many they lie close together and go one way, each bunch another."""
    k = 3; im = Image.new("L", (W * k, H * k)); d = ImageDraw.Draw(im); r = np.random.default_rng(seed); lines = []
    for i in range(count):
        if bunch and i % bunch == 0: mid, way, power = where(r), r.uniform(0, np.pi), r.lognormal(-.3, .7)
        (a, b), l, t = where(r) if not bunch else mid + r.normal(0, reach, 2), long_ * r.lognormal(0, .7), r.normal(way, spread) if bunch else r.uniform(0, np.pi) if turn is None else r.normal(turn, spread); u = np.linspace(-.5, .5, 9); bow = r.normal(0, curl)
        X, Y = a + l * (u * np.cos(t) - bow * u * u * 4 * np.sin(t)), b + l * (u * np.sin(t) + bow * u * u * 4 * np.cos(t)); lines.append((min(strong * r.lognormal(-.2, .75) * (power if bunch else 1), 1), wide * r.lognormal(0, .35), X, Y))
    for s, w, X, Y in sorted(lines, key=lambda v: v[0]): d.line([(float((p - G.x0) / G.mm * k), float((G.y1 - q) / G.mm * k)) for p, q in zip(X, Y)], fill=int(255 * s), width=max(1, round(w / G.mm * k)))
    return np.asarray(im.resize((W, H), Image.BOX), np.float32) / 255


def dots(count, where, size, seed, squash=.6):
    k = 3; im = Image.new("L", (W * k, H * k)); d = ImageDraw.Draw(im); r = np.random.default_rng(seed)
    for _ in range(count):
        a, b = where(r); w = size * r.lognormal(0, .55); X, Y = (a - G.x0) / G.mm * k, (G.y1 - b) / G.mm * k; t = np.linspace(0, 6.283, 8, endpoint=False) + r.uniform(0, 1); q = w / G.mm * k * r.uniform(squash, 1.1, 8); d.polygon(list(zip((X + q * np.cos(t)).tolist(), (Y + q * np.sin(t)).tolist())), fill=int(255 * min(1, r.lognormal(-.7, .7))))
    return np.asarray(im.resize((W, H), Image.BOX), np.float32) / 255


anywhere = lambda r: (r.uniform(-37, 37), r.uniform(-64, 64)); bx, by = S["body"]
def at_corner(r): i = r.choice(4, p=[.3, .17, .15, .38]); return (1 if i in (1, 3) else -1) * (bx - abs(r.normal(0, 3.4)) + 1), (1 if i < 2 else -1) * (by - abs(r.normal(0, 3.6)) + 1)
def at_edge(r): side = r.random() < .62; t = r.uniform(-1, 1); q = abs(r.normal(0, .9)) - 1; return ((r.choice([-1, 1]) * (bx - q)), t * by) if side else (t * bx, r.choice([-1, 1]) * (by - q))


def over(a, to, share): share = np.clip(share, 0, 1)[..., None]; return a * (1 - share) + np.asarray(to, np.float32) * share


# How far every place is from what matters there.
edge = -slab(0, 0, bx, by, S["corner"]); corner = np.hypot(np.maximum(np.abs(x) - bx + 2.4, 0), np.maximum(np.abs(y) - by + 2.4, 0)); part = np.where(y > 0, np.where(x < 0, 1., .7), np.where(x < 0, .62, 1.15)).astype(np.float32)
glass = slab(*S["display"], 1.7); cells = slab(*S["solar"], .64); slot = slab(*S["slot"], .5); lid = np.abs(y - S["lid"] - .0011 * x)
hole = np.full((H, W), 99., np.float32); under = np.zeros((H, W), np.float32); busy = np.zeros((H, W), np.float32); all_ = np.full((H, W), 1e-9, np.float32)
for i, k in enumerate(S["keys"]):
    cx, cy, hx, hy = k["box"]; d = slab(cx, cy, hx + S["gap"], hy + S["gap"], S["keyCorner"] + S["gap"]); near = d < hole
    hole = np.where(near, d, hole)
    # Between two keys the dirt of the one goes over into that of the other.
    near = np.exp(-np.clip(d, 0, 12) / .4).astype(np.float32); all_ += near; busy += near * k["used"]; under += near * ramp(.7, -1., (y - cy) / hy)
busy /= all_; under /= all_
grime = plate(515, 985, 1235, 1290, (W, H), 60).T[:, ::-1]; scuff = plate(515, 5, 1245, 455, (H, W), 60); rubs = plate(515, 480, 1245, 960, (W, H), 60).T  # stains; streaks; rub marks and hairlines
stain = np.clip(-grime, 0, None); print("ground", round(time.time() - start, 1))

DARK, BROWN, GREY = np.array([.022, .017, .012], np.float32), np.array([.175, .13, .082], np.float32), np.array([.21, .20, .185], np.float32)
high = np.zeros((H, W), np.float32)

# 1. The plastic. Yellowed where light came to it; along edges and corners the yellow skin is rubbed off and the white below it shines.
rub = np.exp(-np.clip(edge, 0, None) / .75) * (.55 + .3 * c(9, 1)) + 1.25 * part * np.exp(-(np.maximum(8.5 - np.hypot(np.maximum(np.abs(x) - bx + 8, 0), np.maximum(np.abs(y) - by + 8, 0)), 0) / 2.6) ** 2 * 1.4)
rub = np.clip(rub + .13 * n(2.2, 3) + .07 * n(.4, 4), 0, 1.3); rub = ramp(.12, 1.15, rub)
old = np.clip(.60 + .16 * c(24, 5) + .10 * (x / 35) - .28 * (y > S["lid"]) - .55 * np.exp(-((x - 27) / 11) ** 2 - ((y + 50) / 13) ** 2), 0, 1.1); old *= 1 - .8 * rub
skin = np.array([.79, .775, .715], np.float32) * (1 - old[..., None] * np.array([.07, .145, .38], np.float32)); skin *= (1 + .008 * c(3, 6) + .012 * n(.3, 7))[..., None]
grain = .0016 * n(.30, 10) + .0021 * n(.13, 11) + .0010 * n(.09, 12); tooth = np.clip(1.15 + .25 * c(9, 13) - 1.05 * rub - .55 * np.exp(-np.clip(hole, 0, None) / 1.3) * busy, .1, 1.5)
rough = .50 + .02 * n(.5, 14) - .16 * rub - .10 * np.exp(-np.clip(hole, 0, None) / 1.4) * busy

# 2. Dirt. A film over all of it, thicker in the grain's pits and where the scan has stains; none where hands polish it.
pits = ramp(-.2, -1.6, n(.27, 10) + .5 * n(.13, 11)); film = np.clip(.10 + .06 * c(18, 20) + .02 * c(3, 22) + .26 * ramp(.4, 2.6, stain) * ramp(.1, 1.3, c(20, 21)), 0, .6)
skin = over(skin, BROWN * 1.6, film * (.45 + .9 * pits) * (1 - .75 * rub))
def packed(e, much, wide, seed, frill=1.):
    """What has settled in a seam: black in the crack itself, then a brown haze that thins out, lies in the pits of the grain and is gone where a nail or a cloth went along."""
    global skin, rough
    e = np.clip(e, 0, None); picked = ramp(-1.5, -.4, c(7, seed) + .45 * c(2, seed + 4, 2)); thick = np.clip(much * (.8 + .4 * c(5, seed + 5)) * (.3 + .7 * picked), 0, 1.6); line = np.exp(-(e / (.09 + .12 * thick)) ** 2) * np.clip(thick + .25, 0, 1.2)
    haze = thick * (.72 * np.exp(-e / (.42 * wide)) + .28 * np.exp(-e / (1.5 * wide))) * (1 + .07 * c(1.6, seed + 6, 3)); specks = frill * haze * (.17 * pits + .05 * ramp(.3, 2.5, stain) + .05 * n(.2, seed + 2))
    haze = np.clip(.80 * haze + specks, 0, .96)
    skin = over(skin, BROWN * (.85 + .08 * n(.5, seed + 3))[..., None], haze * .86); skin = over(skin, DARK * 1.4, line * .95); rough += .12 * haze
packed(hole, .55 + .85 * busy * (.35 + .75 * under), .55 + .55 * busy * under, 30, 1.5); packed(glass, .92 + .35 * ramp(24, 30, np.abs(x)) * ramp(8, 12, np.abs(y - S["display"][1])), .85, 40, 1.5); packed(cells, .85, .6, 50, 1.4); packed(slot, .55, .5, 60); packed(lid, 1.0, .62, 70, 1.4)
# Between two keys that are used all day it is grey from fingers, and polished.
grease = np.clip(np.exp(-np.clip(hole, 0, None) / 2.1) * busy * (.5 + .6 * under) * (.7 + .4 * c(6, 80)), 0, 1); skin = over(skin, np.array([.38, .335, .26], np.float32), .48 * grease * (hole > 0)); 
# Where a thumb holds it: at both sides below, and right of the display.
for hx, hy, rx, ry, much in ((-34.2, -33, 2.6, 15, .5), (34.4, -40, 2.4, 13, .55), (33.8, 33, 1.9, 12, .4), (24, 45, 8, 1.6, .22)):
    q = np.exp(-((x - hx) / rx) ** 2 - ((y - hy) / ry) ** 2) * np.clip(.75 + .5 * c(4, 90) + .3 * n(.5, 91, .25), 0, 1.4); skin = over(skin, np.array([.33, .275, .19], np.float32), much * q); rough -= .1 * q; tooth *= 1 - .5 * np.clip(q, 0, 1)
print("dirt", round(time.time() - start, 1))

# 3. Knocks and scratches. In the corners many, and dirt has gone into them; over the faces some long ones from a drawer full of things.
fine = hairs(1150, at_corner, 1.5, .028, .42, 100, spread=.10, curl=.015, bunch=23, reach=.75); fine = np.maximum(fine, hairs(520, at_edge, 1.1, .026, .4, 101, spread=.12, curl=.015, bunch=13, reach=.6))
faint = hairs(330, anywhere, 3.2, .022, .22, 102, spread=.09, curl=.02, bunch=11, reach=2.2); long_ = hairs(9, anywhere, 11, .04, .6, 103, turn=.4, spread=.7, curl=.02)
dirty = ramp(-.2, .8, c(6, 104)); marks = np.maximum(np.maximum(fine, faint), long_)
skin = over(skin, np.array([.88, .87, .82], np.float32), marks * (1 - dirty) * .55); skin = over(skin, BROWN * .55, marks * dirty * .85); high -= .010 * nd.gaussian_filter(marks, .5); rough += .1 * marks
# Rubbed along brick, metal and other plastic: grey streaks, all of one direction in each patch.
for i, (qx, qy, rx, ry, turn, much) in enumerate(((30, -58.5, 7, 3.2, .5, 1.), (-31, 58.5, 5.5, 3, .75, .9), (-34.8, 12, 1.4, 11, 1.52, .9), (34.9, -8, 1.3, 9, 1.6, .7), (-27, -60.8, 8, 1.4, .05, .8), (33, 57.5, 3, 3.4, -.8, .6), (4, -61.4, 9, 1.0, .03, .6), (-6, 46.2, 7, 1.3, .12, .35))):
    r = np.random.default_rng(110 + i); field = hairs(330, lambda r: (qx + r.normal(0, rx * .55), qy + r.normal(0, ry * .55)), 2.4 + rx * .12, .032, .5, 111 + i, turn=turn, spread=.13, curl=.02); patch_ = np.exp(-((x - qx) / rx) ** 2 - ((y - qy) / ry) ** 2)
    skin = over(skin, GREY * (.62 if i % 3 else 1.), field * much * .8 + .22 * much * patch_ * ramp(.0, 1.5, n(1.6, 120 + i, .25))); high -= .006 * field; rough += .10 * field * much
# Chips: the edge has broken away in a few places, the biggest at the corner it fell on.
for i, (qx, qy, r_, deep) in enumerate(((33.6, -61.4, 1.5, .34), (34.9, -57.6, .7, .2), (-33.7, 61.3, 1.05, .25), (-35.0, 13.4, .95, .18), (-30.2, -62.3, .75, .16), (9.3, -62.4, .6, .14), (34.9, 21, .5, .13), (-34.9, -47, .55, .12), (31, 62.2, .6, .14), (-9, 55.6, .4, .09))):
    a = np.arctan2(y - qy, x - qx); far = np.hypot(x - qx, y - qy) / r_ + .16 * np.sin(3 * a + i) + .1 * np.sin(7 * a + 2 * i) + .16 * n(.55, 130 + i); inside = ramp(1.06, .94, far); bowl = np.clip(1 - far, 0, 1) ** .6
    high -= deep * bowl * inside + .02 * n(.22, 140 + i) * inside * bowl; skin = over(skin, np.array([.80, .775, .69], np.float32) * (.93 + .05 * n(.4, 150 + i))[..., None], inside * .9); skin = over(skin, BROWN * .5, inside * ramp(.25, .02, far) * .15 + .75 * np.exp(-((far - 1.) / .09) ** 2) * ramp(-.4, .8, n(.6, 160 + i))); rough = rough * (1 - inside) + .6 * inside; tooth = np.where(inside > .5, .5, tooth)
# Small dents, points of dirt and a slip of a ball pen.
r = np.random.default_rng(170)
for i in range(34):
    qx, qy = at_edge(r) if i % 2 else anywhere(r); w = r.uniform(.12, .5); far = np.hypot(x - qx, (y - qy) * r.uniform(.6, 1.6)) / w; high -= .05 * w * ramp(1.1, .1, far) - .012 * w * np.exp(-((far - 1.25) / .25) ** 2); skin = over(skin, BROWN * .6, ramp(1.05, .5, far) * r.uniform(.05, .7))
spots = dots(130, anywhere, .055, 171); skin = over(skin, DARK * 2.5, spots * .8)
def line_(points, wide): at, d, t = G.near(curve(points), wide * 2); m = np.zeros((H, W), np.float32); m[at] = ramp(wide * .6, wide * .3, d) * np.interp(t, [0, .1, .5, .9, 1], [.3, 1, .7, .9, .1]); return m
skin = over(skin, (.05, .07, .26), .78 * line_([(-33.4, 46.6), (-30.4, 47.9), (-26.6, 47.5), (-24.9, 48.4)], .26) * (.8 + .2 * n(.2, 172))); skin = over(skin, (.05, .07, .26), .6 * line_([(17, -62.0), (19.8, -61.2), (21.6, -61.6)], .24))
print("marks", round(time.time() - start, 1))

N = {k: n(k, 220) for k in (.5, .6)}; C = {k: c(k, 240) for k in (3, 1.1, 1.4, 2.4)}; N[1.7] = n(1.7, 320, .5); N[.2] = n(.6, 340, .2)
# 4. The keys: black and grey plastic with a grain of its own, gone where fingers land; grease and flour-fine dust in the corners, and rims rubbed bright.
black, pale, red = np.array([.026, .0215, .0185], np.float32), np.array([.225, .213, .184], np.float32), np.array([.60, .062, .030], np.float32)
for i, k in enumerate(S["keys"]):
    cx, cy, hx, hy = k["box"]; at = G.box(cx - hx - .6, cx + hx + .6, cy - hy - .6, cy + hy + .6); X, Y = x[:, at[1]], y[at[0]]; here = lambda a: (np.roll(a, (i * 397, i * 211), (0, 1)) if any(a is f for f in (*N.values(), *C.values())) else a)[at]; col_ = red if k["name"] == "C" else pale if k["name"] in "÷×−+=" else black; dark = col_ is black
    tx, ty = hx - S["top"]["less"][0], hy - S["top"]["less"][1]; u, v = X - cx, Y - cy - S["top"]["back"]; qx, qy = np.abs(u) - tx + 1.7, np.abs(v) - ty + 1.7; rim = -(np.minimum(np.maximum(qx, qy), 0) + np.hypot(np.maximum(qx, 0), np.maximum(qy, 0)) - 1.7)  # inwards from the edge of the top
    r = np.random.default_rng(200 + i); used = k["used"]; far = np.hypot((u - r.normal(0, .5)) / 3.6, (v + .18 * min(hy, 9) - r.normal(0, .5)) / 4.6) + .09 * here(C[3]); wiped = ramp(1.55, .35, far) * (.35 + .65 * used)
    a = np.broadcast_to(col_, X.shape[:0] + (rim.shape[0], rim.shape[1], 3)).copy(); a *= (1 + (.014 * here(N[.5]) + .010 * here(C[3])) * (.6 if not dark else 1))[..., None]
    nook = ramp(.45, .98, np.abs(u) / tx) * ramp(.5, .98, np.abs(v) / ty); low = ramp(.2, -.9, v / ty)
    lies = np.clip((.95 * nook * (.4 + .8 * low) + .55 * np.exp(-np.clip(rim, 0, None) / .5) * (.25 + .7 * low) + .06 * np.exp(-((far - 1.3) / .4) ** 2)) * r.uniform(.15, .75) * (.45 + .75 * used), 0, 1) * ramp(-.9, 1.1, here(C[1.1]) + .7 * np.clip(here(stain), 0, 2) - .3) * (1 - .8 * wiped)
    foot = ramp(.1, 1.2, -rim) * (.35 + .5 * low) * ramp(-.7, .9, here(C[1.4]))
    crud = np.array([.145, .122, .092], np.float32) if dark else np.array([.075, .058, .038], np.float32); a = over(a, crud, .78 * lies); a = over(a, np.array([.17, .15, .125], np.float32) if dark else np.array([.06, .048, .034], np.float32), .55 * foot * (rim < 0))
    bright = np.exp(-((rim - .06) / .16) ** 2) * ramp(-.5, .8, here(C[2.4]) + 1.1 * used - .5); a = over(a, np.array([.105, .097, .088], np.float32) if dark else np.minimum(col_ * 1.55, .8), .34 * bright)
    greasy = ramp(.1, 1.5, here(N[1.7]) + .6 * here(N[.2])) * np.exp(-((u - r.normal(0, 1.4)) / 3.4) ** 2 - ((v - r.normal(1, 2)) / 4.4) ** 2); a = over(a, crud * 1.1, .05 * greasy)
    skin[at] = np.where((here(hole) < -S["gap"] + .5)[..., None], a, skin[at]); inside = here(hole) < -.2; rough[at] = np.where(inside, np.clip(.54 - .19 * wiped + .07 * lies + .02 * greasy - .09 * bright, .27, .7), rough[at]); tooth[at] = np.where(inside, np.clip(.62 - .6 * wiped, .04, 1), tooth[at])
cuts = hairs(110, lambda r: (r.uniform(-31, 31), r.uniform(-58.5, 16)), 1.8, .022, .4, 360, spread=.12, curl=.02, bunch=5, reach=1.2); on = (hole < -.4); skin = over(skin, np.array([.23, .215, .19], np.float32), cuts * on * .5); high -= .006 * cuts * on; spots = dots(120, lambda r: (r.uniform(-31, 31), r.uniform(-58.5, 16)), .035, 361); skin = over(skin, (.33, .30, .25), spots * on * .55)
well = np.exp(-(np.minimum(hole + .28, 0) / .22) ** 2) * (hole < .02); skin = np.where(((hole < 0) & (hole > -.5))[..., None], over(np.broadcast_to(DARK * 1.4, skin.shape), (.17, .145, .11), .55 * ramp(.0, 1.6, n(.35, 370) + .6 * c(3, 371))), skin)
print("keys", round(time.time() - start, 1))

# 5. The window over the digits: clear once. Now its skin is milky with hairlines, white dents and wipe marks, and at the frame, where no cloth comes, dirt has built up.
share = np.zeros((H, W), np.float32); lies = np.broadcast_to(np.array([.565, .52, .405], np.float32), skin.shape).copy()
for (cx, cy, hx, hy), d, r_, seed, box in ((S["display"], glass, 1.7, 400, (515, 520, 1245, 807)), (S["solar"], cells, .64, 440, (560, 600, 1000, 711))):
    at = G.box(cx - hx, cx + hx, cy - hy, cy + hy); shape = (at[0].stop - at[0].start, at[1].stop - at[1].start); inside = lambda r: (r.uniform(cx - hx, cx + hx), r.uniform(cy - hy, cy + hy)); e = np.clip(-d[at], 0, None); X, Y = (x[:, at[1]] - cx) / hx, (y[at[0]] - cy) / hy; big = seed == 400
    marks_ = plate(*box, shape, 50); streaks = plate(560, 90, 1190, 330, shape, 30); cloud = clouds(shape, px(14 if big else 7), seed + 1)
    veil = (.30 if big else .17) + (.10 if big else .025) * cloud + .02 * clouds(shape, px(3.5), seed + 2) + .024 * np.clip(marks_, -1.5, 5) + .030 * np.clip(streaks, -1, 5)
    # Wiped with a sleeve, always in the same bow, and scratched all over by what the sleeve carried.
    for j in range(5): b = r_ and np.random.default_rng(seed + 10 + j); y0, bow, w = b.uniform(-.8, .8), b.uniform(-.35, .35), b.uniform(.10, .3); veil += (.085 if big else .035) * np.exp(-((Y - y0 - bow * X * X) / w) ** 2) * ramp(-.4, 1.2, noise(shape, px(9), px(.16), seed + 20 + j)) * ramp(1.1, .5, np.abs(X - b.uniform(-.4, .4)))
    hair = hairs(420 if big else 80, inside, 3.2, .018, .16, seed + 30, curl=.03)[at]; swirl = hairs(300 if big else 60, inside, 2.2, .018, .30, seed + 31, spread=.12, curl=.04, bunch=60 if big else 30, reach=2.6)[at]; deep = hairs(5 if big else 1, inside, 5, .035, .4, seed + 32, turn=.5, spread=.8, curl=.02)[at]
    # What hit it stands white: a scar right of the middle and small ones around it, thickest below on the left.
    def crowd(r): return (cx + hx * r.normal(-.55, .32), cy + hy * r.normal(-.45, .4)) if r.random() < .55 else inside(r)
    dents = dots(80 if big else 16, crowd, .08, seed + 33)[at]; veil += .42 * hair + .30 * swirl + .62 * deep + .6 * dents
    if big:
        scar = np.zeros((H, W), np.float32)
        for j, (a, b, l, t) in enumerate(((8.5, -3.2, 2.6, .42), (9.3, -3.7, 1.7, .5), (-21.5, 5.2, 3.4, 1.35), (-17.8, -7.6, 2.2, .1), (23.5, 7.1, 1.8, -.6))):
            t_, d_, u_ = G.near(curve([(cx + a - l / 2 * np.cos(t), cy + b - l / 2 * np.sin(t)), (cx + a + .08 * l, cy + b - .05 * l), (cx + a + l / 2 * np.cos(t), cy + b + l / 2 * np.sin(t))]), .5); wide = .19 * np.sin(np.pi * np.clip(u_, .02, .98)) ** .7 * (1 + .5 * noise(d_.shape, 6, 3, seed + 60 + j)); scar[t_] = np.maximum(scar[t_], (1, .8, .3, .22, .3)[j] * ramp(wide * 1.2, wide * .5, d_))
        veil += .45 * scar[at] * np.clip(1 + .5 * noise(shape, 5, 3, seed + 66), .3, 1.6); high -= .03 * nd.gaussian_filter(scar, 1); drip = np.exp(-((X - .62 - .015 * np.sin(Y * 5)) / .012) ** 2) * ramp(.9, .6, Y) * ramp(-.75, -.4, Y); veil += .06 * drip
    nook = ramp(hx * .14, 0, hx - np.abs(X) * hx) * ramp(hy * .34, 0, hy - np.abs(Y) * hy); crust = np.clip((np.exp(-(e / .34) ** 2) * 1.2 + 1.0 * np.exp(-e / .95) * ramp(-.6, 1.0, noise(shape, px(1.6), seed=seed + 40) + .6 * noise(shape, px(.4), seed=seed + 41)) + nook * ramp(-.8, .9, noise(shape, px(.7), seed=seed + 42) + .5 * noise(shape, px(.2), seed=seed + 43))) * (.75 + .3 * (Y < 0)), 0, 1)
    dust = dots(230 if big else 70, inside, .032, seed + 44)[at]; fluff = hairs(9 if big else 3, inside, 1.6, .018, .5, seed + 45, curl=.5)[at]
    milk = np.clip(veil, .03, .92); total = 1 - (1 - milk) * (1 - .88 * crust) * (1 - .6 * np.maximum(dust, fluff)); tint = over(lies[at], np.array([.125, .092, .055], np.float32), .88 * crust / np.maximum(total, .05)); tint = over(tint, (.52, .49, .43), .4 * np.maximum(dust, fluff))
    m = d[at] < 0; share[at] = np.where(m, total, share[at]); skin[at] = np.where(m[..., None], tint, skin[at]); high[at] -= .004 * np.maximum(hair, swirl) + .010 * deep + .02 * dents; tooth[at] = np.where(m, 0, tooth[at])
print("glass", round(time.time() - start, 1))

# Dust that lies on all of it, with fibres; least where hands are.
fluff = np.maximum(dots(900, anywhere, .035, 500), hairs(60, anywhere, 1.8, .02, .5, 501, curl=.45)) * (glass > 0) * (cells > 0) * (.5 + .5 * ramp(0, 3, np.minimum(np.abs(hole), edge))); skin = over(skin, (.50, .475, .42), .6 * fluff)
total = grain * tooth + high; g = np.gradient(total); slope = np.dstack([g[1], -g[0]]) / G.mm; third = np.where((glass < 0) | (cells < 0), share, np.clip(rough, .15, .75))
np.savez(BAKED + "case.npz", col=np.clip(skin, 0, 1).astype(np.float16), slope=np.clip(slope, -1.5, 1.5).astype(np.float16), rough=third.astype(np.float16))
print("case", round(time.time() - start, 1), "s")
