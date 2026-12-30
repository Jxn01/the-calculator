"""Random entries that hurt. Each family aims at one way to be wrong; `WEIGHTS` says how often it is asked.

An entry is made as a tree, so what it means is known before it is written. `digits`, the number of places the reply will be cut at, is part of the
aim: many families put a run of 0s or 9s exactly there.
"""

import functools
import math

import gmpy2

import twins
import with_mpmath
from outcome import reply
from trees import E, PI, RELATIONS, call, decimal, num, parts, settled, walk, with_parts

ONE, TWO, TEN = num(1), num(2), num(10)


def add(a, b):
    return ("add", a, b)


def sub(a, b):
    return ("sub", a, b)


def mul(a, b):
    return ("mul", a, b)


def div(a, b):
    return ("div", a, b)


def mod(a, b):
    return ("mod", a, b)


def pow_(a, b):
    return ("pow", a, b)


def neg(a):
    return ("neg", a)


def rel(sign, a, b):
    return ("rel", sign, a, b)


def sqrt(a):
    return call("sqrt", a)


def ratio(p, q):
    return div(num(p), num(q))


def tiny(k):
    return pow_(TEN, num(-k))


def square(a):
    return pow_(a, TWO)


# Whole numbers near whose multiples of π (or π/2) sin, cos and tan do something sharp: numerators of its continued fraction.
NEAR_PI = [
    3,
    22,
    333,
    355,
    103993,
    104348,
    208341,
    312689,
    833719,
    1146408,
    4272943,
    5419351,
    80143857,
    165707065,
    245850922,
    411557987,
    6167950454,
    14885392687,
    21053343141,
    1783366216531,
    8958937768937,
    428224593349304,
    30246273033735921,
]
PRIMES = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73]
LONGER_PRIMES = [p for p in range(19, 150) if gmpy2.is_prime(p)]
LIMITS = [2**k for k in (5, 6, 7, 8, 10, 12, 16, 20, 21, 22, 24, 25, 31, 32, 53, 63, 64)]  # where calculators begin to work in another way
SHARP = [1, 2, 3, 5, 6, 7, 11, 13, 14, 17, 19, 23, 163, 1000]


def size(rng, least, most):
    """A number of any length, each length as often as any other, and one in four right beside a limit."""
    near = [n + off for n in LIMITS for off in (-1, -1, 0, 0, 1) if least <= n + off <= most]
    if near and rng.random() < 0.25:
        return rng.choice(near)
    return min(most, max(least, int(2 ** rng.uniform(math.log2(least), math.log2(most + 1)))))


class Maker:
    def __init__(self, rng, digits):
        self.rng, self.digits = rng, digits
        self.known = None, frozenset()  # a tree, and the kinds that no reply to it can have, whatever the references say

    # Pieces

    def pick(self, *options):
        return self.rng.choice(options)

    def chance(self, p):
        return self.rng.random() < p

    def whole(self, least=0):
        top = self.pick(3, 9, 9, 12, 20, 100, 1000, 10**6, 10 ** self.rng.randint(7, 30))
        return self.rng.randint(least, max(least, top))

    def size(self, least, most):
        return size(self.rng, least, most)

    def number(self):
        """A plain number, not negative."""
        kind = self.rng.random()
        if kind < 0.6:
            return num(self.whole())
        if kind < 0.9:
            places = self.pick(1, 1, 2, 2, 3, 5, 12)
            return num(self.rng.randint(0, 10 ** (places + self.pick(0, 1, 3))), places)
        return self.run()

    def run(self):
        """A decimal with a run of 0s or 9s that starts or ends about where the answer is cut."""
        before = self.rng.randint(0, 4)
        length = max(1, self.digits - before + self.rng.randint(-2, 3)) if self.digits < 400 else self.rng.randint(5, 40)
        text = str(self.rng.randint(0, 99)) + "." + "".join(self.pick(*"0123456789") for _ in range(before)) + self.pick("0", "9") * length
        return decimal(text + self.pick("", "1", "5", "9", "49", str(self.rng.randint(1, 10**6))))

    def positive(self):
        return self.pick(
            num(self.rng.randint(2, 30)),
            num(self.rng.randint(1, 99), 1),
            ratio(self.rng.randint(1, 9), self.rng.randint(2, 12)),
            sqrt(num(self.rng.randint(2, 20))),
            PI,
            E,
            num(self.rng.randint(2, 2000)),
        )

    def inside(self):
        """Between -1 and 1."""
        x = self.pick(
            num(self.rng.randint(0, 100), 2),
            ratio(self.rng.randint(0, 6), 7),
            div(sqrt(num(self.rng.randint(1, 4))), TWO),
            tiny(self.rng.randint(1, 40)),
            sub(ONE, tiny(self.rng.randint(1, self.digits + 5))),
        )
        return neg(x) if self.chance(0.4) else x

    def surd(self):
        x = self.pick(
            sqrt(num(self.whole(2))),
            call("root", num(self.rng.randint(3, 7)), num(self.whole(2))),
            pow_(num(self.whole(2)), ratio(self.rng.randint(1, 5), self.rng.randint(2, 6))),
            add(ONE, sqrt(num(self.rng.randint(2, 9)))),
        )
        return x

    def irrational(self):
        x = self.positive()
        return self.pick(
            self.surd(),
            self.surd(),
            PI,
            E,
            call("ln", num(self.rng.randint(2, 50))),
            call(self.pick("sin", "cos", "tan", "atan", "sinh", "tanh"), x),
            call("exp", num(self.rng.randint(1, 30))),
            pow_(E, mul(PI, sqrt(num(self.pick(19, 43, 67, 163, 163, 652))))),
            mul(PI, num(self.whole(1))),
            pow_(PI, num(self.rng.randint(2, 9))),
            call("log", num(self.rng.randint(2, 50))),
            pow_(self.positive(), self.positive()),
            sub(call("exp", PI), PI),
        )

    def leaf(self):
        kind = self.rng.random()
        if kind < 0.65:
            return self.number()
        if kind < 0.8:
            return self.pick(PI, E)
        return self.surd()

    def small(self):
        """What keeps powers and exponentials within reach."""
        return self.pick(
            num(self.rng.randint(0, 12)),
            num(self.rng.randint(0, 12)),
            num(self.rng.randint(0, 50), 1),
            ratio(self.rng.randint(1, 9), self.rng.randint(1, 9)),
            PI,
            E,
            sqrt(num(self.rng.randint(2, 12))),
            neg(num(self.rng.randint(1, 12))),
        )

    def grown(self, depth):
        """Anything, `depth` levels high."""
        if depth <= 0:
            return self.leaf()
        lower = lambda: self.grown(depth - 1 - (self.chance(0.4) and depth > 1))
        kind = self.rng.random()
        if kind < 0.62:
            return (self.pick("add", "add", "sub", "sub", "mul", "mul", "div", "mod" if self.chance(0.2) else "div"), lower(), lower())
        if kind < 0.72:
            return pow_(lower(), self.small())
        if kind < 0.76:
            return neg(lower())
        if kind < 0.86:
            return call(self.pick("sqrt", "sqrt", "abs", "ln", "log", "atan", "asinh", "tanh"), lower())
        if kind < 0.95:
            return call(self.pick("sin", "cos", "tan", "cot", "sec", "csc"), lower())
        if kind < 0.98:
            return call(self.pick("exp", "sinh", "cosh"), self.small())
        return call(self.pick("asin", "acos", "atanh", "acosh"), self.inside())

    def cut_value(self, tree, places):
        """The first digits of a value as a number, or `None`."""
        found = with_mpmath.answer(tree, places)
        shown = reply(found, places)
        if shown["kind"] != "number" or "huge" in shown or "e" in shown or len(shown["int"]) > 300:
            return None
        text = shown["int"] + ("." + shown["frac"] if shown["frac"] else "")
        return found.sign < 0, text

    def places(self):
        """A number of places close to where the answer is cut, or far beyond."""
        return self.pick(
            *[max(1, min(self.digits, 60) + i) for i in range(-2, 4)], self.rng.randint(1, 40), self.rng.randint(1, 40), self.rng.randint(40, 1400)
        )

    def use_zero(self, z, one):
        """Places where it matters that `z` is exactly zero and `one` exactly one."""
        x = self.positive()
        return self.pick(
            lambda: z,
            lambda: div(x, z),
            lambda: div(z, z),
            lambda: pow_(z, z),
            lambda: pow_(z, num(0)),
            lambda: pow_(x, z),
            lambda: pow_(z, neg(x)),
            lambda: pow_(z, x),
            lambda: sqrt(z),
            lambda: neg(z),
            lambda: call("abs", z),
            lambda: call("ln", z),
            lambda: call("log", one, x),
            lambda: call("log", z, x),
            lambda: call("root", z, x),
            lambda: mod(x, z),
            lambda: mod(z, x),
            lambda: ("fact", z),
            lambda: ("fact", mul(num(self.rng.randint(1, 9)), one)),
            lambda: ("fact", neg(one)),
            lambda: call("asin", one),
            lambda: call("acos", one),
            lambda: call("acos", neg(one)),
            lambda: call("acosh", one),
            lambda: call("atanh", one),
            lambda: call("atanh", neg(one)),
            lambda: call("cot", z),
            lambda: call("csc", z),
            lambda: call("sec", z),
            lambda: call("tan", mul(one, div(PI, TWO))),
            lambda: pow_(num(-8), div(one, num(3))),
            lambda: pow_(num(-8), div(one, TWO)),
            lambda: add(x, z),
            lambda: sub(num(self.whole()), one),
            lambda: mod(one, ONE),
            lambda: mod(mul(num(7), one), num(3)),
            lambda: div(ONE, sub(div(ONE, z), div(ONE, z))),
            lambda: mul(z, div(ONE, z)),
            lambda: mul(z, call("ln", z)),
            lambda: rel(self.pick(*RELATIONS), z, num(0)),
            lambda: add(z, tiny(self.places())),
            lambda: mul(z, pow_(TEN, num(self.places()))),
            lambda: ("deg", mul(num(30), one)),
            lambda: call("sin", ("deg", mul(num(30), one))),
        )()


def everyday(m):
    """Sums as people type them."""
    tree = m.number()
    for _ in range(m.pick(1, 1, 2, 3, 5)):
        right = m.number() if m.chance(0.8) else everyday(m)
        op = m.pick(add, sub, mul, div)
        tree = op(tree, right) if m.chance(0.75) else op(right, tree)
    return tree


def nearly_a_number(m):
    """A value against its own first digits."""
    x = m.irrational() if m.chance(0.8) else m.grown(2)
    k = m.pick(m.rng.randint(3, 30), m.places() % 200 + 1)
    found = m.cut_value(x, k)
    if found is None:
        return x
    negative, text = found
    if m.chance(0.4) and "." in text and text[-1] != "9":  # rounded up instead of cut
        text = text[:-1] + str(int(text[-1]) + 1)
    close = neg(decimal(text)) if negative else decimal(text)
    return m.pick(
        lambda: sub(x, close),
        lambda: sub(close, x),
        lambda: rel(m.pick(*RELATIONS), x, close),
        lambda: rel(m.pick(*RELATIONS), close, x),
        lambda: div(ONE, sub(x, close)),
        lambda: mul(sub(x, close), pow_(TEN, num(k))),
        lambda: div(x, close),
        lambda: call("ln", div(x, close)),
        lambda: sqrt(sub(x, close)),
        lambda: mod(x, close),
        lambda: call("acos", div(x, close)),
        lambda: x,
    )()


