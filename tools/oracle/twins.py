"""Pairs of which the way they are made says whether they are one number. That is a third witness, and it costs nothing to ask."""

from fractions import Fraction

import mpmath

from trees import E, PI, call, num, parts, read_plain, with_parts

ONE, TWO, TEN = num(1), num(2), num(10)
NOWHERE = "nowhere"  # instead of `True` or `False`: one side has no real value
ctx = mpmath.MPContext()
ctx.dps = 200


def about(t):
    """The value to 200 digits, without any promise; `None` when there is no real one, or when a part is so large that a difference may lose them all."""
    match t:
        case ("num", digits, scale):
            return ctx.mpf(int(digits)) / ctx.mpf(10) ** scale
        case ("pi",):
            return +ctx.pi
        case ("e",):
            return +ctx.e
        case ("add" | "sub", a, ("pct", b)):
            return about((t[0], a, ("mul", a, ("pct", b))))
        case ("var" | "later" | "rel", *_):
            return None
    values = [about(x) for x in t[2:] if isinstance(x, tuple)] if t[0] == "call" else [about(x) for x in t[1:]]
    if None in values:
        return None
    a, b = values[0], values[-1]
    try:
        match t[0]:
            case "own":
                y = a
            case "neg":
                y = -a
            case "add":
                y = a + b
            case "sub":
                y = a - b
            case "mul":
                y = a * b
            case "div":
                y = a / b
            case "pow":
                y = a**b
            case "pct":
                y = a / 100
            case "deg":
                y = a * ctx.pi / 180
            case "fact":
                y = ctx.factorial(a) if a == int(a) and 0 <= a < 2000 else None
            case "mod":
                y = a - b * ctx.floor(a / b)
            case "call" if t[1] == "log":
                y = ctx.ln(b) / (ctx.ln(a) if len(values) == 2 else ctx.ln(10))
            case "call" if t[1] == "root":
                y = ctx.root(b, int(a)) if b > 0 else -ctx.root(-b, int(a)) if int(a) % 2 else None
            case "call" if t[1] == "abs":
                y = abs(a)
            case "call":
                y = getattr(ctx, t[1])(a)
    except (ValueError, ZeroDivisionError, OverflowError):
        return None
    return y if isinstance(y, ctx.mpf) and ctx.isfinite(y) and ctx.mag(y) < ctx.prec // 4 else None


def apart(left, right):
    """Whether the two values differ, `None` if that cannot be seen: a difference is the same at 200 and at 800 digits, and what is none vanishes."""
    found = []
    for digits in (ctx.dps, 4 * ctx.dps):
        with ctx.workdps(digits):
            a, b = about(left), about(right)
            if a is None or b is None:
                return None
            found.append(a - b)
    first, second = found
    if second and abs(first - second) < abs(second) / 1000:
        return True
    return False if abs(second) < ctx.mpf(10) ** (-2 * ctx.dps) else None


def ruled_out(sign, equal, real):
    """The kinds that no reply to `left sign right` can have, or to 1 ÷ (left − right) where `sign` is None."""
    if equal is None:
        return frozenset()
    if equal is NOWHERE:
        return frozenset({"true", "false", "number"})
    if sign is None:
        return frozenset({"number"}) if equal else frozenset({"no"} if real else ())
    holds = {
        "=": equal,
        "≤": equal or None,
        "≥": equal or None,
        "≠": not equal,
        "<": None if not equal else False,
        ">": None if not equal else False,
    }[sign]
    return frozenset() if holds is None else frozenset({"false" if holds else "true"})


def neg(a):
    return ("neg", a)


def pow_(a, n):
    return a if n == 1 else ("pow", a, num(n))


def tiny(k):
    return ("pow", TEN, num(-k))


def distance(m):
    """Places after the mark: evenly spread over the sizes, and often about where some limit may lie."""
    return m.pick(
        m.rng.randint(5, 60), m.rng.randint(5, 3000), int(5 * 600 ** m.rng.random()), m.pick(1000, 1050, 2000, 3000) + m.rng.randint(-60, 60)
    )


