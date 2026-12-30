"""What the bakers of the surfaces share: noise, strokes, colours."""
import os

import numpy as np
from PIL import Image
from scipy import ndimage as nd

Image.MAX_IMAGE_PIXELS = None
CACHE = os.environ["CALC_CACHE"]
SCANS, BAKED = CACHE + "/scans/", CACHE + "/baked/"
rng = np.random.default_rng(1987)


def linear(v): return np.where(v <= .04045, v / 12.92, ((v + .055) / 1.055) ** 2.4).astype(np.float32)
def screen(v): v = np.clip(v, 0, 1); return np.where(v <= .0031308, v * 12.92, 1.055 * v ** (1 / 2.4) - .055).astype(np.float32)
def ramp(a, b, x): t = np.clip((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)


def noise(shape, sx, sy=None, seed=0):
    """Soft chance around 0 with a spread of 1; sx, sy: how wide its features are, in pixels."""
    sy = sy or sx; r = np.random.default_rng(seed); fx, fy = max(1, int(sx / 3)), max(1, int(sy / 3))
    small = r.standard_normal((shape[0] // fy + 8, shape[1] // fx + 8)).astype(np.float32)
    small = nd.gaussian_filter(small, (sy / fy / 2.2, sx / fx / 2.2), mode="wrap"); small /= small.std()
    if fx == fy == 1: return small[:shape[0], :shape[1]]
    yy = np.arange(shape[0], dtype=np.float32) / fy + 2; xx = np.arange(shape[1], dtype=np.float32) / fx + 2
    out = np.asarray(Image.fromarray(small).transform((shape[1], shape[0]), Image.AFFINE, (1 / fx, 0, 2.5, 0, 1 / fy, 2.5), Image.BICUBIC))
    return out.astype(np.float32)


def clouds(shape, s, seed=0, octaves=4, stretch=1.):
    return sum(noise(shape, max(s * stretch / 2 ** i, 1.2), max(s / 2 ** i, 1.2), seed + 17 * i) * .55 ** i for i in range(octaves)) / 1.25


def curve(points, step=.15, closed=False):
    """A smooth line through points (Catmull and Rom), with a point every step millimetres."""
    p = np.asarray(points, float)
    if len(p) == 2: n = max(2, int(np.hypot(*(p[1] - p[0])) / step)); t = np.linspace(0, 1, n)[:, None]; return p[0] * (1 - t) + p[1] * t
    q = np.vstack([p[-1], p, p[0], p[1]]) if closed else np.vstack([2 * p[0] - p[1], p, 2 * p[-1] - p[-2]])
    out = []
    for a, b, c, d in zip(q, q[1:], q[2:], q[3:]):
        n = max(2, int(np.hypot(*(c - b)) / step)); t = np.linspace(0, 1, n, endpoint=False)[:, None]
        out.append(.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3))
    return np.vstack(out + [q[-2][None]])


# Signs as a hand writes them: strokes in a box one high, x to the right, y to the top.
SIGNS = {
    "0": [[(.3, 1), (.05, .7), (.05, .3), (.28, 0), (.52, .3), (.52, .72), (.28, 1)]], "1": [[(.05, .7), (.3, 1), (.28, .5), (.27, 0)]],
    "2": [[(.05, .78), (.25, 1), (.47, .8), (.35, .45), (.02, .02)], [(.02, .02), (.3, .05), (.55, .02)]], "3": [[(.05, .9), (.3, 1), (.45, .78), (.2, .55), (.47, .32), (.3, .02), (.02, .1)]],
    "4": [[(.35, 1), (.2, .65), (.02, .35), (.3, .36), (.58, .4)], [(.4, .68), (.38, .3), (.36, -.05)]], "5": [[(.1, 1), (.07, .56), (.35, .62), (.5, .32), (.3, .02), (.02, .08)], [(.1, 1), (.5, .98)]],
    "6": [[(.42, 1), (.12, .6), (.05, .22), (.27, 0), (.48, .22), (.3, .45), (.08, .3)]], "7": [[(.03, .95), (.3, .97), (.55, 1), (.35, .5), (.22, 0)], [(.15, .5), (.48, .53)]],
    "8": [[(.45, .85), (.25, 1), (.1, .78), (.3, .52), (.48, .25), (.25, 0), (.05, .22), (.28, .52), (.45, .85)]], "9": [[(.45, .75), (.25, .98), (.06, .72), (.25, .5), (.46, .75), (.42, .3), (.25, 0)]],
    "a": [[(.42, .55), (.2, .6), (.04, .28), (.2, 0), (.4, .25), (.43, .58), (.42, .15), (.55, 0)]], "b": [[(.08, 1), (.06, .5), (.06, .05), (.32, 0), (.46, .28), (.28, .52), (.07, .35)]],
    "c": [[(.42, .5), (.2, .6), (.04, .28), (.2, 0), (.44, .1)]], "s": [[(.38, .52), (.18, .6), (.08, .44), (.32, .22), (.2, 0), (.02, .08)]], "i": [[(.1, .55), (.08, .1), (.2, 0)], [(.12, .82), (.13, .8)]],
    "n": [[(.05, .56), (.06, 0)], [(.06, .35), (.25, .58), (.4, .4), (.4, 0)]], "o": [[(.25, .58), (.04, .3), (.22, 0), (.44, .28), (.25, .58)]], "x": [[(.03, .56), (.42, 0)], [(.42, .58), (.0, .02)]],
    "=": [[(.05, .56), (.48, .58)], [(.06, .33), (.5, .35)]], "+": [[(.02, .42), (.46, .44)], [(.24, .68), (.23, .18)]], "/": [[(.42, 1.05), (.05, -.05)]], ",": [[(.12, .08), (.03, -.16)]],
    "√": [[(-.05, .45), (.08, .5), (.2, .02), (.42, 1.1)], [(.42, 1.1), (.8, 1.12), (1.15, 1.1)]], "π": [[(0, .5), (.28, .58), (.6, .57)], [(.17, .55), (.12, .05)], [(.42, .57), (.42, .12), (.55, .02)]],
    "²": [[(.04, 1.12), (.14, 1.22), (.24, 1.1), (.03, .82), (.27, .83)]], "°": [[(.12, 1.1), (.03, .98), (.13, .88), (.22, .99), (.12, 1.1)]], "T": [[(0, 1), (.62, 1.02)], [(.31, 1), (.3, 0)]], "M": [[(.05, 0), (.08, 1), (.36, .35), (.66, 1.02), (.7, 0)]],
    "I": [[(.1, 1), (.09, 0)]], "O": [[(.35, 1), (.05, .55), (.33, 0), (.66, .48), (.35, 1)]], "Z": [[(.05, .97), (.6, 1), (.03, .03), (.62, 0)]], "A": [[(.0, 0), (.33, 1.03), (.63, 0)], [(.13, .36), (.52, .38)]],
    "K": [[(.06, 1), (.05, 0)], [(.56, 1), (.08, .45), (.6, .0)]], "E": [[(.52, 1), (.06, .98), (.05, .02), (.55, 0)], [(.06, .52), (.42, .53)]], "L": [[(.06, 1), (.05, .02), (.5, 0)]], "R": [[(.06, 0), (.07, .98), (.45, .9), (.42, .55), (.08, .5), (.55, 0)]],
    "Q": [[(.35, 1), (.05, .55), (.33, 0), (.66, .48), (.35, 1)], [(.42, .22), (.72, -.08)]], "?": [[(.05, .8), (.25, 1), (.45, .78), (.25, .5), (.23, .3)], [(.23, .05), (.24, .03)]], "!": [[(.1, 1), (.09, .3)], [(.09, .05), (.1, .03)]],
}
WIDE = {"1": .45, "i": .28, "I": .28, ",": .22, "²": .34, "°": .3, "M": .85, "√": .46, "!": .3, "π": .72, "T": .7, "O": .78, "Q": .85, "A": .74, "R": .66, "K": .68, "Z": .74}


def write(text, x, y, high, turn=0., slant=0., jitter=.03, seed=0, square=False):
    """Strokes in millimetres for a word that begins at x, y. square: drawn in straight strokes, as a knife goes."""
    r, out, at = np.random.default_rng(seed), [], 0.
    c, s = np.cos(turn), np.sin(turn)
    for sign in text:
        if sign == " ": at += .45; continue
        lift, tall = r.normal(0, .04), 1 + r.normal(0, .05)
        for stroke in SIGNS[sign]:
            p = np.array(stroke, float); p = p + r.normal(0, jitter, p.shape); p = p * [1, tall] + [at + slant * 0, lift]; p[:, 0] += slant * p[:, 1]; p *= high
            p = p @ np.array([[c, s], [-s, c]]) + [x, y]
            out.append(np.vstack([curve(p[i:i + 2]) for i in range(len(p) - 1)]) if square else curve(p))
        at += WIDE.get(sign, .62) + r.normal(0, .03)
    return out


class Ground:
    """A field of pixels over a stretch of the desk or the case. x0, y1: its left and upper edge, in millimetres; mm: how wide a pixel is."""
    def __init__(self, x0, x1, y0, y1, mm):
        self.x0, self.y1, self.mm = x0, y1, mm; self.shape = (round((y1 - y0) / mm), round((x1 - x0) / mm))

    def box(self, x0, x1, y0, y1):
        a, b = int((self.y1 - y1) / self.mm), int((self.y1 - y0) / self.mm) + 1; c, d = int((x0 - self.x0) / self.mm), int((x1 - self.x0) / self.mm) + 1
        return slice(max(a, 0), min(b, self.shape[0])), slice(max(c, 0), min(d, self.shape[1]))

    def grid(self, at):
        return (self.x0 + (np.arange(at[1].start, at[1].stop) + .5) * self.mm).astype(np.float32)[None, :], (self.y1 - (np.arange(at[0].start, at[0].stop) + .5) * self.mm).astype(np.float32)[:, None]

    def near(self, line, reach, bend=None):
        """The part around a line; how far each pixel of it is from the line; and how far along the line its nearest point is, 0 to 1. bend: what the places are moved by."""
        line = np.asarray(line); at = self.box(line[:, 0].min() - reach, line[:, 0].max() + reach, line[:, 1].min() - reach, line[:, 1].max() + reach); x, y = self.grid(at)
        dist, along = np.full((y.shape[0], x.shape[1]), 1e6, np.float32), np.zeros((y.shape[0], x.shape[1]), np.float32); n = len(line) - 1
        x, y = np.broadcast_to(x, dist.shape), np.broadcast_to(y, dist.shape)
        if bend is not None: x, y = x + bend[0][at], y + bend[1][at]
        for i in range(n):
            (ax, ay), (bx, by) = line[i], line[i + 1]
            j, k = (self.y1 - max(ay, by) - reach) / self.mm, (self.y1 - min(ay, by) + reach) / self.mm; l, m = (min(ax, bx) - reach - self.x0) / self.mm, (max(ax, bx) + reach - self.x0) / self.mm
            w = slice(max(int(j) - at[0].start, 0), max(int(k) + 1 - at[0].start, 0)), slice(max(int(l) - at[1].start, 0), max(int(m) + 1 - at[1].start, 0))
            u, v = x[w] - ax, y[w] - ay; dx, dy = bx - ax, by - ay; t = np.clip((u * dx + v * dy) / max(dx * dx + dy * dy, 1e-9), 0, 1); d = np.hypot(u - t * dx, v - t * dy)
            closer = d < dist[w]; dist[w] = np.where(closer, d, dist[w]); along[w] = np.where(closer, (i + t) / n, along[w])
        return at, dist, along