def hair(m):
    """A hair beside a number that ends."""
    t = m.pick(num(m.whole(1)), num(m.rng.randint(1, 999), m.rng.randint(1, 3)), ONE, num(m.rng.randint(1, 10**6), m.rng.randint(1, 8)))
    k = m.places()
    speck = m.pick(
        tiny(k),
        tiny(k),
        div(ONE, mul(num(3), pow_(TEN, num(k)))),
        pow_(TWO, num(-3 * k)),
        pow_(E, num(-2 * k)),
        mul(num(m.rng.randint(2, 9)), tiny(k)),
    )
    beside = m.pick(add, sub)
    x = m.pick(
        lambda: beside(t, speck),
        lambda: beside(t, speck),
        lambda: mul(t, beside(ONE, speck)),
        lambda: div(t, beside(ONE, speck)),
        lambda: sqrt(beside(square(t), speck)),
        lambda: call("root", num(3), beside(pow_(t, num(3)), speck)),
        lambda: mul(sqrt(beside(t, speck)), sqrt(t)),
        lambda: call("cos", speck),
        lambda: call("exp", speck),
        lambda: call("sin", beside(div(PI, TWO), speck)),
        lambda: add(t, call("tanh", num(k))),
        lambda: call("ln", mul(call("exp", ONE), beside(ONE, speck))),
        lambda: div(sub(pow_(TEN, num(k)), ONE), pow_(TEN, num(k))),
        lambda: div(num(m.whole(1)), sub(pow_(TEN, num(min(k, 60))), ONE)),
        lambda: pow_(beside(ONE, speck), num(m.size(2, 200))),
        lambda: div(call("sin", speck), speck),
        lambda: beside(speck, speck),
        lambda: pow_(speck, speck),
    )()
    return m.pick(
        lambda: x,
        lambda: x,
        lambda: x,
        lambda: sub(x, t),
        lambda: rel(m.pick(*RELATIONS), x, t),
        lambda: mod(x, ONE),
        lambda: neg(x),
        lambda: div(ONE, sub(x, t)),
    )()