class Sum:
    """a + b or a − b, some way from 0 and from ±1, so that no two of its powers are the same."""

    def __init__(self, m):
        while True:
            depth = m.pick(0, 1, 1, 2)
            self.op, self.a, self.b = self.parts(m, depth)
            self.tree = (self.op, self.a, self.b)
            size = about(self.tree)
            if size is not None and 0.05 < abs(size) < 200 and abs(abs(size) - 1) > 0.02:
                self.size = size
                return

    def parts(self, m, depth):
        def leaf():
            n = num(m.rng.randint(2, 9))
            return m.pick(PI, E, ONE, TWO, n, call("sqrt", num(m.pick(2, 3, 5, 6, 7))), call("ln", n), ("div", ONE, num(3)), call("sin", n))

        a, b = leaf(), leaf()
        if depth:
            b = m.pick(lambda x: call("sqrt", x), lambda x: call("root", num(3), x), lambda x: call("sin", x))(self.parts(m, depth - 1))
        if m.chance(0.3):
            a, b = b, a
        return m.pick("add", "add", "sub"), a, b


class Powers:
    """Ways to write a whole power of one sum."""

    def __init__(self, m):
        self.m, self.s = m, Sum(m)
        self.other = Sum(m).tree

    def written(self, n, depth):
        m, s, S = self.m, self.s, self.s.tree
        plain = lambda: pow_(S, n) if n > 0 else ONE if n == 0 else m.pick(("div", ONE, pow_(S, -n)), ("pow", S, num(n)))
        if depth <= 0:
            return plain()
        lower = lambda k: self.written(k, depth - 1)
        turned = lambda x, k: x if k % 2 == 0 else neg(x)
        i, c = m.rng.randint(1, 6), num(m.pick(m.rng.randint(2, 12), 10 ** m.rng.randint(2, 30)))
        ways = [
            plain,
            lambda: ("mul", lower(i), lower(n - i)),
            lambda: ("mul", lower(n - i), lower(i)),
            lambda: ("div", lower(n + i), lower(i)),
            lambda: ("div", ("mul", lower(n), pow_(self.other, i)), pow_(self.other, i)),
            lambda: ("div", ("mul", c, lower(n)), c),
            lambda: ("sub", ("mul", num(int(c[1]) + 1), lower(n)), ("mul", c, lower(n))),
        ]
        if n:
            opposite = m.pick(neg(S), ("sub", s.b, s.a) if s.op == "sub" else ("sub", neg(s.a), s.b))
            ways.append(lambda: turned(pow_(opposite, n) if n > 0 else ("pow", opposite, num(n)), n))
            size = call("sqrt", lower(2 * n)) if m.chance(0.7) else call("abs", lower(n))
            ways.append(lambda: neg(size) if s.size < 0 and n % 2 else size)
            if n % 2 == 0:
                ways.append(lambda: ("pow", lower(n // 2), TWO))
                ways.append(lambda: pow_(call("abs", S), n))
            if s.size > 0:
                ways.append(lambda: ("mul", ("pow", S, ("div", ONE, TWO)), ("pow", S, ("div", num(2 * n - 1), TWO))))
                ways.append(lambda: call("exp", ("mul", num(n), call("ln", S))))
        if n == 2:
            ways.append(lambda: ("add", (s.op, pow_(s.a, 2), ("mul", ("mul", TWO, s.a), s.b)), pow_(s.b, 2)))
        if n == 1 and abs((about(s.a) or 0) - (about(s.b) or 0)) > 0.01 and abs((about(s.a) or 0) + (about(s.b) or 0)) > 0.01:
            other = "sub" if s.op == "add" else "add"
            ways.append(lambda: ("div", ("sub", pow_(s.a, 2), pow_(s.b, 2)), (other, s.a, s.b)))
        return m.pick(*ways)()

    def pair(self):
        """(left, right, what is known: one number, two, or `None`)."""
        m, s, S = self.m, self.s, self.s.tree
        n = m.pick(1, 2, 2, 3, 4, 5, m.rng.randint(6, 20), -1, -2, -3)
        left, right = self.written(n, m.pick(1, 2, 2, 3)), self.written(n, m.pick(0, 0, 1, 2))
        if m.chance(0.3):
            return left, right, True
        speck, sign, c = tiny(distance(m)), m.pick("add", "sub"), 10 ** m.rng.randint(0, 40)
        off = (sign, S, speck)
        i = m.rng.randint(1, 4)
        # Nothing but the last two is far away; each of the others is off by a speck, and no power brings it back.
        return (
            left,
            *m.pick(
                lambda: ((sign, right, speck), False),
                lambda: (("pow", off, num(n)), False),
                lambda: (("mul", self.written(n - 1, 1), off), False),
                lambda: (
                    ("div", ("mul", right, pow_(self.other, i)), pow_((sign, self.other, speck), i)),
                    False if abs(about(self.other)) > 0.01 else None,
                ),
                lambda: (("mul", right, (sign, ONE, speck)), False),
                lambda: (("div", ("mul", num(c + 1), right), num(c)), False),
                lambda: (("pow", S, (sign, num(n), speck)), False if s.size > 0 else None),
                lambda: (call("sqrt", (sign, pow_(S, 2 * abs(n)), speck)), None if n < 0 or s.size < 0 and n % 2 else False),
                lambda: (neg(right), None),
                lambda: (self.written(n + m.pick(-1, 1), 1), None),
            )(),
        )


def turned(m):
    """sin, cos and tan of two angles that lie some turns apart, or nearly so."""
    k = m.pick(1, 1, 2, m.rng.randint(1, 40), 10 ** m.rng.randint(1, 30))
    x = m.pick(
        lambda: Sum(m).tree, lambda: Sum(m).tree, lambda: num(m.rng.randint(1, 99), 1), lambda: pow_(Sum(m).tree, 3), lambda: Powers(m).written(2, 1)
    )()

    def turns(halves):
        """That many times half of π."""
        whole = halves % 2 == 0
        return m.pick(
            lambda: ("mul", num(halves // 2), PI) if whole and halves != 2 else PI if whole else ("div", ("mul", num(halves), PI), TWO),
            lambda: ("div", ("mul", num(halves), PI), TWO),
            lambda: ("mul", PI, num(halves // 2)) if whole else ("mul", num(5 * halves, 1), PI),
            lambda: ("mul", num(halves), call("asin", ONE)),
        )()

    f = m.pick("sin", "cos", "tan")
    plus = lambda halves, y=x: m.pick(("add", y, turns(halves)), ("add", turns(halves), y))
    less = lambda halves: ("sub", turns(halves), x)
    odd = 4 * k + 2
    ways = {
        "sin": [
            plus(4 * k),
            ("sub", x, turns(4 * k)),
            less(odd),
            (neg, plus(odd)),
            (neg, less(4 * k)),
            ("cos", ("sub", x, turns(4 * k + 1))),
            ("cos", less(4 * k + 1)),
        ],
        "cos": [
            plus(4 * k),
            ("sub", x, turns(4 * k)),
            less(4 * k),
            (neg, plus(odd)),
            (neg, less(odd)),
            ("sin", plus(4 * k + 1)),
            ("sin", less(4 * k + 1)),
        ],
        "tan": [
            plus(2 * k),
            ("sub", x, turns(2 * k)),
            (neg, less(2 * k)),
            ("cot", less(2 * k + 1)),
            (lambda y: neg(("div", ONE, y)), plus(2 * k + 1)),
        ],
    }[f]
    left, way = call(f, x), m.pick(*ways)
    outside, g, y = (way[0], f, way[1]) if callable(way[0]) else (None, *way) if way[0] in ("sin", "cos", "cot") else (None, f, way)
    equal = True
    if m.chance(0.65):
        speck, sign = tiny(distance(m)), m.pick("add", "sub")
        places = m.rng.randint(3, 60)
        with ctx.workdps(200):
            nearly_pi = num(int(ctx.pi * ctx.mpf(10) ** places), places)
        y, equal = m.pick(
            lambda: ((sign, y, speck), False),
            lambda: (("mul", y, (sign, ONE, speck)), False),
            lambda: ((sign, x, ("mul", num(2 * k), nearly_pi)), None),
            lambda: (
                (sign, x, ("mul", turns(4 * k), (sign, ONE, speck))),
                None if outside or g != f or 40 * k > 10 ** int(speck[2][1][1]) else False,
            ),
            lambda: ((sign, y, PI), None),
            lambda: ((sign, y, ("div", PI, TWO)), None),
        )()
    right = call(g, y)
    return left, outside(right) if outside else right, equal


def below_zero(m):
    """Powers of a sum below 0 under roots and logarithms, where the rules for powers no longer hold."""
    while (s := Sum(m)).size > 0:
        pass
    S, n = s.tree, m.pick(1, 3, 5, 7)
    k, half = m.pick(1, 3, 5), lambda i: ("div", num(i), TWO)
    ln, sqrt = (lambda x: call("ln", x)), (lambda x: call("sqrt", x))
    return m.pick(
        lambda: (("mul", sqrt(pow_(S, n)), sqrt(pow_(S, k))), pow_(S, (n + k) // 2), NOWHERE),
        lambda: (("mul", ("pow", S, half(n)), ("pow", S, half(k))), pow_(S, (n + k) // 2), NOWHERE),
        lambda: (pow_(sqrt(S), 2), S, NOWHERE),
        lambda: (ln(pow_(S, n)), ("mul", num(n), ln(S)), NOWHERE),
        lambda: (ln(pow_(S, 2 * n)), ("mul", num(2 * n), ln(S)), NOWHERE),
        lambda: (ln(pow_(S, n + k)), ("add", ln(pow_(S, n)), ln(pow_(S, k))), NOWHERE),
        lambda: (call("exp", ("mul", num(n), ln(S))), pow_(S, n), NOWHERE),
        lambda: (("sub", ln(pow_(S, n)), ln(pow_(S, n))), num(0), NOWHERE),
        lambda: (ln(pow_(S, 2 * n)), ("mul", num(2 * n), ln(call("abs", S))), True),
        lambda: (ln(pow_(S, 2 * n)), ("mul", num(2 * n), ln(neg(S))), True),
        lambda: (sqrt(pow_(S, 2 * n)), pow_(S, n), False),
        lambda: (sqrt(pow_(S, 2 * n)), neg(pow_(S, n)), True),
        lambda: (("pow", pow_(S, 2), half(n)), pow_(S, n), False),
        lambda: (("pow", pow_(S, 2 * n), half(1)), pow_(neg(S), n), True),
        lambda: (call("root", num(4), pow_(S, 4 * k)), pow_(S, k), False),
        lambda: (call("root", num(3), pow_(S, 3 * k)), pow_(S, k), True),
        lambda: (call("root", num(3), pow_(S, 3 * k)), call("abs", pow_(S, k)), False),
        lambda: (("mul", sqrt(pow_(S, 2)), S), pow_(S, 2), False),
    )()


# Sines and tangents of p × π ÷ q in roots, and logarithms that are inverse functions: (function, argument, p, q or the value).
SPECIAL = [
    (name, read_plain(value), *angle)
    for name, value, *angle in (
        ("atan", "√2 − 1", 1, 8),
        ("atan", "1 ÷ (1 + √2)", 1, 8),
        ("atan", "1 + √2", 3, 8),
        ("atan", "2 − √3", 1, 12),
        ("atan", "1 ÷ (2 + √3)", 1, 12),
        ("atan", "2 + √3", 5, 12),
        ("atan", "√(5 − 2 × √5)", 1, 5),
        ("atan", "√(5 + 2 × √5)", 2, 5),
        ("atan", "√(1 − 2 ÷ √5)", 1, 10),
        ("atan", "√(1 + 2 ÷ √5)", 3, 10),
        ("atan", "√(4 + 2 × √2) − √2 − 1", 1, 16),
        ("atan", "√6 − √3 + √2 − 2", 1, 24),
        ("atan", "√3", 1, 3),
        ("atan", "1 ÷ √3", 1, 6),
        ("atan", "√3 ÷ 3", 1, 6),
        ("atan", "1", 1, 4),
        ("asin", "√(2 − √2) ÷ 2", 1, 8),
        ("asin", "√(2 + √2) ÷ 2", 3, 8),
        ("asin", "(√6 − √2) ÷ 4", 1, 12),
        ("asin", "(√6 + √2) ÷ 4", 5, 12),
        ("asin", "(√5 − 1) ÷ 4", 1, 10),
        ("asin", "(1 + √5) ÷ 4", 3, 10),
        ("asin", "√(10 − 2 × √5) ÷ 4", 1, 5),
        ("asin", "√(10 + 2 × √5) ÷ 4", 2, 5),
        ("asin", "√(2 − √(2 + √2)) ÷ 2", 1, 16),
        ("asin", "√(2 − √(2 + √3)) ÷ 2", 1, 24),
        ("asin", "(√(10 + 2 × √5) − √15 + √3) ÷ 8", 1, 15),
        ("asin", "√2 ÷ 2", 1, 4),
        ("asin", "1 ÷ √2", 1, 4),
        ("asin", "√3 ÷ 2", 1, 3),
        ("asin", "1 ÷ 2", 1, 6),
        ("asinh", "1", "ln(1 + √2)"),
        ("asinh", "√3", "ln(2 + √3)"),
        ("acosh", "2", "ln(2 + √3)"),
        ("acosh", "√2", "ln(1 + √2)"),
        ("atanh", "1 ÷ 2", "ln(3) ÷ 2"),
        ("atanh", "√2 ÷ 2", "ln(1 + √2)"),
        ("sinh", "ln(1 + √2)", "1"),
        ("cosh", "ln(2 + √3)", "2"),
        ("ln", "3 + 2 × √2", "2 × ln(1 + √2)"),
        ("ln", "8", "3 × ln(2)"),
        ("exp", "ln(3) ÷ 2", "√3"),
    )
]


def times_pi(q):
    p, n = q.numerator, q.denominator
    if p < 0:
        return neg(times_pi(-q))
    whole = ("mul", num(p), PI) if p != 1 else PI
    return num(0) if p == 0 else whole if n == 1 else ("div", whole, num(n))


def angle(m):
    """(function, argument, the fraction of π it is)."""
    if m.chance(0.5):
        while len(found := m.pick(*SPECIAL)) == 3:
            pass
        name, x, p, n = found
        return (name, x, Fraction(p, n)) if name == "atan" or m.chance(0.7) else ("acos", x, Fraction(1, 2) - Fraction(p, n))
    n = m.rng.randint(2, 60)
    q = Fraction(m.rng.randint(1, n - 1), n)
    name = m.pick("atan", "asin", "acos") if q < Fraction(1, 2) else "acos"
    of = lambda f, k=1: call(f, times_pi(k * q))
    x = {
        "atan": lambda: m.pick(of("tan"), ("div", of("sin"), of("cos")), ("div", ONE, of("cot")), ("div", of("sin", 2), ("add", ONE, of("cos", 2)))),
        "asin": lambda: m.pick(
            of("sin"), call("cos", times_pi(Fraction(1, 2) - q)), ("mul", ("mul", TWO, of("sin", Fraction(1, 2))), of("cos", Fraction(1, 2)))
        ),
        "acos": lambda: m.pick(
            of("cos"), call("sin", times_pi(Fraction(1, 2) - q)), ("sub", pow_(of("cos", Fraction(1, 2)), 2), pow_(of("sin", Fraction(1, 2)), 2))
        ),
    }[name]()
    if m.chance(0.12):  # as somebody would copy it, cut somewhere: no longer the same
        places = m.rng.randint(10, 80)
        cut = int(about(x) * ctx.mpf(10) ** places)
        x = num(cut, places)
    return name, x, q


def dressed(m, x):
    c, n, S = num(m.rng.randint(2, 10**6)), m.rng.randint(1, 5), Sum(m).tree
    return m.pick(
        x,
        x,
        ("div", ("mul", c, x), c),
        ("div", ("mul", x, pow_(S, n)), pow_(S, n)),
        ("sub", ("mul", num(int(c[1]) + 1), x), ("mul", c, x)),
        neg(neg(x)),
    )


def special(m):
    """A value that has another name."""
    if m.chance(0.15):
        name, x, value = m.pick(*(s for s in SPECIAL if len(s) == 3))
        return call(name, dressed(m, x)), read_plain(value)
    name, x, q = angle(m)
    forward = {"atan": "tan", "asin": "sin", "acos": "cos"}[name]
    return m.pick(
        lambda: (call(name, dressed(m, x)), times_pi(q)),
        lambda: (call(name, dressed(m, x)), times_pi(q)),
        lambda: (call(name, dressed(m, x)), call(name, x)),
        lambda: (call(forward, times_pi(q)), dressed(m, x)),
    )()


def several(m):
    """Sums, products and quotients of such angles."""
    first, second = angle(m), angle(m)
    (a, p), (b, q) = ((call(name, dressed(m, x) if m.chance(0.3) else x), q) for name, x, q in (first, second))
    i, j = m.rng.randint(1, 6), m.rng.randint(1, 6)
    some = lambda k, x: ("mul", num(k), x) if k > 1 else x
    return m.pick(
        lambda: (("add", some(i, a), some(j, b)), times_pi(i * p + j * q)),
        lambda: (("sub", some(i, a), some(j, b)), times_pi(i * p - j * q)),
        lambda: (("mul", a, b), ("mul", ("div", num((p * q).numerator), num((p * q).denominator)), pow_(PI, 2))),
        lambda: (("div", a, b), ("div", num((p / q).numerator), num((p / q).denominator)) if q else a),
        lambda: (call(m.pick("sin", "cos"), ("add", a, b)),) * 2,
        lambda: (("sub", ("add", a, b), times_pi(p + q)), num(0)),
        lambda: (("div", a, PI), ("div", num(p.numerator), num(p.denominator))),
    )()


def logs(m):
    """Logarithms of roots, and powers of e of logarithms."""
    a, b, c = (num(m.rng.randint(2, 12)) for _ in "abc")
    j, k, S = m.rng.randint(1, 7), m.rng.randint(2, 7), Sum(m)
    ln, exp, root = (lambda x: call("ln", x)), m.pick(lambda x: call("exp", x), lambda x: ("pow", E, x)), lambda n, x: call("root", num(n), x)
    x = m.pick(a, a, call("sqrt", a), ("add", ONE, call("sqrt", b)), S.tree if S.size > 0 else neg(S.tree))
    f = lambda p, n: ("div", num(p), num(n))
    return m.pick(
        lambda: (ln(root(k, pow_(x, j))), ("mul", f(j, k), ln(x))),
        lambda: (ln(("mul", x, call("sqrt", b))), ("add", ln(x), ("div", ln(b), TWO))),
        lambda: (ln(("div", x, root(k, b))), ("sub", ln(x), ("div", ln(b), num(k)))),
        lambda: (exp(("div", ln(x), num(k))), root(k, x)),
        lambda: (exp(("mul", f(j, k), ln(x))), root(k, pow_(x, j))),
        lambda: (exp(("add", ln(x), ln(b))), ("mul", x, b)),
        lambda: (exp(("sub", ("mul", num(j), ln(x)), ln(b))), ("div", pow_(x, j), b)),
        lambda: (exp(("add", c, ln(x))), ("mul", x, pow_(E, int(c[1])))),
        lambda: (call("log", b, root(k, pow_(b, j))), f(j, k)),
        lambda: (call("log", pow_(b, k), pow_(b, j)), f(j, k)),
        lambda: (("div", ln(root(k, pow_(x, j))), ln(x)), f(j, k)),
        lambda: (call("sinh", ln(x)), ("div", ("sub", x, ("div", ONE, x)), TWO)),
        lambda: (call("cosh", ln(x)), ("div", ("add", x, ("div", ONE, x)), TWO)),
        lambda: (call("tanh", ln(x)), ("div", ("sub", pow_(x, 2), ONE), ("add", pow_(x, 2), ONE))),
        lambda: (ln(exp(x)), x),
        lambda: (("sub", ln(("mul", x, b)), ln(x)), ln(b)),
    )()


def one_sum(m):
    powers = Powers(m)
    return powers.written(1, 2), powers.written(1, 2)


def exponentials(m, known):
    """Powers of e with one exponent in two writings, and the hyperbolic functions of a zero that is hidden in their difference."""
    while True:
        x, y = m.pick(special, several, logs, one_sum, *[known] * (known is not None))(m)
        size = about(x)
        if size is not None and abs(size) < 30:
            break
    if m.chance(0.3):
        k = num(m.rng.randint(1, 40))
        x, y = m.pick((("mul", k, x), ("mul", y, k)), (("add", x, k), ("add", k, y)), (("div", x, k), ("mul", y, ("div", ONE, k))))
    e = lambda t: m.pick(call("exp", t), ("pow", E, t))
    zero = ("sub", x, y)
    return m.pick(
        lambda: (e(x), e(y)),
        lambda: (e(x), e(y)),
        lambda: (("sub", e(x), e(y)), num(0)),
        lambda: (("div", e(x), e(y)), ONE),
        lambda: (("mul", e(x), e(neg(y))), ONE),
        lambda: (e(neg(x)), ("div", ONE, e(y))),
        lambda: (("add", e(x), e(neg(x))), ("mul", TWO, call("cosh", y))),
        lambda: (("sub", e(x), e(neg(x))), ("mul", TWO, call("sinh", y))),
        lambda: (("add", call("cosh", x), call("sinh", x)), e(y)),
        lambda: (("mul", num(3), e(x)), ("add", e(y), ("mul", TWO, e(x)))),
        lambda: (call("cosh", zero), ONE),
        lambda: (call("cosh", x), call("cosh", m.pick(y, neg(y)))),
        lambda: (call("sinh", zero), num(0)),
        lambda: (e(zero), ONE),
        lambda: (("pow", e(x), TWO), e(("mul", TWO, y))),
    )()


def with_a_hair(m, tree):
    """The tree with one thing somewhere in it changed by 10^−5 to 10^−90 of a whole."""
    places = [()]

    def walk(t, stem):
        for i, child in enumerate(parts(t)):
            if t[0] != "fact" and child[0] != "pct":
                places.append((*stem, i))
                walk(child, (*stem, i))

    def changed(t, stem):
        if not stem:
            speck = tiny(m.rng.randint(5, 90))
            c = 10 ** m.rng.randint(5, 80)
            return m.pick(
                ("add", t, speck),
                ("sub", t, speck),
                ("mul", t, (m.pick("add", "sub"), ONE, speck)),
                ("div", ("mul", num(c + m.pick(-1, 1)), t), num(c)),
                ("mul", ("div", num(c + m.pick(-1, 1)), num(c)), t),
            )
        children = parts(t)
        children[stem[0]] = changed(children[stem[0]], stem[1:])
        return with_parts(t, children)

    walk(tree, ())
    return changed(tree, m.pick(*places))


def named(m, known, makers=None):
    """A value under two names, or a hair beside one of them."""
    makers = makers or [special, special, several, logs, *[lambda m: exponentials(m, known)] * 2, *[known] * (known is not None)]
    left, right = m.pick(*makers)(m)
    if hair := m.chance(0.6):
        left = with_a_hair(m, left)
    differ = apart(left, right)
    return left, right, False if differ else None if hair or differ is None else True


def beyond(m, x, base):
    """About base^x in some writing, for an x with so many digits that none of the value can be had: (tree, its logarithm, a hair above or below).

    The logarithm is an ordinary number, worked out on call at the digits of the moment. The hair, 1 or −1, is what is too fine to show in it.
    """
    power = lambda y: m.pick(call("exp", y), ("pow", E, y)) if base == E else ("pow", base, y)
    ln = lambda: about(x) * ctx.ln(about(base))
    j, c = num(m.rng.randint(1, 40)), num(m.rng.randint(2, 10**6))
    half, plain = ("div", x, TWO), power(x)
    tree = m.pick(
        lambda: plain,
        lambda: plain,
        lambda: ("mul", power(("sub", x, j)), power(j)),
        lambda: ("div", power(("add", x, j)), power(j)),
        lambda: ("pow", power(half), TWO),
        lambda: ("mul", power(half), power(half)),
        lambda: call("sqrt", power(("mul", TWO, x))),
        lambda: ("div", ONE, power(neg(x))),
        lambda: ("sub", ("mul", num(int(c[1]) + 1), power(x)), ("mul", c, plain)),
        lambda: ("div", ("add", power(x), plain), TWO),
        lambda: power(("add", x, ("sub", call("ln", c), call("ln", c)))),
        lambda: ("div", power(("add", x, call("log", base, c))), c),
    )()
    if m.chance(0.7):
        return tree, ln, 0
    small = m.pick(ONE, PI, tiny(m.rng.randint(1, 3000)), ("div", ONE, j), power(half))
    bent = [(("add", tree, small), 1), (("sub", tree, small), -1), (("mul", tree, call("tanh", x)), -1)]
    if base == E:
        bent += [(("mul", TWO, call("sinh", x)), -1), (("mul", TWO, call("cosh", x)), 1)]
    tree, hair = m.pick(*bent)
    return tree, ln, hair


def order(left, right):
    """−1, 0 or 1 as the left one is smaller, the same or larger; `None` where that is not known."""
    (_, a, above), (_, b, beside) = left, right
    found = []
    for digits in (ctx.dps, 4 * ctx.dps):
        with ctx.workdps(digits):
            found.append(a() - b())
    first, second = found
    if second and abs(first - second) < abs(second) / 1000:
        return int(ctx.sign(second))
    if abs(second) > ctx.mpf(10) ** (-2 * ctx.dps) or above == beside != 0:
        return None
    return (above > beside) - (above < beside)


def two_beyond(m, sizes=(9, 40)):
    """Two values of which nobody can have a digit, equal or close to each other; `sizes` are the powers of ten of their exponents."""
    exponent = lambda k: m.pick(
        ("pow", TEN, num(k)), num(m.rng.randint(10**k, 10 ** (k + 1))), ("mul", num(m.rng.randint(2, 99), 1), ("pow", TEN, num(k)))
    )
    bases = [E, E, E, PI, call("sqrt", TWO), num(15, 1), ("div", num(7), num(3))]
    if m.chance(0.25) and sizes[0] > 5:
        n = m.pick(m.rng.randint(205_023, 400_000), m.rng.randint(10**5, 10**7), 10 ** m.rng.randint(6, 18))
        ln = lambda: ctx.loggamma(n + 1)
        left = ("fact", num(n)), ln, 0
        lower = m.pick(("mul", num(n), ("fact", num(n - 1))), ("mul", ("mul", num(n), num(n - 1)), ("fact", num(n - 2))), ("fact", num(n)))
        speck = m.pick(ONE, num(n), tiny(m.rng.randint(1, 50)))
        same = [(lower, ln, 0), (("add", lower, speck), ln, 1), (("sub", lower, speck), ln, -1)]
    else:
        x, base = exponent(m.rng.randint(*sizes)), m.pick(*bases)
        left = beyond(m, x, base)
        ln = lambda: about(x) * ctx.ln(about(base))
        hair_off = (m.pick("add", "sub"), x, tiny(m.rng.randint(0, 60)))
        same = [beyond(m, x, base), beyond(m, x, base), beyond(m, hair_off, base)]
    if m.chance(0.7):
        return left, m.pick(*same)
    other, places = m.pick(*bases, TEN, num(7)), m.rng.randint(0, 40)
    y = num(int(ln() / ctx.ln(about(other)) * ctx.mpf(10) ** places) + m.pick(0, 1), places)
    return left, beyond(m, y, other)


def beyond_digits(m):
    """(tree, the kinds that no reply can have) for a question about two such values."""
    left, right = two_beyond(m)
    return asked_of(m, left[0], right[0], order(left, right))


def asked_of(m, a, b, known, positive=True):
    """Which of the two is the larger, or what is left when they are divided. `known` is what `order` says, `positive` that both are above 0."""
    if positive and m.chance(0.15):
        return call("ln", ("div", a, b)) if m.chance(0.5) else ("div", a, b), frozenset({"no", "true", "false"})
    if m.chance(0.12):
        return ("div", ONE, ("sub", a, b)), frozenset() if known is None else frozenset({"true", "false", "no" if known else "number"})
    sign = m.pick("=", "=", "≠", "<", ">", "≤", "≥")
    a, b, turned_round = m.pick(
        (a, b, 1),
        (a, b, 1),
        (a, b, 1),
        (neg(a), neg(b), -1),
        (("sub", a, b), num(0), 1),
        *[(("div", ONE, a), ("div", ONE, b), -1), (call("ln", a), call("ln", b), 1)] * positive,
    )
    if known is None:
        return ("rel", sign, a, b), frozenset({"no", "number"})
    known *= turned_round
    holds = {"=": known == 0, "≠": known != 0, "<": known < 0, ">": known > 0, "≤": known <= 0, "≥": known >= 0}[sign]
    return ("rel", sign, a, b), frozenset({"no", "number", "false" if holds else "true"})


def pair(m, known=None):
    """(left, right, equal): `equal` is what is known by the making, and `None` where only the references can say. `known` makes pairs of equals."""
    if m.chance(0.12):
        return below_zero(m)
    if m.chance(0.45):
        return named(m, known)
    if m.chance(0.35):
        left, right, equal = turned(m)
    else:
        left, right, equal = Powers(m).pair()
    for _ in range(m.pick(0, 0, 1, 1, 2)):
        a, b = about(left), about(right)
        if a is None or b is None:
            break
        names = ["sin", "cos", "atan", "abs", "tanh"] + ["ln", "sqrt"] * (a > 0 and b > 0) + ["exp", "sinh", "cosh"] * (abs(a) < 30 and abs(b) < 30)
        name = m.pick(*names)
        if name in ("sin", "cos") and equal is False and any(abs(ctx.sin(2 * v)) < 0.001 for v in (a, b)):
            equal = None  # beside a turning point two angles may have one sine
        left, right = call(name, left), call(name, right)
    if equal is None and apart(left, right):
        equal = False
    return left, right, equal