def vanishing(m):
    """What is left of functions when all their first terms are taken away, at sizes about where the calculator may stop looking."""
    x = var = tiny(1)  # stands for the small number until its size is known
    a = m.positive()

    def f(name, t):
        return call(name, t)

    half_square = div(square(x), TWO)
    left, order = m.pick(
        lambda: (sub(f("sin", x), x), 3),
        lambda: (sub(f("tan", x), x), 3),
        lambda: (sub(f("cos", x), ONE), 2),
        lambda: (sub(f("cosh", x), ONE), 2),
        lambda: (sub(f("cosh", x), f("cos", x)), 2),
        lambda: (sub(add(f("cos", x), half_square), ONE), 4),
        lambda: (sub(f("exp", x), ONE), 1),
        lambda: (sub(sub(f("exp", x), ONE), x), 2),
        lambda: (sub(sub(sub(f("exp", x), ONE), x), half_square), 3),
        lambda: (f("ln", add(ONE, x)), 1),
        lambda: (sub(f("ln", add(ONE, x)), x), 2),
        lambda: (sub(f("sinh", x), x), 3),
        lambda: (sub(f("sinh", x), f("sin", x)), 3),
        lambda: (sub(f("tanh", x), f("tan", x)), 3),
        lambda: (sub(f("atan", x), x), 3),
        lambda: (sub(f("asin", x), x), 3),
        lambda: (sub(f("sin", x), f("tan", x)), 3),
        lambda: (sub(mul(f("sin", x), f("tan", x)), square(x)), 4),
        lambda: (sub(mul(f("cosh", x), f("cos", x)), ONE), 4),
        lambda: (sub(f("exp", x), add(f("cosh", x), f("sinh", x))), 1),  # nothing at all
        lambda: (sub(add(a, x), a), 1),
        lambda: (f(m.pick("sin", "tan"), add(mul(num(m.rng.randint(1, 9)), PI), x)), 1),
        lambda: (f("cos", add(div(PI, TWO), x)), 1),
        lambda: ((name := m.pick("sin", "cos", "exp", "ln", "atan", "sinh", "sqrt")) and sub(f(name, add(a, x)), f(name, a)), 1),
        lambda: (sub(f("ln", add(a, x)), add(f("ln", a), div(x, a))), 2),
        lambda: (sub(add(square(f("sin", a)), square(f("cos", a))), sub(ONE, x)), 1),
        lambda: (sub(square(add(PI, x)), square(PI)), 1),
        lambda: (sub(pow_(E, add(ONE, x)), E), 1),
        lambda: (sub(pow_(a, x), ONE), 1),
    )()
    end = m.digits + 1000
    k = m.pick(
        lambda: end // order + m.rng.randint(-3, 3),
        lambda: end // order + m.rng.randint(-3, 3),
        lambda: m.rng.randint(1, end // order),
        lambda: m.rng.randint(end // order, 2 * end // order),
        lambda: m.rng.randint(1, 30),
        lambda: (m.digits + 12) // order + m.rng.randint(-2, 2),
    )()
    size = tiny(max(1, k))
    small = m.pick(size, size, mul(num(m.rng.randint(2, 9)), size), div(size, num(m.rng.randint(2, 9))), mul(sqrt(TWO), size))
    small = neg(small) if m.chance(0.4) else small
    left = put_for(left, var, small)
    return m.pick(
        lambda: left,
        lambda: left,
        lambda: neg(left),
        lambda: mul(m.positive(), left),
        lambda: div(left, m.positive()),
        lambda: mul(left, pow_(TEN, num(m.rng.randint(1, end)))),
        lambda: rel(m.pick(*RELATIONS), left, num(0)),
        lambda: add(num(m.whole(1)), left),
        lambda: call("abs", left),
        lambda: call(m.pick("ln", "sqrt", "atan", "exp"), left),
        lambda: div(ONE, left),
    )()


def put_for(tree, old, new):
    return new if tree == old else with_parts(tree, [put_for(t, old, new) for t in parts(tree)])


def sides(m):
    """On which side of a round number a value lies: next to it by proof, exactly on it, or a hair on the other side."""
    k = m.pick(m.rng.randint(1, 60), m.rng.randint(300, 700), m.rng.randint(900, 1600), m.rng.randint(1600, 3000))
    t = tiny(k)
    t = m.pick(t, t, mul(num(m.rng.randint(2, 9)), t), div(t, num(m.rng.randint(2, 9))), mul(PI, t))
    signed = neg(t) if m.chance(0.4) else t
    a = m.pick(ONE, ONE, num(m.rng.randint(2, 9)), ratio(m.rng.randint(1, 9), m.rng.randint(2, 9)), sqrt(TWO), PI, call("ln", num(3)))
    turn = mul(num(2 * m.rng.randint(1, 50)), PI)

    def around():
        """a + c cos x, with c as large as a, or a hair less or more."""
        hair = tiny(m.pick(2 * k, 2 * k, 2 * k + 1, 2 * k - 1, k, m.rng.randint(1, 3000)))
        c = m.pick(a, a, a, sub(a, hair), add(a, hair), mul(a, sub(ONE, hair)), mul(a, add(ONE, hair)))
        x = m.pick(
            signed,
            signed,
            turn,
            add(turn, signed),
            add(PI, signed),
            PI,
            num(m.rng.randint(1, 10**6)),
            m.positive(),
            pow_(TEN, num(m.rng.randint(1, 40))),
            num(m.pick(22, 44, 355, 710, 103993, 208341, 312689)),
        )
        return m.pick(add, sub)(a, mul(c, call("cos", x))) if m.chance(0.8) else add(neg(a), mul(c, call("cos", x)))

    def product():
        """e^s cos t: which of the two wins?"""
        s = mul(m.pick(ONE, ratio(1, 2), num(2), decimal("0.49"), decimal("0.51")), tiny(2 * k))
        other = m.pick(call("cos", tiny(k)), call("cos", mul(TWO, tiny(k))), div(ONE, call("cosh", tiny(k))), div(call("sin", tiny(k)), tiny(k)))
        return mul(call("exp", s), other)

    x, near = m.pick(
        lambda: (call("cos", signed), ONE),
        lambda: (call("cos", signed), ONE),
        lambda: (call("cosh", signed), ONE),
        lambda: (call("exp", signed), ONE),
        lambda: (pow_(E, signed), ONE),
        lambda: (pow_(m.positive(), signed), ONE),
        lambda: (call(m.pick("sinh", "sin", "tan", "atan", "tanh"), signed), num(0)),
        lambda: (call("tanh", num(m.rng.randint(1, 4000))), ONE),
        lambda: (call("atan", pow_(TEN, num(k))), div(PI, TWO)),
        lambda: (call("sin", add(div(PI, TWO), signed)), ONE),
        lambda: (div(call("sin", signed), signed), ONE),
        lambda: (mul(call("cos", t), call("cosh", t)), ONE),
        lambda: (add(call("cos", signed), call("cosh", signed)), TWO),
        lambda: (mul(a, call("cos", signed)), a),
        lambda: (product(), ONE),
        lambda: (product(), ONE),
        lambda: (around(), num(0)),
        lambda: (around(), num(0)),
        lambda: (around(), num(0)),
        lambda: (around(), num(0)),
        lambda: (call("ln", add(E, signed)), ONE),
    )()
    return m.pick(
        lambda: rel(m.pick(*RELATIONS), x, near),
        lambda: rel(m.pick(*RELATIONS), x, near),
        lambda: rel(m.pick(*RELATIONS), near, x),
        lambda: sub(x, near),
        lambda: sub(near, x),
        lambda: x,
        lambda: call(m.pick("sqrt", "ln", "acosh", "asin", "atanh"), x),
        lambda: call(m.pick("sqrt", "ln"), m.pick(sub(x, near), sub(near, x))),
    )()


def giants(m):
    """Numbers of a million digits and far more of which all the leading digits go: a B^N − B^M (a B^(N−M) − r) is r B^M."""
    base = m.pick(10, 10, 10, 10, 2, 3, 7, 12)
    j = m.pick(m.rng.randint(1, 40), m.rng.randint(1, 40), m.rng.randint(40, 400))
    r, length = m.pick(
        lambda: (num(m.rng.randint(1, 10**6)), 5),
        lambda: (pow_(num(3), num(j)), 0.48 * j),
        lambda: ((b := m.rng.randint(2, 9)) and pow_(num(b), num(j)), math.log10(b) * j),
        lambda: (add(pow_(TEN, num(j)), ONE), j),
        lambda: (sub(pow_(TEN, num(j)), ONE), j),
        lambda: (div(add(pow_(TEN, num(j)), ONE), num(7)), j),
        lambda: (div(add(pow_(TEN, num(j)), num(m.rng.randint(1, 6))), num(7)), j),
        lambda: (mul(num(m.rng.randint(2, 99)), pow_(TEN, num(j))), j + 1),
        lambda: (num(0), 0),
        lambda: (ONE, 0),
    )()
    # how many digits go: a calculator with room for so many and no more is in trouble at its own edge only
    lost = m.pick(m.rng.randint(1, 40), m.rng.randint(1, 1200), m.rng.randint(1, 5000), 2550 + m.rng.randint(-20, 20))
    d = max(1, round((lost + length) / math.log10(base)))
    size = m.rng.random()
    if size < 0.5:  # exponents that are written out
        around = 10**6 + m.rng.randint(-3000, 3000)  # some of what is left can be written out
        n = m.pick(around, around, m.rng.randint(10**6, 3 * 10**6), 10 ** m.rng.randint(6, 30), 10 ** m.rng.randint(6, 12) + m.rng.randint(1, 9999))
        top, low = num(n), num(n - d)
    else:
        top = m.pick(
            pow_(num(9), num(9)), pow_(TEN, num(m.rng.randint(7, 40))), pow_(num(7), num(m.rng.randint(8, 60))), pow_(num(9), pow_(num(9), num(9)))
        )
        low = sub(top, num(d))
    big, small = pow_(num(base), top), pow_(num(base), low)
    a = m.rng.randint(1, 9)
    r = neg(r) if m.chance(0.25) else r
    lead = pow_(num(base), num(d))
    lead = mul(num(a), lead) if a > 1 else lead
    inner = add(lead, r[1]) if r[0] == "neg" else sub(lead, r)
    first = mul(num(a), big) if a > 1 else big
    second = m.pick(lambda: mul(small, inner), lambda: mul(inner, small))()
    if m.chance(0.3):  # the same factor taken out of both
        b = m.rng.randint(2, 9)
        first, second, r = mul(num(b), first), mul(num(b), second), mul(num(b), r)
    left = sub(first, second) if m.chance(0.75) else add(neg(second), first)
    right = m.pick(lambda: mul(r, small), lambda: mul(small, r))()
    if m.chance(0.5):
        off = m.pick(ONE, num(m.rng.randint(1, 10**9)), pow_(TEN, num(m.rng.randint(1, 60))), small)
        right = m.pick(add, sub)(right, off)
    return m.pick(
        lambda: left,
        lambda: left,
        lambda: left,
        lambda: rel(m.pick("=", *RELATIONS), left, right),
        lambda: rel(m.pick("=", *RELATIONS), left, right),
        lambda: rel("=", right, left),
        lambda: sub(left, right),
        lambda: add(left, num(m.rng.randint(1, 10**9))),
        lambda: div(left, small),
        lambda: mod(left, num(m.rng.randint(2, 10**6))),
        lambda: rel(m.pick(*RELATIONS), left, num(0)),
        lambda: neg(left),
    )()


def runs(m):
    """0s and 9s across the cut, reached by a way that does not show them."""
    x = m.run()
    q = num(m.pick(3, 7, 9, 11, 13, 99, 101))
    other = num(m.rng.randint(1, 10**9), m.rng.randint(1, 9))
    return m.pick(
        lambda: x,
        lambda: neg(x),
        lambda: div(mul(x, q), q),
        lambda: mul(div(x, q), q),
        lambda: sub(add(x, other), other),
        lambda: sqrt(square(x)),
        lambda: call("exp", call("ln", x)),
        lambda: div(num(m.rng.randint(1, 10**5)), pow_(num(m.pick(2, 4, 5, 8)), num(m.rng.randint(1, 60)))),
        lambda: div(num(m.whole(1)), q),
        lambda: add(div(x, q), x),
        lambda: mul(x, num(1, m.rng.randint(1, 30))),
        lambda: mul(sqrt(x), sqrt(x)),
    )()


def angles(m):
    """Close to the multiples of π, and close to the poles."""
    f = m.pick("sin", "cos", "tan", "cot", "sec", "csc", "sin", "cos", "tan")
    n = m.rng.randint(0, 40)
    k = m.pick(n, n, m.pick(*SHARP) * 10 ** m.rng.randint(0, 25), 10 ** m.rng.randint(1, 60))
    turn = m.pick(
        lambda: mul(num(k), PI),
        lambda: div(mul(num(k), PI), num(m.pick(2, 2, 3, 4, 5, 6, 7, 8, 10, 12, 15, 17, 24))),
        lambda: div(PI, num(m.rng.randint(1, 60))),
    )()
    speck = tiny(m.pick(m.rng.randint(1, 30), m.places()))
    x = m.pick(
        lambda: turn,
        lambda: turn,
        lambda: m.pick(add, sub)(turn, speck),
        lambda: num(m.pick(*NEAR_PI)),
        lambda: num(10 ** m.rng.randint(1, 40)),
        lambda: num(m.whole()),
        lambda: ("deg", num(m.pick(15, 15, 18, 1, 90, 180, 36, 10) * m.rng.randint(0, 48))),
        lambda: ("deg", num(m.rng.randint(0, 7200), 1)),
        lambda: neg(turn),
        lambda: m.surd(),
        lambda: ("deg", m.pick(add, sub)(num(90 * m.rng.randint(0, 5)), speck)),
        lambda: div(num(m.pick(*NEAR_PI)), TWO),
        lambda: mul(E, num(k)),
        lambda: call("atan", m.positive()),
    )()
    y = call(f, x)
    return m.pick(
        lambda: y,
        lambda: y,
        lambda: y,
        lambda: square(y),
        lambda: div(ONE, y),
        lambda: add(y, num(m.rng.randint(0, 3))),
        lambda: call("a" + m.pick("sin", "cos", "tan"), y),
        lambda: sub(call("sin", x), call("sin", turn)),
        lambda: mul(y, call(m.pick("sin", "cos"), turn)),
    )()


def sizes(m):
    """Very large beside very small."""
    k = m.pick(m.rng.randint(1, 60), m.rng.randint(60, 600), m.rng.randint(600, 3500))
    big = m.pick(pow_(TEN, num(k)), pow_(num(m.rng.randint(2, 30)), num(k)), call("exp", num(k)), call("sinh", num(k)), pow_(PI, num(k)))
    speck = m.pick(
        tiny(k),
        pow_(num(m.rng.randint(2, 30)), num(-k)),
        call("exp", num(-k)),
        pow_(num(1, m.rng.randint(1, 4)), num(k % 300 + 1)),
        div(num(m.whole(1)), pow_(num(m.pick(3, 6, 7)), num(k))),
    )
    x = m.leaf()
    return m.pick(
        lambda: big,
        lambda: speck,
        lambda: speck,
        lambda: neg(speck),
        lambda: mul(big, speck),
        lambda: sub(add(big, x), big),
        lambda: add(x, speck),
        lambda: sub(add(x, speck), x),
        lambda: div(speck, big),
        lambda: mul(speck, x),
        lambda: call("ln", big),
        lambda: call("sqrt", speck),
        lambda: call("sin", speck),
        lambda: rel(m.pick(*RELATIONS), speck, num(0)),
        lambda: call("atan", big),
        lambda: sub(ONE, call("tanh", num(k))),
        lambda: call("log", speck),
        lambda: mul(x, tiny(m.rng.randint(10, 14))),
        lambda: mod(big, num(m.rng.randint(2, 1000))),
        lambda: num(m.rng.randint(1, 10**4), m.rng.randint(9, 40)),
        lambda: div(sub(call("exp", speck), ONE), speck),
    )()


def same_twice(m):
    """Two ways to write one number."""
    a, b = (num(m.rng.randint(2, 30)) for _ in "ab")
    n, k = m.rng.randint(2, 9), m.rng.randint(1, 40)
    x, y, t = m.positive(), m.positive(), m.inside()
    p, q = m.rng.randint(1, 9), m.rng.randint(2, 7)
    turns = mul(num(2 * m.pick(k, 10 ** m.rng.randint(1, 30))), PI)
    s = lambda f, z: square(call(f, z))
    r = lambda i: sqrt(num(i))
    return m.pick(
        lambda: (add(s("sin", x), s("cos", x)), ONE),
        lambda: (sub(s("cosh", x), s("sinh", x)), ONE),
        lambda: (call("sin", mul(TWO, x)), mul(mul(TWO, call("sin", x)), call("cos", x))),
        lambda: (call("cos", mul(TWO, x)), sub(ONE, mul(TWO, s("sin", x)))),
        lambda: (call("tan", x), div(call("sin", x), call("cos", x))),
        lambda: (mul(call("cot", x), call("tan", x)), ONE),
        lambda: (sub(s("sec", x), s("tan", x)), ONE),
        lambda: (call("ln", mul(x, y)), add(call("ln", x), call("ln", y))),
        lambda: (call("ln", pow_(x, num(k))), mul(num(k), call("ln", x))),
        lambda: (call("exp", call("ln", x)), x),
        lambda: (call("ln", pow_(E, x)), x),
        lambda: (mul(sqrt(a), sqrt(b)), sqrt(mul(a, b))),
        lambda: (add(sqrt(a), sqrt(b)), sqrt(add(add(a, b), mul(TWO, sqrt(mul(a, b)))))),
        lambda: (call("abs", sub(sqrt(a), sqrt(b))), sqrt(sub(add(a, b), mul(TWO, sqrt(mul(a, b)))))),
        lambda: (mul(add(sqrt(a), sqrt(b)), sub(sqrt(a), sqrt(b))), sub(a, b)),
        lambda: (add(call("root", num(3), add(TWO, r(5))), call("root", num(3), sub(TWO, r(5)))), ONE),
        lambda: (call("root", num(3), add(num(7), mul(num(5), r(2)))), add(ONE, r(2))),
        lambda: (sqrt(add(num(3), mul(TWO, r(2)))), add(ONE, r(2))),
        lambda: (sqrt(add(num(97), mul(num(56), r(3)))), add(num(7), mul(num(4), r(3)))),
        lambda: (add(sqrt(add(num(5), mul(TWO, r(6)))), sqrt(sub(num(5), mul(TWO, r(6))))), mul(TWO, r(3))),
        lambda: (sub(mul(num(4), call("atan", ratio(1, 5))), call("atan", ratio(1, 239))), div(PI, num(4))),
        lambda: (add(call("atan", ratio(1, 2)), call("atan", ratio(1, 3))), div(PI, num(4))),
        lambda: (add(add(call("atan", ONE), call("atan", TWO)), call("atan", num(3))), PI),
        lambda: (add(call("asin", t), call("acos", t)), div(PI, TWO)),
        lambda: (add(call("atan", x), call("atan", div(ONE, x))), div(PI, TWO)),
        lambda: (call("cos", div(PI, num(5))), div(add(ONE, r(5)), num(4))),
        lambda: (call("tan", div(PI, num(8))), sub(r(2), ONE)),
        lambda: (call("cos", div(PI, num(12))), div(add(r(6), r(2)), num(4))),
        lambda: (add(sub(call("cos", ratio_pi(1, 7)), call("cos", ratio_pi(2, 7))), call("cos", ratio_pi(3, 7))), ratio(1, 2)),
        lambda: (mul(mul(call("sin", ratio_pi(1, 7)), call("sin", ratio_pi(2, 7))), call("sin", ratio_pi(3, 7))), div(r(7), num(8))),
        lambda: (mul(mul(call("sin", ("deg", num(10))), call("sin", ("deg", num(50)))), call("sin", ("deg", num(70)))), num(125, 3)),
        lambda: (call("log", a, pow_(a, num(k))), num(k)),
        lambda: (call("log", a, x), div(call("ln", x), call("ln", a))),
        lambda: (mul(call("log", a, b), call("log", b, a)), ONE),
        lambda: (pow_(x, ratio(p, q)), call("root", num(q), pow_(x, num(p)))),
        lambda: (call("asinh", x), call("ln", add(x, sqrt(add(square(x), ONE))))),
        lambda: (call("acosh", add(x, ONE)), call("ln", add(add(x, ONE), sqrt(sub(square(add(x, ONE)), ONE))))),
        lambda: (call("sinh", x), div(sub(pow_(E, x), pow_(E, neg(x))), TWO)),
        lambda: (call("tanh", x), div(call("sinh", x), call("cosh", x))),
        lambda: (square(add(sqrt(a), y)), add(add(a, mul(mul(TWO, sqrt(a)), y)), square(y))),
        lambda: (mul(pow_(a, x), pow_(a, y)), pow_(a, add(x, y))),
        lambda: (pow_(pow_(a, x), y), pow_(a, mul(x, y))),
        lambda: (pow_(pow_(r(2), r(2)), r(2)), TWO),
        lambda: (call(m.pick("sin", "cos"), add(x, turns)), call(m.pick("sin", "cos"), x)),
        lambda: (call("sin", sub(PI, x)), call("sin", x)),
        lambda: (call("tan", add(x, mul(num(k), PI))), call("tan", x)),
        lambda: (call("sin", ("deg", num(k))), call("sin", div(mul(num(k), PI), num(180)))),
        lambda: (add(x, ("pct", a)), mul(x, add(ONE, div(a, num(100))))),
        lambda: (square(div(add(ONE, r(5)), TWO)), add(div(add(ONE, r(5)), TWO), ONE)),
        lambda: (call("sin", call("asin", t)), t),
        lambda: (call("asin", call("sin", x)), x),
        lambda: (call("atan", call("tan", x)), x),
        lambda: (call("cos", call("atan", x)), div(ONE, sqrt(add(ONE, square(x))))),
        lambda: (div(ONE, add(sqrt(a), sqrt(b))), div(sub(sqrt(a), sqrt(b)), sub(a, b))),
        lambda: (ratio(p, q), div(num(p * k), num(q * k))),
        lambda: (div(call("ln", pow_(a, num(n))), call("ln", a)), num(n)),
        lambda: (("fact", num(k)), mul(num(k), ("fact", num(k - 1)))),
        lambda: (sqrt(square(m.small())), m.small()),
        lambda: (call("atanh", t), div(call("ln", div(add(ONE, t), sub(ONE, t))), TWO)),
    )()


def ratio_pi(p, q):
    return div(mul(num(p), PI) if p > 1 else PI, num(q))


def equal(m):
    """Equal numbers written in two ways, wherever it matters that they are equal, and sometimes a hair apart."""
    a, b = same_twice(m)
    if m.chance(0.5):
        a, b = b, a
    if m.chance(0.25):
        b = m.pick(add, sub)(b, tiny(m.places()))
    kind = m.rng.random()
    if kind < 0.35:
        return rel(m.pick(*RELATIONS, "="), a, b)
    if kind < 0.5:
        return sub(a, b)
    if kind < 0.6:
        return div(a, b)
    if kind < 0.65:
        return add(sub(a, b), num(m.whole()))
    if kind < 0.7:
        return a
    return m.use_zero(sub(a, b), div(a, b))


def large_primes(m):
    """Roots and logarithms of numbers that share a prime too large to be met by dividing."""
    p, q = (num(int(gmpy2.next_prime(m.rng.randrange(8200, 10 ** m.rng.randint(4, 9))))) for _ in range(2))
    k = m.pick(2, 2, 3)
    root = sqrt if k == 2 else lambda x: call("root", num(k), x)
    times, once = m.pick(ONE, PI, E, call("ln", num(2)), call("sin", ONE)), pow_(p, num(k - 1)) if k > 2 else p
    kind = m.rng.random()
    if kind < 0.2:
        ln = m.pick("ln", "log")
        a, b = call(ln, mul(p, q)), add(call(ln, p), call(ln, q))
    elif kind < 0.4:
        a, b = root(mul(pow_(p, num(k)), q)), mul(p, root(q))
    else:
        a, b = mul(root(mul(once, q)), root(p)), mul(p, root(q))
    if m.chance(0.2):
        b = m.pick(add, sub)(b, tiny(m.places()))
    a, b = (x if times == ONE else mul(x, times) for x in (a, b))
    return m.pick(
        lambda: sub(a, b),
        lambda: add(sub(a, b), ratio(m.rng.randint(1, 9), m.rng.randint(1, 9))),
        lambda: rel(m.pick(*RELATIONS), a, b),
        lambda: div(a, b),
        lambda: add(a, b),
        lambda: a,
    )()


def limits(m):
    """Sums with some tens to a thousand terms when they are multiplied out, and up to two dozen roots that have a root inside: about where a form ends."""
    doubled = m.pick(0, m.rng.randint(0, 7), m.rng.randint(5, 7), m.rng.randint(5, 7))  # so many factors of two terms each
    size = m.pick(m.rng.uniform(3, 11), 5, 7, 8, 8, 8, 9, 9, 10)  # limits are powers of two, and some faults show at the last sum that still fits
    terms = max(1, round(2 ** (size - doubled)))
    large, angles_too, apart = m.chance(0.5 if doubled else 0.2), m.chance(0.4), m.chance(0.4)
    last = None
    factors = [add(num(m.pick(1, 1, 2, 3)), sqrt(num(p))) for p in m.rng.sample(PRIMES[: m.pick(7, 12)], doubled)]
    dealt = m.rng.sample(LONGER_PRIMES, len(LONGER_PRIMES)) if m.chance(0.5) else []  # each prime once, as many different ones as there can be
    of_primes, many = m.chance(0.5), m.pick(8, m.rng.randint(3, 8))

    def long_number():
        if not of_primes:
            return int(gmpy2.next_prime(m.rng.randrange(8200, 10 ** m.rng.randint(5, 18))))
        return math.prod(m.rng.sample(LONGER_PRIMES[:14], many) if len(dealt) < many else [dealt.pop() for _ in range(many)])

    def part():
        a, b = m.rng.randint(2, 30), m.pick(2, 2, 3, 5, m.rng.randint(2, 40))
        if angles_too and m.chance(0.5):
            out = call(m.pick("sin", "cos", "tan"), ratio_pi(m.rng.randint(1, 6), m.pick(5, 7, 8, 9, 10, 11, 12, 13, 16, 24)))
        else:
            out = sqrt(m.pick(add, sub if a * a > b else add)(num(a), sqrt(num(b))))
        if large:
            nonlocal last
            if last is None or m.chance(0.5):
                last = sqrt(num(long_number()))
            out = mul(out, last)
        return out

    def joined(join, items):
        return functools.reduce(join, items)

    length = 12 + 14 * large + 7 * doubled * apart  # characters of one product, of some 300 for all
    products = [part() for _ in range(min(terms, max(1, (300 - 7 * doubled * (not apart)) // length)))]
    if apart:
        x = joined(add, [joined(mul, [product, *factors]) for product in products])
    else:
        x = joined(mul, [joined(add, products), *factors])
    made = m.pick(
        lambda: x,
        lambda: div(ONE, x),
        lambda: div(ONE, x),
        lambda: call("ln", x),
        lambda: sqrt(x),
        lambda: pow_(x, num(m.pick(-3, -2, 2, 3))),
        lambda: pow_(x, ratio(m.pick(-1, 1, 2), 3)),
    )()
    found = m.cut_value(made, m.rng.randint(1, 30)) if m.chance(0.3) else None
    if found is None:
        return made
    close = neg(decimal(found[1])) if found[0] else decimal(found[1])
    return rel(m.pick(*RELATIONS), made, close)


def cancelling(m):
    """Fractions of sums in few letters (logarithms, π, e, roots), where much cancels, or all of it but a little."""
    parts = m.rng.sample(
        [
            lambda: call("ln", num(m.rng.choice([2, 3, 5, 6, 7, 10, 12, 30]))),
            lambda: call("log", num(m.rng.randint(2, 99), m.pick(0, 1, 1, 2))),
            lambda: PI,
            lambda: E,
            lambda: sqrt(num(m.rng.choice([2, 3, 5, 6, 7]))),
            lambda: call("ln", num(m.rng.randint(2, 99), 1)),
            lambda: ("pow", E, num(m.rng.choice([2, 3, -1]))),
            lambda: call("root", num(3), num(m.rng.randint(2, 9))),
        ],
        m.rng.randint(1, 3),
    )
    parts = [part() for part in parts]

    def total():
        out = num(m.rng.randint(1, 9))
        for part in m.rng.sample(parts, m.rng.randint(1, len(parts))):
            term = part if m.chance(0.5) else mul(num(m.rng.randint(2, 9)), part)
            out = m.pick(add, sub)(out, term) if m.chance(0.7) else m.pick(add, sub)(term, out)
        return out

    def power(x, most=9):
        k = m.rng.randint(1, most)
        return x if k == 1 else pow_(x, num(k))

    a, b, c = total(), total(), total()
    x = m.rng.choice(parts)
    sure = m.pick(
        lambda: (div(sub(square(a), square(b)), sub(a, b)), add(a, b)),
        lambda: (add(div(a, b), div(c, b)), div(add(a, c), b)),
        lambda: (add(div(a, b), div(b, a)), div(add(square(a), square(b)), mul(a, b))),
        lambda: (sub(div(ONE, a), div(ONE, add(a, ONE))), div(ONE, mul(a, add(a, ONE)))),
        lambda: (div(power(mul(a, b), 4), pow_(b, num(5))), None),
        lambda: (mul(power(div(a, b)), power(div(b, a))), None),
        lambda: (div(sub(pow_(a, num(3)), pow_(b, num(3))), sub(a, b)), add(add(square(a), mul(a, b)), square(b))),
        lambda: (mul(power(x), power(div(a, x))), None),
        lambda: (div(power(x), power(m.rng.choice(parts))), None),
        lambda: (div(ONE, add(ONE, div(ONE, add(ONE, div(ONE, a))))), div(add(a, ONE), add(mul(TWO, a), ONE))),
        lambda: (add(div(ONE, sub(a, b)), div(ONE, sub(b, a))), num(0)),
    )()
    left, right = sure
    if right is None:
        return m.pick(lambda: left, lambda: left, lambda: add(left, total()), lambda: div(ONE, left))()
    if m.chance(0.2):
        right = m.pick(add, sub)(right, tiny(m.places()))
    return m.pick(
        lambda: rel(m.pick("=", *RELATIONS), left, right),
        lambda: sub(left, right),
        lambda: left,
        lambda: left,
        lambda: div(left, right),
        lambda: m.use_zero(sub(left, right), ONE),
    )()


# Sums that were famous for the digits of π: (factor, number) for factor × atan(1 ÷ number), and how many quarters of π they make.
FAMOUS = [
    ([(4, 5), (-1, 239)], 1),
    ([(16, 5), (-4, 239)], 4),
    ([(1, 2), (1, 3)], 1),
    ([(2, 3), (1, 7)], 1),
    ([(12, 18), (8, 57), (-5, 239)], 1),
    ([(6, 8), (2, 57), (1, 239)], 1),
    ([(44, 57), (7, 239), (-12, 682), (24, 12943)], 1),
    ([(12, 49), (32, 57), (-5, 239), (12, 110443)], 1),
]


def turned(terms):
    """The product of (q + pi)^c over all c × atan(p ÷ q): its angle is their sum, but for whole turns."""
    x, y = 1, 0
    for c, p, q in terms:
        for _ in range(abs(c)):
            u, v = q, p if c > 0 else -p
            x, y = x * u - y * v, x * v + y * u
    return x, y


def arctangents(m):
    """Sums of arctangents of fractions that are quarters of π exactly, or miss them by a little, or by half a turn."""
    if m.chance(0.25):
        terms, quarters = m.rng.choice(FAMOUS)
        terms = [(c, 1, n) for c, n in terms]
    else:
        largest, power = m.pick((9, 3), (9, 3), (30, 2), (300, 2), (9, 40))
        terms = [
            (m.pick(1, 1, 1, -1, m.rng.randint(-power, power)), m.pick(1, 1, m.rng.randint(1, largest)), m.rng.randint(1, largest))
            for _ in range(m.rng.randint(1, 4))
        ]
        terms = [term for term in terms if term[0]] or [(2, 1, 3)]
        # the last one fills up what is missing to a quarter
        x, y = turned(terms)
        for _ in range(m.rng.randint(0, 3)):
            x, y = x - y, x + y
        shared = math.gcd(x, y)
        x, y = x // shared, y // shared
        if x and y:
            terms.append((-1, y, x) if x > 0 else (-1, -y, -x))
        near = sum(c * math.atan2(p * (1 if q > 0 else -1), abs(q)) for c, p, q in terms) / (math.pi / 4)
        quarters = round(near)
        m.rng.shuffle(terms)
    miss = m.rng.random() * 0.8
    if miss < 0.1:
        quarters += m.pick(-4, 4, 4, 8, 1, -1, 2)
    elif miss < 0.25:  # the longest fraction is off by the least there is
        at = max(range(len(terms)), key=lambda i: abs(terms[i][2]))
        c, p, q = terms[at]
        terms[at] = m.pick((c, p + 1, q), (c, p - 1, q), (c, p, q + 1))
    elif miss < 0.3:
        c, p, q = terms[0]
        terms[0] = (c + m.pick(-1, 1), p, q)
    total = None
    for c, p, q in terms:
        if not c or not q:
            continue
        x = num(abs(p)) if q == 1 else ratio(abs(p), q)
        if p < 0 and m.chance(0.5):
            x, p = neg(x), -p
        angle = call("atan", x)
        angle = angle if abs(c) == 1 else mul(num(abs(c)), angle)
        minus = (c < 0) != (p < 0)
        if total is None:
            total = neg(angle) if minus else angle
        else:
            total = (sub if minus else add)(total, angle)
    total = total or call("atan", ONE)
    if quarters == 0:
        goal = num(0)
    elif quarters % 4:
        goal = ratio_pi(quarters, 4)
    else:
        goal = m.pick(PI if quarters == 4 else mul(num(quarters // 4), PI), div(mul(num(quarters), PI), num(4)))
    if 0.3 <= miss < 0.45:
        goal = m.pick(add, sub)(goal, tiny(m.places()))
    kind = m.rng.random()
    if kind < 0.4:
        return rel(m.pick("=", *RELATIONS), *((total, goal) if m.chance(0.7) else (goal, total)))
    if kind < 0.6:
        return sub(total, goal)
    if kind < 0.7:
        return m.use_zero(sub(total, goal), div(total, goal) if quarters else ONE)
    return m.pick(
        lambda: total,
        lambda: div(total, PI),
        lambda: call(m.pick("sin", "cos", "tan"), total),
        lambda: mul(num(4), total),
        lambda: rel("=", mul(num(4), total), mul(num(quarters), PI)),
        lambda: call("abs", sub(total, goal)),
    )()


def corner(m):
    """A right triangle with three whole sides, (a, b, c) with a² + b² = c²."""
    p, q = m.rng.randint(1, m.pick(6, 6, 40, 3000)), m.rng.randint(1, m.pick(6, 6, 40, 3000))
    if p == q:
        q += 1
    p, q = max(p, q), min(p, q)
    k = m.pick(1, 1, 1, 2, 5)
    sides = [k * (p * p - q * q), k * 2 * p * q]
    m.rng.shuffle(sides)
    return *sides, k * (p * p + q * q)


def triangles(m):
    """Angles of right triangles with whole sides, named by any two of them, their sums, and sin, cos and tan of their multiples: all fractions."""

    def angle(x, y, r):
        """The angle whose tan is y ÷ x."""
        return m.pick(
            lambda: call("atan", ratio(y, x)),
            lambda: call("asin", ratio(y, r)),
            lambda: call("acos", ratio(x, r)),
            lambda: sub(div(PI, TWO), call("asin", ratio(x, r))),
            lambda: sub(div(PI, TWO), call("atan", ratio(x, y))),
        )()

    def times(k, t):
        return t if k == 1 else mul(num(k), t)

    a, b, c = corner(m)
    if m.chance(0.4):  # sin, cos and tan of a sum of multiples
        terms, total = [], None
        for _ in range(m.pick(1, 1, 2, 3)):
            if m.chance(0.5):
                x, y = m.rng.randint(1, 9), m.rng.randint(1, 9)
                one = call("atan", ratio(y, x))
            else:
                x, y, r = corner(m)
                one = angle(x, y, r)
            k = m.pick(1, 2, 3, m.rng.randint(1, 12), m.rng.randint(1, 60))
            terms.append((k, y, x))
            total = times(k, one) if total is None else m.pick(add, add)(total, times(k, one))
        x, y = turned(terms)
        name = m.pick("sin", "cos", "tan")
        if name == "tan":
            value = ratio(abs(y), abs(x)) if x else num(0)
            value = neg(value) if x * y < 0 else value
        else:
            square_of_r = x * x + y * y
            r = math.isqrt(square_of_r)
            z = y if name == "sin" else x
            value = ratio(abs(z), r) if r * r == square_of_r else div(num(abs(z)), sqrt(num(square_of_r)))
            value = neg(value) if z < 0 else value
        left = call(name, total)
        if m.chance(0.3):
            value = m.pick(add, sub)(value, tiny(m.places()))
        return m.pick(lambda: left, lambda: left, lambda: rel(m.pick("=", *RELATIONS), left, value), lambda: sub(left, value))()
    left = angle(a, b, c)
    kind = m.rng.random()
    if kind < 0.35:
        right = angle(a, b, c)
    elif kind < 0.55:
        left, right = add(left, angle(b, a, c)), div(PI, TWO)
    elif kind < 0.8:  # two angles make a third, as long as they do not go beyond a right one
        d, e, f = corner(m)
        x, y = a * d - b * e, b * d + a * e
        left = add(left, angle(d, e, f))
        right = angle(x, y, c * f) if x > 0 else sub(PI, angle(-x, y, c * f)) if x < 0 else div(PI, TWO)
    else:  # twice an angle
        x, y = a * a - b * b, 2 * a * b
        left = mul(TWO, left)
        right = angle(x, y, c * c) if x > 0 else sub(PI, angle(-x, y, c * c))
    miss = m.rng.random()
    if miss < 0.25:
        right = m.pick(add, sub)(right, tiny(m.places()))
    elif miss < 0.5:  # the least step away in the longest fraction
        right = off_by_one(m, right)
    return m.pick(
        lambda: rel(m.pick("=", *RELATIONS), left, right),
        lambda: rel("=", right, left),
        lambda: sub(left, right),
        lambda: m.use_zero(sub(left, right), div(left, right)),
        lambda: call(m.pick("sin", "cos", "tan"), left),
    )()


def off_by_one(m, tree):
    """The tree with its longest whole number one more or one less."""
    longest = max((t for t in walk(tree) if t[0] == "num"), key=lambda t: len(t[1]), default=None)

    def changed(t):
        if t == longest:
            return num(max(1, int(t[1]) + m.pick(-1, 1)))
        return with_parts(t, [changed(p) for p in parts(t)])

    return changed(tree)


def powers_of_sums(m):
    """Quotients and products of powers of one sum, which has roots of sums in it: all of it cancels but one power."""

    def inner():
        return m.pick(
            PI, E, ONE, TWO, num(m.rng.randint(2, 9)), sqrt(num(m.rng.choice([2, 3, 5, 7]))), call("ln", num(m.rng.randint(2, 9))), ratio(1, 3)
        )

    def total(depth):
        a, b = inner(), inner()
        if depth and m.chance(0.75):
            root = m.pick(sqrt, sqrt, lambda x: call("root", num(3), x))
            b = root(total(depth - 1))
        a, b = (b, a) if m.chance(0.3) else (a, b)
        return add(a, b) if m.chance(0.8) else sub(a, b)

    base = total(m.pick(1, 1, 2))
    other = total(1) if m.chance(0.3) else None
    ups, downs, k = [], [], 0
    for _ in range(m.rng.randint(2, 4)):
        n = m.rng.randint(1, 6)
        up = m.chance(0.55) or not ups
        k += n if up else -n
        written = pow_(base, num(n)) if n > 1 else base
        (ups if up else downs).append(written)
    if other is not None:
        n = m.rng.randint(1, 4)
        ups.append(pow_(other, num(n)))
        downs.append(pow_(other, num(n)))

    def product(list_):
        m.rng.shuffle(list_)
        out = list_[0]
        for t in list_[1:]:
            out = mul(out, t)
        return out

    left = div(product(ups), product(downs)) if downs else product(ups)
    right = ONE if k == 0 else base if k == 1 else pow_(base, num(k)) if k > 0 else div(ONE, pow_(base, num(-k)))
    if m.chance(0.3):
        right = m.pick(add, sub)(right, tiny(m.places()))
    if m.chance(0.35):
        name = m.pick("sin", "cos", "sqrt", "exp", "atan", "ln")
        left, right = call(name, left), call(name, right)
    return m.pick(
        lambda: rel(m.pick("=", *RELATIONS), left, right),
        lambda: rel("=", left, right),
        lambda: left,
        lambda: sub(left, right),
        lambda: m.use_zero(sub(left, right), ONE),
    )()


def one_or_two(m):
    """Two writings of one number, or of two that differ by very little."""
    return asked_as_one(m, *twins.pair(m, same_twice))


def powers_of_e(m):
    """Two of them with one exponent in two writings, or with exponents that differ by a hair."""
    return asked_as_one(m, *twins.named(m, same_twice, [lambda m: twins.exponentials(m, same_twice)]))


def next_to_one(m):
    """Powers, roots and products of quotients next to 1, from a thousand to a hundred million digits long: which side they are on takes none of them."""

    def long():
        base = m.pick(10, 10, 2, 3, 7, 12)
        length = 10 ** m.rng.uniform(3, 8)
        exponent = length / math.log10(base)
        if m.chance(0.4):  # as people write it
            exponent = float(f"{exponent:.0e}")
        return m.pick(*[pow_(num(base), num(int(exponent)))] * 8, pow_(num(9), pow_(num(9), num(9))), ("fact", num(int(exponent / 7) + 300)))

    def quotient():
        """And on which side of 1 it is."""
        a = long()
        p, q = m.rng.sample(range(-9, 10), 2)
        beside = lambda p: (a if p == 0 else (add if p > 0 else sub)(a, num(abs(p))))
        return m.pick(
            (div(beside(p), beside(q)), p - q), (div(beside(p), beside(q)), p - q), ((add if p > q else sub)(ONE, div(num(abs(p - q)), a)), p - q)
        )

    def powered():
        x, side = quotient()
        n, k = m.size(2, 200), m.rng.randint(2, 7)
        return m.pick(
            lambda: (pow_(x, num(n)), side),
            lambda: (pow_(x, num(n)), side),
            lambda: (pow_(x, num(n)), side),
            lambda: (pow_(x, neg(num(n))), -side),
            lambda: (pow_(x, ratio(n, k)), side),
            lambda: (pow_(sqrt(x), num(n)), side),
            lambda: (pow_(pow_(x, num(n)), num(k)), side),
            lambda: (sqrt(x), side),
            lambda: (call("root", num(n), x), side),
        )()

    x, side = powered()
    if m.chance(0.25):
        y, other = powered()
        divided = m.chance(0.5)
        x, other = (div(x, y), -other) if divided else (mul(x, y), other)
        side = side if (side > 0) == (other > 0) else None  # else the larger of the two tells
    if m.chance(0.25):
        x, side = div(ONE, x), None if side is None else -side
    known = None if side is None else (side > 0) - (side < 0)
    if m.chance(0.35):
        m.known = twins.asked_of(m, x, ONE, known)
        return m.known[0]
    return m.pick(x, x, x, x, neg(x), div(neg(ONE), x), sub(x, ONE))


def barely_beside_one(m):
    """What a power of π, of e, of a root or of a logarithm leaves beside 1, mostly about as far behind the mark as a calculator looks."""
    n, end = m.size(1, 200), m.digits + 1000
    places = m.pick(end + m.rng.randint(0, 60), end + m.rng.randint(0, 60), end + m.rng.randint(-40, 40), 1000 + m.rng.randint(-40, 40))
    places = max(n, m.pick(places, places, places, m.digits + m.rng.randint(1, 12), m.size(10, 5000)))
    by = m.pick(E, sqrt(num(m.pick(2, 3, 5))), call("ln", num(m.rng.randint(3, 9))), add(ONE, PI), call("sin", ONE), num(m.rng.randint(2, 9)))
    by = m.pick(PI, by)
    ten = pow_(TEN, num(-(-places // n)))
    small = m.pick(
        lambda: pow_(mul(ten, by), num(-n)),
        lambda: pow_(mul(ten, by), num(-n)),
        lambda: pow_(mul(ten, by), num(-n)),
        lambda: pow_(div(by, ten), num(n)),
        lambda: pow_(div(by, ten), num(n)),
        lambda: div(ONE, pow_(mul(by, ten), num(n))),
        lambda: div(by, pow_(TEN, num(places))),
        lambda: pow_(PI, num(-2 * places)),
        lambda: call("exp", num(-2 * places)),
    )()
    k = num(m.size(2, 200))
    x, side = m.pick(
        lambda: (add(ONE, small), 1),
        lambda: (add(ONE, small), 1),
        lambda: (sub(ONE, small), -1),
        lambda: (sub(ONE, small), -1),
        lambda: (div(by, add(by, small)), -1),
        lambda: (call("cos", small), -1),
        lambda: (call("cosh", small), 1),
        lambda: (call("exp", small), 1),
        lambda: (add(ONE, call(m.pick("sin", "tan", "atan", "sinh"), small)), 1),
    )()
    for _ in range(m.pick(0, 1, 1, 2)):
        x, side = m.pick(
            lambda: (div(ONE, x), -side),
            lambda: (div(ONE, x), -side),
            lambda: (sqrt(x), side),
            lambda: (sqrt(x), side),
            lambda: (sqrt(x), side),
            lambda: (pow_(x, k), side),
            lambda: (pow_(x, neg(k)), -side),
            lambda: (call("root", k, x), side),
        )()
    if m.chance(0.35):
        m.known = twins.asked_of(m, x, ONE, side)
        return m.known[0]
    t = num(m.rng.randint(2, 99), m.pick(0, 1))
    return m.pick(x, x, x, neg(x), mul(t, x), div(x, t), sub(x, ONE))


def any_size(m):
    """Powers, roots, factorials and powers of ten with a number of any size in them."""
    base = m.pick(
        num(m.size(2, 100)), num(m.rng.randint(2, 99), 1), ratio(m.rng.randint(1, 9), m.rng.randint(2, 9)), sqrt(num(m.pick(2, 3, 5, 7))), PI, E
    )
    whole = num(m.size(2, 100))
    n, long = m.size(2, 3000), m.size(2, 2**26)
    k = m.size(1, min(long, 200))
    x = m.pick(
        lambda: pow_(base, num(n)),
        lambda: pow_(base, num(-n)),
        lambda: pow_(neg(base), num(n)) if m.chance(0.5) else pow_(add(ONE, base), num(n)),
        lambda: pow_(whole, num(long)),
        lambda: pow_(whole, num(-long)),
        lambda: mod(pow_(whole, num(m.size(2, 2**64))), num(m.size(2, 2**64))),
        lambda: pow_(TEN, num(m.pick(long, -long))),
        lambda: pow_(TEN, num(m.pick(n, -n))),
        lambda: mul(whole, pow_(TEN, num(m.pick(n, -n, long, -long)))),
        lambda: call("root", num(m.size(2, 2**26)), base),
        lambda: call("root", num(m.size(2, 200)), base),
        lambda: call("root", num(m.size(2, 200)), pow_(whole, num(m.size(2, 200)))),
        lambda: pow_(base, ratio(m.size(1, 200), m.size(2, 200))),
        lambda: ("fact", num(long)),
        lambda: ("fact", num(m.size(2, 200))),
        lambda: div(("fact", num(long)), ("fact", num(long - k))),
        lambda: div(("fact", num(n)), pow_(whole, num(n))),
        lambda: call(m.pick("sin", "cos", "tan", "exp", "ln", "log", "atan", "tanh", "sqrt"), num(m.size(2, 2**14))),
    )()
    if m.chance(0.75):
        return x
    y = num(m.rng.randint(1, 99))
    return m.pick(lambda: add(x, y), lambda: sub(x, y), lambda: div(y, x), lambda: rel(m.pick(*RELATIONS), x, y), lambda: neg(x))()


def beyond_digits(m):
    """Values like e^(10^30), of which no digit can be had: they have a sign and an order all the same."""
    m.known = twins.beyond_digits(m)
    return m.known[0]


def asked_as_one(m, left, right, equal):
    if m.chance(0.25):
        return left  # its digits, and its exact form beside them
    sign = m.pick("=", "=", "=", *RELATIONS, None)
    tree = rel(sign, left, right) if sign else div(ONE, sub(left, right))
    m.known = tree, twins.ruled_out(sign, equal, twins.about(left) is not None and twins.about(right) is not None)
    return tree


def powers(m):
    """Negative bases, and exponents that are fractions, in and out of disguise."""
    base = m.pick(
        num(-m.rng.randint(1, 10)),
        num(-8),
        num(-27),
        num(-32),
        num(-1),
        neg(ratio(1, 8)),
        num(-m.rng.randint(1, 99), 1),
        neg(sqrt(TWO)),
        neg(PI),
        num(m.rng.randint(0, 64)),
        num(m.rng.randint(1, 99), 2),
    )
    p, q = m.rng.randint(-9, 9), m.rng.randint(1, 9)
    k = m.rng.randint(2, 4)
    exponent = m.pick(
        ratio(p, q),
        ratio(p, q),
        ratio(p * k, q * k),
        num(p),
        num(m.rng.randint(1, 30), 1),
        num(m.rng.randint(0, 40) * 2, 1),
        div(sqrt(num(4)), num(6)),
        div(call("ln", E), num(3)),
        sqrt(TWO),
        PI,
        neg(num(m.rng.randint(1, 30), 1)),
        div(num(p), sqrt(num(9))),
    )
    x = m.pick(
        pow_(base, exponent),
        pow_(base, exponent),
        call("root", num(m.pick(*range(-4, 10))), base),
        call("root", exponent, base),
        neg(pow_(base, exponent)),
        pow_(pow_(base, TWO), ratio(1, 2)),
        pow_(base, pow_(num(m.rng.randint(1, 4)), num(m.rng.randint(0, 5)))),
    )
    return m.pick(x, x, x, add(x, num(m.rng.randint(0, 9))), rel(m.pick("=", "<", ">"), x, num(m.rng.randint(-4, 4))), div(ONE, x))


def nothing(m):
    """0^0 and its relatives, with the zero and the one in every disguise."""
    zero = m.pick(
        num(0),
        num(0),
        num(0, 1),
        sub(ONE, ONE),
        sub(sqrt(TWO), sqrt(TWO)),
        call("ln", ONE),
        call("sin", num(0)),
        call("sin", PI),
        call("cos", div(PI, TWO)),
        mul(num(0), PI),
        sub(num(3, 1), add(num(1, 1), num(2, 1))),
        sub(sqrt(num(4)), TWO),
        sub(call("exp", num(0)), ONE),
        neg(num(0)),
        ("deg", num(0)),
        ("pct", num(0)),
        mod(num(6), num(3)),
        call("asin", num(0)),
        call("acos", ONE),
        sub(pow_(TWO, ratio(1, 2)), sqrt(TWO)),
    )
    one = m.pick(
        ONE,
        ONE,
        num(10, 1),
        pow_(num(m.whole(1)), num(0)),
        ("fact", num(0)),
        ("fact", ONE),
        call("cos", num(0)),
        call("ln", E),
        call("tan", div(PI, num(4))),
        div(PI, PI),
        pow_(num(0), num(0)),
        mul(TWO, num(5, 1)),
        sqrt(ONE),
    )
    if m.chance(0.9):
        return m.use_zero(zero, one)
    # beside a part that is not real, or a letter: some of these have no value whatever that part is
    unreal = m.pick(("var", m.pick(*"xyabn")), sqrt(num(-m.whole(2))), call("ln", num(-m.whole(1))), call("asin", TWO))
    return m.pick(
        div(unreal, zero),
        mod(unreal, zero),
        call("root", zero, unreal),
        call("log", one, unreal),
        call("log", zero, unreal),
        call("log", unreal, zero),
        add(unreal, div(ONE, zero)),
        mul(call("ln", zero), unreal),
        div(zero, unreal),
        call("root", unreal, zero),
        call("log", unreal, one),
        mul(unreal, zero),
    )


def powers_of_zero(m):
    """Zero, plain or hidden, or something right beside it, to every sort of power, among them the hidden zero and what lies just above and below it."""

    def hidden():
        a, b = num(m.rng.randint(2, 7)), num(m.rng.randint(8, 13))
        x = m.positive()
        return m.pick(
            num(0),
            num(0),
            sub(x, x),
            sub(sqrt(TWO), pow_(TWO, ratio(1, 2))),
            sub(square(add(sqrt(a), sqrt(b))), add(add(a, b), mul(TWO, sqrt(mul(a, b))))),
            sub(call("atan", sub(sqrt(TWO), ONE)), div(PI, num(8))),
            sub(call("ln", mul(a, b)), add(call("ln", a), call("ln", b))),
            sub(call("exp", call("ln", a)), a),
            sub(add(square(call("sin", x)), square(call("cos", x))), ONE),
            call("sin", mul(num(m.rng.randint(1, 9)), PI)),
            mul(num(0), x),
            sub(num(3, 1), add(num(1, 1), num(2, 1))),
        )

    def beside():
        speck = m.pick(tiny(m.places()), tiny(m.rng.randint(1, 3000)), div(sqrt(TWO), pow_(TEN, num(m.rng.randint(1, 400)))))
        speck = neg(speck) if m.chance(0.5) else speck
        zero = hidden()
        return speck if m.chance(0.4) else add(zero, speck) if speck[0] != "neg" else sub(zero, speck[1])

    n, k = m.rng.randint(1, 9), m.rng.randint(2, 7)
    base = hidden() if m.chance(0.65) else beside()
    exponent = m.pick(
        num(n),
        num(-n),
        ratio(n, k),
        neg(ratio(n, k)),
        num(n, 1),
        num(-n, 1),
        sqrt(num(m.pick(2, 3, 5))),
        neg(sqrt(TWO)),
        PI,
        neg(E),
        hidden(),
        hidden(),
        beside(),
        beside(),
        sqrt(num(4)),
        sub(sqrt(num(9)), num(m.pick(2, 3, 4))),
        add(num(n), m.pick(hidden, beside)()),
        pow_(num(0), num(m.rng.randint(0, 3))),
        pow_(TEN, num(m.rng.randint(1, 30))),
    )
    x = call("root", exponent, base) if m.chance(0.15) else pow_(base, exponent)
    return m.pick(
        lambda: x,
        lambda: x,
        lambda: x,
        lambda: div(ONE, x),
        lambda: rel(m.pick(*RELATIONS), x, num(m.pick(0, 0, 1))),
        lambda: add(x, num(m.rng.randint(1, 5))),
        lambda: pow_(x, num(m.pick(0, 1, 2, -1))),
        lambda: call(m.pick("ln", "sqrt", "cos", "abs"), x),
        lambda: mul(num(0), x),
    )()


def percents(m):
    """Percent after a number, a chain, a product, and where it means a hundredth."""
    tree = m.pick(num(m.rng.randint(1, 1000)), m.number())
    for _ in range(m.rng.randint(1, 5)):
        p = ("pct", m.pick(num(m.rng.randint(0, 200)), num(m.rng.randint(0, 999), 1), num(m.rng.randint(1, 30))))
        tree = m.pick(
            lambda: add(tree, p),
            lambda: sub(tree, p),
            lambda: add(tree, p),
            lambda: sub(tree, p),
            lambda: mul(tree, p),
            lambda: div(tree, p),
            lambda: mul(p, tree),
            lambda: add(tree, num(m.rng.randint(1, 100))),
            lambda: sub(tree, num(m.rng.randint(1, 100))),
            lambda: mul(tree, num(m.rng.randint(2, 9))),
            lambda: add(p, tree),
            lambda: add(tree, mul(p, num(m.rng.randint(1, 60)))),
            lambda: ("pct", tree),
            lambda: m.pick(add, sub)(tree, m.pick(neg(p), ("pct", neg(p[1])), ("own", p), ("own", p), neg(neg(p)))),
            lambda: add(tree, ("pct", p)),
            lambda: pow_(tree, p),
        )()
    return tree


def remainders(m):
    """Signs, fractions and numbers without end."""
    a = m.pick(
        num(m.whole()),
        num(m.whole()),
        num(m.rng.randint(0, 999), 1),
        m.irrational(),
        mul(num(10 ** m.rng.randint(1, 60)), PI),
        pow_(num(m.rng.randint(2, 99)), num(m.rng.randint(1, 400))),
        ("fact", num(m.rng.randint(0, 60))),
        ratio(m.rng.randint(1, 99), m.rng.randint(1, 20)),
    )
    b = m.pick(
        num(m.rng.randint(1, 12)),
        num(m.rng.randint(1, 12)),
        num(m.whole(1)),
        num(m.rng.randint(1, 99), 1),
        num(m.rng.randint(0, 3)),
        PI,
        E,
        sqrt(num(m.rng.randint(1, 9))),
        ratio(m.rng.randint(1, 9), m.rng.randint(1, 9)),
        num(360),
        num(97),
    )
    a = neg(a) if m.chance(0.4) else a
    b = neg(b) if m.chance(0.12) else b
    x = mod(a, b)
    return m.pick(
        x,
        x,
        x,
        mod(x, num(m.rng.randint(1, 9))),
        mul(x, num(m.rng.randint(2, 9))),
        add(num(m.rng.randint(1, 9)), x),
        rel("=", x, num(m.rng.randint(0, 5))),
        mod(mul(b, num(m.rng.randint(1, 99))), b),
        neg(x),
        mod(m.number(), x),
    )


def factorials(m):
    n = m.pick(m.rng.randint(0, 25), m.rng.randint(0, 25), m.rng.randint(25, 300), m.rng.randint(300, 1500) if m.chance(0.2) else 5)
    k = m.rng.randint(0, min(n, 9))
    f = ("fact", num(n))
    return m.pick(
        lambda: f,
        lambda: div(f, ("fact", num(n - k))),
        lambda: div(f, mul(("fact", num(k)), ("fact", num(n - k)))),
        lambda: ("fact", ("fact", num(m.rng.randint(0, 5)))),
        lambda: ("fact", neg(num(n))),
        lambda: neg(f),
        lambda: ("fact", num(m.rng.randint(0, 99), 1)),
        lambda: ("fact", sqrt(num(m.rng.randint(0, 9) ** 2))),
        lambda: ("fact", add(num(25, 1), num(5, 1))),
        lambda: div(ONE, f),
        lambda: div(pow_(TWO, num(n)), f),
        lambda: ("fact", mul(sqrt(TWO), sqrt(num(18)))),
        lambda: rel(m.pick(*RELATIONS), f, pow_(num(m.rng.randint(1, 9)), num(n))),
        lambda: call(m.pick("sqrt", "ln", "sin"), f),
        lambda: ("fact", m.small()),
        lambda: mod(f, num(m.whole(1))),
        lambda: ("fact", sub(num(n), num(k))),
    )()


def towers(m):
    """Too long to write out: their ends, their lengths, their remainders."""
    a = m.pick(m.rng.randint(2, 12), m.rng.randint(2, 12), 10, m.rng.randint(13, 10**6))
    b, c = m.rng.randint(5, 12), m.rng.randint(6, 12)
    high = m.pick(
        pow_(num(a), pow_(num(b), num(c))),
        pow_(num(a), pow_(num(b), num(c))),
        pow_(num(a), num(m.rng.randint(4 * 10**6, 10**12))),
        pow_(num(a), pow_(TEN, num(m.rng.randint(7, 40)))),
        pow_(num(a), pow_(num(m.rng.randint(2, 9)), pow_(num(m.rng.randint(5, 9)), num(m.rng.randint(5, 9))))),
        ("fact", num(m.rng.randint(210_001, 10**9))),
        ("fact", ("fact", num(m.rng.randint(10, 25)))),
        (
            "fact",
            m.pick(num(2**64 + m.rng.randint(-9, 9)), num(m.rng.randint(1, 9) * 10 ** m.rng.randint(12, 30)), num(m.rng.randint(10**15, 10**25))),
        ),
        pow_(num(a), ("fact", num(m.rng.randint(11, 30)))),
        pow_(pow_(num(a), num(b)), pow_(num(b), num(c))),
    )
    small = num(m.whole(1))
    return m.pick(
        lambda: high,
        lambda: high,
        lambda: high,
        lambda: add(high, small),
        lambda: sub(high, small),
        lambda: mul(high, small),
        lambda: neg(high),
        lambda: mod(high, small),
        lambda: mod(high, small),
        lambda: mod(add(high, small), num(m.rng.randint(2, 99))),
        lambda: div(high, num(a)),
        lambda: rel(m.pick(*RELATIONS), high, add(high, small)),
        lambda: rel(m.pick(*RELATIONS), high, pow_(num(a + 1), pow_(num(b), num(c)))),
        lambda: sub(high, high),
        lambda: div(high, high),
        lambda: add(high, pow_(num(a), num(b))),
        lambda: add(high, ratio(1, m.rng.randint(2, 9))),
        lambda: call(m.pick("ln", "log", "sqrt", "sin", "atan"), high),
        lambda: div(small, high),
        lambda: mul(high, pow_(num(a), pow_(num(b), num(c)))),
        lambda: pow_(neg(num(a)), pow_(num(b), num(c))),
        lambda: pow_(num(a), neg(pow_(num(b), num(c)))),
        lambda: mod(neg(high), small),
        lambda: rel("=", pow_(num(a * a), pow_(num(b), num(c))), pow_(num(a), mul(TWO, pow_(num(b), num(c))))),
    )()


def worked_out_first(m):
    """A whole number, mostly of thousands or millions, in the ways an exponent is written that is more than a number."""
    k, small = m.rng.randint(2, 6), num(m.rng.randint(1, 99))
    long = m.pick(pow_(TEN, num(k)), pow_(num(m.rng.randint(5, 40)), num(m.rng.randint(2, 4))))
    a, b, c = m.pick(
        (2, 2, 4), (2, 2, 3), (3, 2, 3), (4, 2, 3), (6, 2, 3), (7, 2, 3), (2, 3, 2), (3, 3, 2), (5, 3, 2), (2, 4, 2), (9, 3, 1), (13, 2, 2)
    )
    return m.pick(
        lambda: pow_(num(a), pow_(num(b), num(c))),
        lambda: pow_(num(a), pow_(num(b), num(c))),
        lambda: long,
        lambda: add(long, small),
        lambda: sub(long, small),
        lambda: mul(small, long),
        lambda: mul(num(m.rng.randint(30, 3000)), num(m.rng.randint(30, 3000))),
        lambda: ("fact", num(m.rng.randint(5, 10))),
        lambda: ("fact", m.pick(pow_(TWO, num(3)), add(num(4), num(k)), sub(TEN, num(k)))),
        lambda: pow_(TEN, m.pick(add(num(k), ONE), sub(num(9), num(k)), div(num(2 * k), TWO))),
        lambda: div(pow_(TEN, num(k + 1)), num(m.pick(2, 4, 5))),
        lambda: neg(sub(small, long)),
        lambda: sqrt(pow_(TEN, num(2 * k))),
        lambda: mod(pow_(num(7), num(m.rng.randint(9, 99))), num(m.rng.randint(10**3, 10**6))),
    )()


def exponents(m):
    """What is small, or next to a number that ends, by a power whose exponent has to be worked out first."""
    base, n = num(m.pick(2, 3, 7, 10, 10, m.rng.randint(2, 12))), worked_out_first(m)
    power, front = pow_(base, n), num(m.pick(1, 1, m.rng.randint(1, 9)))
    less, some = m.pick(add, sub), num(m.rng.randint(1, 9))
    if less is sub and ((value := with_mpmath.as_fraction(n)) is None or value < 4):
        less = add  # a small power less a number may be below 0, and what is said of the hair here is that it is above
    hair = m.pick(
        div(front, power),
        div(front, power),
        div(front, less(power, some)),
        mul(front, pow_(base, neg(n))),
        mul(front, pow_(m.pick(div(ONE, base), num(m.rng.randint(1, 9), 1)), n)),
    )
    ends = m.pick(ONE, num(m.rng.randint(1, 20)), num(m.rng.randint(1, 999), m.rng.randint(1, 3)))
    beside = m.pick(sub, sub, add)
    if m.chance(0.25):
        m.known = twins.asked_of(m, beside(ends, hair), ends, -1 if beside is sub else 1, positive=False)
        return m.known[0]
    again = pow_(base, value) if (value := with_mpmath.as_fraction(n)) is not None and (value := num(int(value))) != n else power
    return m.pick(
        lambda: hair,
        lambda: hair,
        lambda: neg(hair),
        lambda: beside(ends, hair),
        lambda: beside(ends, hair),
        lambda: beside(ends, hair),
        lambda: neg(beside(ends, hair)),
        lambda: div(ONE, beside(ONE, hair)),
        lambda: pow_(beside(ONE, hair), num(m.size(2, 200))),
        lambda: sqrt(beside(ONE, hair)),
        lambda: div(power, add(power, front)),
        lambda: add(sub(power, again), ends),
        lambda: beside(ends, sub(div(front, power), div(front, again))),
        lambda: rel(m.pick(*RELATIONS), power, again),
    )()


def long_whole(m):
    """Whole numbers about where writing them out stops."""
    n = 1_000_000 + m.pick(-2, -1, 0, 1, 2, -700_000)
    return m.pick(
        pow_(TEN, num(n)),
        sub(pow_(TEN, num(n)), ONE),
        pow_(TWO, num(int(n * 3.3219280948))),
        ("fact", num(205_022 + m.rng.randint(-1, 1))),
        pow_(num(7), num(m.rng.randint(10**5, 1_183_000))),
    )


def giant(m):
    """Something about as long as can be written out, or far longer."""
    return m.pick(
        ("fact", num(m.pick(205_022, 205_023, 205_024, m.rng.randint(200_000, 400_000), m.rng.randint(400_000, 10**7), 10 ** m.rng.randint(8, 20)))),
        ("fact", num(m.pick(205_022, 205_023, m.rng.randint(200_000, 230_000)))),
        pow_(TEN, num(10**6 + m.rng.randint(-9, 9))),
        pow_(num(m.rng.randint(2, 12)), num(m.rng.randint(10**6, 4 * 10**6))),
        pow_(num(m.rng.randint(2, 12)), pow_(num(9), num(9))),
        pow_(TEN, pow_(TEN, num(m.rng.randint(6, 30)))),
    )


def beside_giants(m):
    """Sums with a giant in them, below the line or under a root: who drops the small part must still know the side."""
    a = giant(m)
    short = lambda: m.pick(ONE, ONE, num(m.whole(1)), ratio(1, m.rng.randint(2, 9)), tiny(m.rng.randint(1, 30)), sqrt(TWO), PI)
    small = lambda: giant(m) if m.chance(0.12) else short()
    plus = lambda x: m.pick(add, sub, add, sub, add, sub, lambda y, z: sub(z, y), lambda y, z: neg(add(y, z)))(x, small())
    times = lambda x: mul(num(m.rng.randint(2, 9)), x)
    neighbour = ("fact", num(int(a[1][1]) - 1)) if a[0] == "fact" else div(a, a[1])
    quotient = m.pick(
        lambda: div(a, plus(a)),
        lambda: div(plus(a), a),
        lambda: div(plus(a), plus(a)),
        lambda: div(plus(a), plus(times(a))),
        lambda: div(times(a), plus(a)),
        lambda: div(plus(a), plus(neighbour)),
        lambda: div(ONE, add(div(ONE, a), num(m.rng.randint(1, 9)))),
        lambda: mul(a, div(ONE, plus(a))),
    )
    if m.chance(0.3):
        long = m.chance(0.12)
        return written_otherwise(m, a, giant(m) if long else short(), long)
    part = lambda: div(num(m.rng.randint(1, 9)), m.pick(plus(a), plus(a), plus(times(a)), mul(plus(a), plus(a)), plus(mul(a, giant(m)))))
    return m.pick(
        part,
        part,
        quotient,
        quotient,
        lambda: sub(quotient(), quotient()),
        lambda: sub(num(m.rng.randint(1, 3)), quotient()),
        lambda: sub(div(ONE, a), part()),
        lambda: div(ONE, call("sqrt", plus(a))),
        lambda: rel(m.pick("=", *RELATIONS), quotient(), num(m.pick(1, 1, 2))),
        lambda: rel(m.pick("=", *RELATIONS), part(), m.pick(num(0), div(ONE, a), part())),
        lambda: call(m.pick("ln", "atan", "sqrt", "exp"), quotient()),
        lambda: pow_(quotient(), num(m.pick(m.rng.randint(-3, 3), m.size(2, 200), -m.size(2, 200)))),
    )()


def written_otherwise(m, a, b, long):
    """A quotient with a giant in two writings, and a factorial beside the one before it or beside a power of about its size. `long`: b is a giant too."""
    whole = add(a, b)
    pairs = [
        (div(a, whole), sub(ONE, div(b, whole))),
        (div(a, whole), div(ONE, add(ONE, div(b, a)))),
        (div(whole, a), add(ONE, div(b, a))),
        (sub(div(ONE, a), div(ONE, whole)), div(b, mul(a, whole))),
        (div(mul(whole, whole), mul(a, whole)), div(whole, a)),
    ]
    if not long:  # two giants may be the same one, and then this is 0 below the line
        pairs += [(div(a, sub(b, a)), neg(div(a, sub(a, b)))), (div(neg(whole), sub(b, a)), div(whole, sub(a, b)))]
    known = 0
    if a[0] == "fact":
        n = int(a[1][1])
        before, base = mul(num(n), ("fact", num(n - 1))), m.rng.randint(2, 99)
        pairs += [(a, before), (div(whole, add(before, b)), ONE), (div(a, before), ONE), (div(whole, before), div(whole, a))] * 2
        if m.chance(0.3):
            known = None
            near = pow_(num(base), num(int(math.lgamma(n + 1) / math.log(base)) + m.pick(0, 0, 1)))
            pairs = [(div(a, near), ONE), (div(a, add(a, near)), div(ONE, TWO)), (div(near, sub(a, near)), num(m.rng.randint(-3, 3)))]
    left, right = m.pick(*pairs)
    if m.chance(0.4):
        bend = m.pick(add, sub)
        right = bend(right, m.pick(div(ONE, a), div(ONE, mul(a, a)), tiny(m.places())))
        known = None if known is None else -1 if bend is add else 1
    if m.chance(0.2):
        return left
    m.known = twins.asked_of(m, left, right, known, positive=False)
    return m.known[0]


def long_parts(m):
    """Values with many digits before the mark and more behind it, up to where writing them out stops."""
    length = m.pick(int(1000 * 300 ** m.rng.random()), int(1000 * 30 ** m.rng.random()), 1_000_000 + m.rng.randint(-2, 2) if m.chance(0.1) else 5000)
    base = m.pick(10, 10, m.rng.randint(2, 99))
    long = pow_(num(base), num(max(1, round(length / math.log10(base)))))
    if m.chance(0.2):
        long = ("fact", num(m.rng.randint(400, 30_000)))
    divisor = m.pick(
        num(m.rng.randint(3, 99)),
        num(m.whole(1)),
        num(10**9 + 7),
        sub(pow_(TEN, num(m.rng.randint(2, 400))), ONE),
        pow_(num(7), num(m.rng.randint(1, 300))),
    )
    part = div(long, divisor)
    return m.pick(
        lambda: part,
        lambda: part,
        lambda: neg(part),
        lambda: add(part, ratio(1, m.rng.randint(2, 9))),
        lambda: sub(part, num(m.whole(1))),
        lambda: mul(part, num(m.whole(1))),
        lambda: mod(long, divisor),
        lambda: mod(part, num(m.rng.randint(2, 99))),
        lambda: mul(long, m.pick(sqrt(TWO), PI, E)),
        lambda: sqrt(add(long, num(m.rng.randint(0, 3)))),
        lambda: rel(m.pick(*RELATIONS), mul(part, divisor), m.pick(long, add(long, ONE), sub(long, tiny(m.rng.randint(1, 40))))),
    )()


def inverses(m):
    """Inverse functions, at the ends of where they are real and just beyond."""
    speck = tiny(m.places())
    edge = m.pick(
        ONE,
        sub(ONE, speck),
        add(ONE, speck),
        mul(sqrt(TWO), sqrt(num(5, 1))),
        num(0),
        speck,
        m.positive(),
        m.inside(),
        add(num(m.rng.randint(1, 5)), num(m.rng.randint(0, 9), 1)),
    )
    edge = neg(edge) if m.chance(0.35) else edge
    f = m.pick("asin", "acos", "atan", "asinh", "acosh", "atanh")
    x = call(f, edge)
    return m.pick(
        lambda: x,
        lambda: x,
        lambda: x,
        lambda: call(f[1:], x),
        lambda: call(f, call(f[1:], edge)),
        lambda: sub(call(f, call(f[1:], edge)), edge),
        lambda: div(x, PI),
        lambda: div(ONE, x),
        lambda: add(x, x),
    )()


def logarithms(m):
    base = m.pick(
        num(m.rng.randint(0, 12)),
        num(m.rng.randint(0, 12)),
        num(m.rng.randint(1, 30), 1),
        E,
        PI,
        sqrt(TWO),
        ratio(1, m.rng.randint(1, 9)),
        num(-2),
        add(ONE, tiny(m.rng.randint(1, 50))),
        TEN,
    )
    n = ratio(m.rng.randint(-9, 9), m.rng.randint(1, 5)) if m.chance(0.4) else num(m.rng.randint(-30, 60))
    x = m.pick(
        pow_(base, n),
        pow_(base, n),
        num(m.whole()),
        m.positive(),
        num(-m.rng.randint(0, 8)),
        add(ONE, tiny(m.places())),
        add(pow_(num(m.rng.randint(2, 12)), num(m.rng.randint(1, 30))), ONE),
        pow_(TEN, num(m.rng.randint(-50, 50))),
    )
    y = m.pick(call("log", base, x), call("log", base, x), call("log", x), call("ln", x), div(call("ln", x), call("ln", base)))
    return m.pick(y, y, y, mod(y, ONE), pow_(base, y), sub(y, n), rel("=", y, n))


def deep(m):
    return m.grown(m.rng.randint(2, 7))


def nested(m):
    """One thing inside another, many times."""
    tree, times = m.leaf(), m.pick(m.rng.randint(3, 12), m.rng.randint(12, 60), m.rng.randint(60, 150) if m.chance(0.2) else 10)
    kind = m.rng.randint(0, 5)
    for i in range(times):
        n = num(m.rng.randint(1, 9))
        tree = [
            lambda: sqrt(add(n, tree)),
            lambda: div(ONE, add(n, tree)),
            lambda: call(m.pick("sin", "cos", "atan", "tanh", "asinh"), add(tree, n)),
            lambda: sub(n, tree),
            lambda: call("ln", add(num(9), call("abs", tree))),
            lambda: call("root", num(m.rng.randint(2, 5)), add(tree, n)),
        ][kind]()
    return tree


def chains(m):
    """Many terms in a row."""
    length = m.pick(m.rng.randint(5, 30), m.rng.randint(5, 30), m.rng.randint(30, 200), m.rng.randint(200, 1500) if m.chance(0.1) else 20)
    kind = m.rng.randint(0, 4)
    tree = m.leaf()
    for i in range(length):
        n = num(m.rng.randint(1, 99))
        if kind == 0:
            tree = m.pick(add, sub)(tree, m.pick(n, num(m.rng.randint(1, 9999), 2)))
        elif kind == 1:
            tree = m.pick(add, sub)(tree, div(ONE, n))
        elif kind == 2:
            tree = m.pick(mul, div)(tree, n)
        elif kind == 3 and i < 60:
            tree = m.pick(add, sub)(tree, m.leaf())
        else:
            tree = m.pick(add, sub, mul)(tree, n) if i % 7 else add(tree, ("pct", n))
    return tree


def statements(m):
    a = m.grown(m.rng.randint(0, 2))
    return rel(m.pick(*RELATIONS), a, m.pick(a, m.grown(m.rng.randint(0, 2)), add(a, tiny(m.places())), m.number()))


def roots(m):
    """Sums of products of nested roots and of angles that are roots too, and what is made of them: a form has many terms here before long."""

    def piece():
        c, turn = sqrt(num(m.pick(2, 2, 2, 3, 5, 5, 6, 7))), div(mul(num(m.rng.randint(1, 9)), PI), num(m.pick(5, 7, 8, 8, 8, 10, 10, 12, 16, 24)))
        return m.pick(
            lambda: sqrt(num(m.rng.randint(2, 30))),
            lambda: add(num(m.rng.randint(1, 3)), c),
            lambda: sqrt(m.pick(add, sub)(num(m.rng.randint(3, 9)), c)),
            lambda: sqrt(m.pick(add, sub)(num(m.rng.randint(6, 12)), mul(TWO, c))),
            lambda: call(m.pick("sin", "cos", "tan"), turn),
        )()

    def joined(items, signs):
        items = list(items)
        m.rng.shuffle(items)
        out = items[0]
        for item in items[1:]:
            out = m.pick(*signs)(out, item)
        return out

    products = [joined([piece() for _ in range(m.rng.randint(1, 3))], (mul, mul, div)) for _ in range(m.pick(1, 2, 3, 4, 6, 12))]
    made = m.pick(
        lambda x: x,
        lambda x: div(ONE, x),
        lambda x: div(ONE, x),
        lambda x: sqrt(x),
        lambda x: call("ln", x),
        lambda x: call("exp", div(x, TEN)),
        lambda x: call("root", num(3), add(x, PI)),
        lambda x: pow_(x, num(m.pick(-3, -2, 2, 3))),
    )
    x, y = (made(joined(products, (add,))) for _ in "xy")
    return m.pick(
        lambda: x,
        lambda: x,
        lambda: sub(x, y),
        lambda: rel(m.pick(*RELATIONS, "="), x, y),
        lambda: rel(m.pick(*RELATIONS), x, m.pick(add, sub)(y, tiny(m.rng.randint(1, 60)))),
    )()


def together(m):
    """Two families in one entry."""
    a, b = (FAMILIES[m.pick(*[f for f in FAMILIES if f not in ("roots", "together", "towers", "long whole", "not yet", "chains")])](m) for _ in "ab")
    a, b = (t if t[0] != "rel" else t[2] for t in (a, b))
    return m.pick(
        lambda: (m.pick("add", "sub", "mul", "div"), a, b),
        lambda: call(m.pick("sqrt", "sin", "cos", "ln", "abs", "atan"), a),
        lambda: rel(m.pick(*RELATIONS), a, b),
        lambda: pow_(a, m.small()),
        lambda: add(a, ("pct", b)),
    )()


def not_yet(m):
    """Letters, and words of later stages."""
    x = ("var", m.pick(*"xyabn"))
    word = (
        "later",
        m.pick("prove euler", "integrate x^2", "integráld x", "solve x = 2", "gcd(12; 18)", "floor(2.5)", "∫ x", "d/dx x^2", "∑ k", "coth 1"),
    )
    return m.pick(
        x,
        add(x, ONE),
        mul(TWO, x),
        rel("=", square(x), TWO),
        sub(x, x),
        mul(num(0), x),
        call("sin", x),
        word,
        add(TWO, word),
        rel("=", x, x),
        pow_(x, num(0)),
        add(m.grown(2), x),
    )


FAMILIES = {
    "everyday": everyday,
    "nearly a number": nearly_a_number,
    "hair": hair,
    "runs": runs,
    "angles": angles,
    "sizes": sizes,
    "equal": equal,
    "large primes": large_primes,
    "limits": limits,
    "arctangents": arctangents,
    "vanishing": vanishing,
    "sides": sides,
    "giants": giants,
    "triangles": triangles,
    "cancelling": cancelling,
    "powers of sums": powers_of_sums,
    "twins": one_or_two,
    "powers of e": powers_of_e,
    "powers": powers,
    "nothing": nothing,
    "powers of zero": powers_of_zero,
    "percents": percents,
    "remainders": remainders,
    "factorials": factorials,
    "towers": towers,
    "exponents": exponents,
    "long whole": long_whole,
    "long parts": long_parts,
    "beside giants": beside_giants,
    "next to one": next_to_one,
    "barely beside one": barely_beside_one,
    "any size": any_size,
    "beyond digits": beyond_digits,
    "inverses": inverses,
    "logarithms": logarithms,
    "deep": deep,
    "nested": nested,
    "roots": roots,
    "chains": chains,
    "statements": statements,
    "together": together,
    "not yet": not_yet,
}
WEIGHTS = {
    "everyday": 8,
    "nearly a number": 9,
    "hair": 10,
    "runs": 6,
    "angles": 10,
    "sizes": 6,
    "equal": 14,
    "large primes": 0.5,
    "limits": 0.5,
    "arctangents": 4,
    "vanishing": 3,
    "sides": 3,
    "giants": 1,
    "triangles": 4,
    "cancelling": 6,
    "powers of sums": 4,
    "twins": 4,
    "powers of e": 2,
    "powers": 7,
    "nothing": 6,
    "powers of zero": 3,
    "percents": 4,
    "remainders": 6,
    "factorials": 4,
    "towers": 5,
    "exponents": 3,
    "long whole": 0.02,
    "long parts": 0.3,
    "beside giants": 0.3,
    "next to one": 2,
    "barely beside one": 4,
    "any size": 3,
    "beyond digits": 0.7,
    "inverses": 5,
    "logarithms": 5,
    "deep": 9,
    "nested": 2,
    "chains": 2,
    "statements": 4,
    "together": 6,
    "not yet": 1,
}


def entry(rng, digits, family=None):
    """A family's name, a tree of it, and the kinds that no reply to it can have as far as its making tells."""
    name = family or rng.choices(list(WEIGHTS), list(WEIGHTS.values()))[0]
    maker = Maker(rng, digits)
    tree = FAMILIES[name](maker)
    return name, settled(tree), maker.known[1] if maker.known[0] is tree else frozenset()
