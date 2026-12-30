"""Closed forms, worked out without any digits: sums of fractions times roots of whole numbers and powers of π and of e.

A form is a dictionary: the product of the powers in a term, as a set of (base, exponent), and the fraction before it. A base is a whole number, with an
exponent between 0 and 1, or "π" or "e". Different products are different numbers, so what is equal has the same form. No form means: not known here.
"""

import collections
import contextlib
import functools

import gmpy2
from gmpy2 import mpq, mpz

import with_mpmath
from trees import CIRCULAR, num, parts, rational, walk

LONGEST = 4096  # binary digits of a whole number in an exact form
MOST = 4  # terms in it
WIDEST = 200_000  # binary digits: what is longer on the way is given up
HALF = mpq(1, 2)
SMALL = [mpz(p) for p in range(2, 1 << 13) if gmpy2.is_prime(p)]
NOTHING = frozenset()
TAKEN_APART = 5 * 10**11  # up to here every square under a root is seen; above it those of small primes are
STEPS = 16_000  # times 8 in a walk: enough for factors of nine digits
SEEN = 128  # binary digits: of longer fractions it need not be seen that one is a power of the other
TABLES = (1, 2, 3, 4, 5, 6, 8, 10, 12)  # the parts of π whose sines and cosines are in the tables


class NotKnown(Exception):
    pass


WITHOUT = (NotKnown, with_mpmath.Open, with_mpmath.Unsure, with_mpmath.NoValue, with_mpmath.NotReal)  # what a part has no form for


def fraction(q):
    return {NOTHING: mpq(q)} if q else {}


def as_fraction(form):
    """The fraction that it is, or `None`."""
    return mpq(0) if not form else form[NOTHING] if form.keys() == {NOTHING} else None


def plus(a, b, sign=1):
    out = dict(a)
    for k, c in b.items():
        out[k] = out.get(k, 0) + sign * c
    return kept({k: c for k, c in out.items() if c})


def kept(form):
    if len(form) > 40 or any(c.numerator.bit_length() + c.denominator.bit_length() > WIDEST for c in form.values()):
        raise NotKnown
    return form


def product(powers, c):
    """One term, from powers with any exponents."""
    found = {}
    for base, e in powers:
        found[base] = found.get(base, 0) + e
    if any(not isinstance(base, str) and abs(e) * base.bit_length() > WIDEST for base, e in found.items()):
        raise NotKnown
    for base, e in found.items():
        if not isinstance(base, str) and (whole := e.numerator // e.denominator):
            c *= mpq(base) ** int(whole)
            found[base] = e - whole
    return frozenset((base, e) for base, e in found.items() if e), c


def times(a, b):
    out = {}
    for k, c in a.items():
        for m, d in b.items():
            key, front = product([*k, *m], c * d)
            out = plus(out, {key: front})
    return out


dim = False  # whether numbers without a small factor are looked at as one that sees no factors in them


@contextlib.contextmanager
def dimly():
    """Looking at forms as the calculator does where it does not see that two roots share a large prime."""
    global dim
    dim = True
    closed.cache_clear()
    try:
        yield
    finally:
        dim = False
        closed.cache_clear()


def primes(n, sharp=False):
    """Pairs of a base and how often it divides `n`. What cannot be taken apart counts as one base."""
    return primes_seen(n, sharp or not dim)


@functools.lru_cache(10_000)
def primes_seen(n, sharp):
    out = []
    for p in SMALL:
        if n == 1:
            break
        n, k = gmpy2.remove(n, p)
        if k:
            out.append((p, k))
    large = collections.Counter((taken_apart(n) if sharp else [n]) if n > 1 else [])
    return out + sorted(large.items())


def taken_apart(n):
    """The factors of a number without small ones, by Pollard's walk: two roots of large numbers may share one."""
    base, k = with_mpmath.root_of(n)
    n = mpz(base)
    if k > 1:
        return taken_apart(n) * int(k)
    if n < SMALL[-1] ** 2 or n.bit_length() > SEEN or gmpy2.is_prime(n):
        return [n]
    for c in range(1, 9):  # both factors may turn up at once, and then another walk is needed
        x = y = mpz(2)
        for _ in range(STEPS):
            step = mpz(1)
            for _ in range(8):
                x, y = (x * x + c) % n, ((y * y + c) ** 2 + c) % n
                step = step * (x - y) % n
            if (found := gmpy2.gcd(step, n)) > 1:
                break
        if found == 1:
            return [n]
        if found < n:
            return taken_apart(found) + taken_apart(n // found)
    return [n]


def large_shared(tree):
    """How many groups of different numbers under roots hang together by common factors without any of the small primes."""
    found = set()
    for t in walk(tree):
        if t[0] == "call" and t[1] in ("sqrt", "root") and rational(t[-1]) and (q := with_mpmath.as_fraction(t[-1])):
            found.add(abs(q.numerator * q.denominator))
    groups = []
    for n in found:
        near = [g for g in groups if any(gmpy2.gcd(n, m) > 1 and primes(gmpy2.gcd(n, m))[-1][0] > SMALL[-1] for m in g)]
        groups = [g for g in groups if g not in near] + [{n}.union(*near)]
    return sum(len(g) > 1 for g in groups)


def large_shared_unseen(tree):
    """Whether there is more than one such group, or more is made of a sum of such roots than another sum."""
    waiting, others = [tree], []
    while waiting:
        t = waiting.pop()
        is_sum = t[0] in ("add", "sub", "neg", "rel") and all(p[0] != "pct" for p in parts(t))
        (waiting if is_sum else others).extend(parts(t) if is_sum else [t])
    return large_shared(tree) > 1 or any(t[0] in ("add", "sub", "pow", "call") and large_shared(t) for other in others for t in walk(other))


def inverse(a):
    if not a:
        raise NotKnown
    if len(a) == 1:
        ((k, c),) = a.items()
        key, front = product([(base, -e) for base, e in k], 1 / c)
        return {key: front}
    letters = [frozenset((base, e) for base, e in k if isinstance(base, str)) for k in a]
    if len(set(letters)) > 1:  # 1 ÷ (√π + √2) is no sum of powers of π
        raise NotKnown
    if letters[0]:  # π + π√2 is π(1 + √2)
        back = {frozenset((base, -e) for base, e in letters[0]): mpq(1)}
        return times(back, inverse(times(a, back)))
    inside = {(base, e) for k in a for base, e in k}
    if any(e != HALF for _, e in inside) or len(inside) > 5:
        raise NotKnown
    one = min(inside)
    other = {k: -c if one in k else c for k, c in a.items()}  # with the other sign before this root
    return times(other, inverse(times(a, other)))


def power(a, q):
    if q == 0:
        return fraction(1)
    if not a:
        if q < 0:
            raise NotKnown
        return {}
    if len(a) == 1:
        ((k, c),) = a.items()
        if c < 0 and q.denominator % 2 == 0:
            raise NotKnown
        if q.denominator == 1:
            if abs(q) * (c.numerator.bit_length() + c.denominator.bit_length()) > WIDEST:
                raise NotKnown
            front, powers = c ** int(q), []
        else:
            front = mpq(-1 if c < 0 and q.numerator % 2 else 1)
            powers = [(p, n * q) for p, n in primes(abs(c.numerator))] + [(p, -n * q) for p, n in primes(c.denominator)]
        key, front = product(powers + [(base, e * q) for base, e in k], front)
        return kept({key: front})
    if q < 0:
        return power(inverse(a), -q)
    if q.denominator == 2:
        return power(square_root(a), mpq(q.numerator))
    if q.denominator != 1 or q > 200:
        raise NotKnown
    out, square, n = fraction(1), a, int(q)
    while n:
        if n % 2:
            out = times(out, square)
        n //= 2
        if n:
            square = times(square, square)
    return out


def square_root(a):
    """√(a + b√n) as √x + √y, where that is possible."""
    root = next((k for k in a if k != NOTHING), None)
    if len(a) != 2 or NOTHING not in a or any(e != HALF or isinstance(base, str) for base, e in root):
        raise NotKnown
    front, inside = a[NOTHING], a[root] ** 2 * functools.reduce(lambda n, k: n * k[0], root, mpq(1))
    rest = front**2 - inside
    if front <= 0 or rest < 0 or not (gmpy2.is_square(rest.numerator) and gmpy2.is_square(rest.denominator)):
        raise NotKnown
    rest = mpq(gmpy2.isqrt(rest.numerator), gmpy2.isqrt(rest.denominator))
    return plus(power(fraction((front + rest) / 2), HALF), power(fraction((front - rest) / 2), HALF), 1 if a[root] > 0 else -1)


# Angles


def in_turns(a):
    """Which multiple of π it is."""
    if not a:
        return mpq(0)
    if a.keys() != {frozenset([("π", mpq(1))])}:
        raise NotKnown
    return next(iter(a.values()))


def cosine(q):
    """Of q × π."""
    q = q % 2
    if q > 1:
        q = 2 - q
    if q > HALF:
        return times(cosine(1 - q), fraction(-1))
    two, three, five, six = (power(fraction(n), HALF) for n in (2, 3, 5, 6))
    table = {
        mpq(0): fraction(1),
        mpq(1, 12): times(plus(six, two), fraction(mpq(1, 4))),
        mpq(1, 6): times(three, fraction(HALF)),
        mpq(1, 5): times(plus(five, fraction(1)), fraction(mpq(1, 4))),
        mpq(1, 4): times(two, fraction(HALF)),
        mpq(1, 3): fraction(HALF),
        mpq(2, 5): times(plus(five, fraction(1), -1), fraction(mpq(1, 4))),
        mpq(5, 12): times(plus(six, two, -1), fraction(mpq(1, 4))),
        HALF: {},
    }
    if q not in table:
        raise NotKnown
    return table[q]


def circular(name, q):
    if q.denominator not in TABLES:
        raise NotKnown
    match name:
        case "cos":
            return cosine(q)
        case "sin":
            return cosine(HALF - q)
        case "tan":  # by twice the angle, which has a form more often
            return times(cosine(HALF - 2 * q), inverse(plus(fraction(1), cosine(2 * q))))
        case "cot":
            return circular("tan", HALF - q)
        case "sec":
            return inverse(cosine(q))
        case "csc":
            return inverse(cosine(HALF - q))


@functools.cache
def angles(name):
    """From the form of a sine, cosine or tangent to its angle, as a multiple of π."""
    out = {}
    for d in TABLES:
        for n in range(-d, d + 1):
            q = mpq(n, d)
            if not (0 <= q <= 1 if name == "acos" else abs(q) < HALF or name == "asin" and abs(q) == HALF):
                continue
            try:
                out[frozenset(circular(name[1:], q).items())] = q
            except NotKnown:
                pass
    return out


def called(name, args, trees):
    x = args[-1]
    match name:
        case "abs":
            side = with_mpmath.answer(trees[-1], 5)
            if side.kind != "number":
                raise NotKnown
            return times(x, fraction(-1)) if side.sign < 0 else x
        case "sqrt":
            return power(x, HALF)
        case "root":
            if not (n := as_fraction(args[0])):
                raise NotKnown
            return power(x, 1 / n)
        case "exp":
            return raised_e(x)
        case "ln":
            return fraction(natural(x))
        case "log" if as_fraction(x) is None or len(args) == 2 and as_fraction(args[0]) is None:
            if not (below := natural(args[0] if len(args) == 2 else fraction(10))):
                raise NotKnown
            return fraction(natural(x) / below)
        case "log":
            base = as_fraction(args[0]) if len(args) == 2 else mpq(10)
            if min(base, as_fraction(x)) <= 0 or base == 1 or max(map(with_mpmath.bits, (base, as_fraction(x)))) > SEEN:
                raise NotKnown  # that (1 + 10^−17)^59 is a power is nothing that has to be seen
            log = with_mpmath.Evaluator(100, False).log(base, as_fraction(x))
            if isinstance(log, with_mpmath.Interval):
                raise NotKnown
            return fraction(log)
    if name in CIRCULAR:
        return circular(name, in_turns(x))
    if name in ("asin", "acos", "atan") and (q := angles(name).get(frozenset(x.items()))) is not None:
        return times(fraction(q), {frozenset([("π", mpq(1))]): mpq(1)})
    if not x and name in ("sinh", "tanh", "asinh", "atanh", "cosh"):
        return fraction(name == "cosh")
    if name == "acosh" and as_fraction(x) == 1:
        return {}
    raise NotKnown


def raised_e(x):
    if (q := as_fraction(x)) is None:
        raise NotKnown
    return {frozenset([("e", q)] if q else []): mpq(1)}


def natural(x):
    """The logarithm of a power of e."""
    if len(x) == 1:
        ((k, c),) = x.items()
        if c == 1 and all(base == "e" for base, _ in k):
            return sum((e for _, e in k), mpq(0))
    raise NotKnown


def one_over(tree):
    """1 ÷ tree, factor by factor: what stands beside a sum below the line is not added up there."""
    match tree:
        case ("own", a):
            return one_over(a)
        case ("mul", a, b):
            return times(one_over(a), one_over(b))
        case ("div", a, b):
            return times(one_over(a), worked_out(b))
    return inverse(worked_out(tree))


def worked_out(tree):
    form = tried(tree, dim)
    if isinstance(form, type):
        raise form
    return form


@functools.lru_cache(1000)
def tried(tree, dimmed):
    """The form or, remembered like one, the kind of failure: each part that has none would else be tried once for every way there is around it."""
    try:
        return by_its_parts(tree)
    except WITHOUT as why:
        return type(why)


def by_its_parts(tree):
    match tree:
        case ("mul" | "div", ("call", "sqrt", a), ("call", "sqrt", b)):  # the two may be simpler under one root
            return power(times(worked_out(a), worked_out(b) if tree[0] == "mul" else one_over(b)), HALF)
        case ("div", a, b):
            return times(worked_out(a), one_over(b))
        case ("num", digits, scale):
            return fraction(mpq(mpz(digits), mpz(10) ** scale))
        case ("pi",):
            return {frozenset([("π", mpq(1))]): mpq(1)}
        case ("e",):
            return {frozenset([("e", mpq(1))]): mpq(1)}
        case ("add" | "sub", a, ("pct", b)):
            a = worked_out(a)
            return plus(a, times(a, times(worked_out(b), fraction(mpq(1, 100)))), 1 if tree[0] == "add" else -1)
        case ("call", "asin" | "acos" | "atan" as name, x):
            try:
                return called(name, [worked_out(x)], [x])
            except NotKnown:
                return angle_back(name, x)
        case ("call", name, *args):
            return called(name, [worked_out(a) for a in args], args)
        case ("rel", *_) | ("var", _) | ("later", _):
            raise NotKnown
        case ("pow", ("e",), x):
            return raised_e(worked_out(x))
    a, *b = (worked_out(t) for t in parts(tree))
    match tree[0]:
        case "neg":
            return times(a, fraction(-1))
        case "pct":
            return times(a, fraction(mpq(1, 100)))
        case "deg":
            return times(a, {frozenset([("π", mpq(1))]): mpq(1, 180)})
        case "fact":
            n = as_fraction(a)
            if n is None or n.denominator != 1 or not 0 <= n <= 15_000:
                raise NotKnown
            return fraction(gmpy2.fac(int(n)))
        case "add" | "sub":
            return plus(a, b[0], 1 if tree[0] == "add" else -1)
        case "mul":
            return times(a, b[0])
        case "pow":
            if (q := as_fraction(b[0])) is None:
                raise NotKnown
            return power(one_over(tree[1]), -q) if q < 0 and len(a) > 1 else power(a, q)
        case "own":
            return a
        case "mod":
            ratio = with_mpmath.answer(("div", *parts(tree)), 0)
            if ratio.kind != "number" or ratio.e or not b[0]:
                raise NotKnown
            times_in = ratio.cut if ratio.sign >= 0 else -ratio.cut - (not ratio.ends)
            return plus(a, times(b[0], fraction(times_in)), -1)
    raise NotKnown


@functools.lru_cache(200)
def closed(tree):
    """The closed form of a value, or `None`."""
    if rational(tree):
        q = with_mpmath.as_fraction(tree)
        return None if q is None else fraction(q)
    if sum(1 for _ in walk(tree)) > 400:
        return None
    try:
        return worked_out(tree)
    except WITHOUT:
        return None


# Writing


def root_in(term):
    """The whole number under the root in a term, and which root: 2^(1/2) × 3^(1/3) is the sixth root of 72."""
    powers = [(base, e) for base, e in term if not isinstance(base, str)]
    which = functools.reduce(gmpy2.lcm, (e.denominator for _, e in powers), mpz(1))
    if sum(e * which * base.bit_length() for base, e in powers) > 10 * LONGEST:
        return None, which
    return functools.reduce(lambda n, p: n * p[0] ** int(p[1] * which), powers, mpz(1)), which


def why_none(form):
    """Why there need be no exact form, by the lengths that the document gives, or "" when there has to be one."""
    if len(form) > MOST:
        return "more than four terms"
    below = functools.reduce(gmpy2.lcm, (c.denominator for c in form.values()), mpz(1))
    numbers = [below, *(abs((c * below).numerator) for c in form.values()), *(n for k in form for n in root_in(k))]
    numbers += [n for k in form for base, e in k if isinstance(base, str) for n in (abs(e.numerator), e.denominator)]
    return "a whole number in it is too long" if any(n is None or n.bit_length() > LONGEST for n in numbers) else ""


def written(form):
    """The form as a tree."""
    if not form:
        return num(0)
    terms = []
    for k, c in sorted(form.items(), key=lambda item: sorted(map(str, item[0]))):
        under, which = root_in(k)
        factors = [num(int(abs(c.numerator)))] if abs(c.numerator) != 1 or not k else []
        if which > 1:
            factors.append(("call", "sqrt", num(int(under))) if which == 2 else ("call", "root", num(int(which)), num(int(under))))
        for base, e in sorted((p for p in k if isinstance(p[0], str)), key=str):
            letter = ("pi",) if base == "π" else ("e",)
            exponent = num(int(e)) if e.denominator == 1 else ("div", num(int(e.numerator)), num(int(e.denominator)))
            factors.append(letter if e == 1 else ("pow", letter, exponent))
        term = functools.reduce(lambda a, b: ("mul", a, b), factors)
        terms.append((c < 0, term if c.denominator == 1 else ("div", term, num(int(c.denominator)))))
    first = ("neg", terms[0][1]) if terms[0][0] else terms[0][1]
    return functools.reduce(lambda a, t: ("sub" if t[0] else "add", a, t[1]), terms[1:], first)


# What an exact form has to be


def from_table(tree):
    """The square, and the sign, of a function of an angle in every table, where the value is a root with another root in it."""
    if tree[0] == "neg":
        found = from_table(tree[1])
        return found and (found[0], -found[1])
    if tree[0] != "call" or tree[1] not in CIRCULAR:
        return None
    try:
        q = in_turns(worked_out(tree[2]))
        if q.denominator not in (5, 8, 10):
            return None
        double = cosine(2 * q)
        cos2, sin2 = (times(plus(fraction(1), double, sign), fraction(HALF)) for sign in (1, -1))
        square = {"cos": cos2, "sin": sin2, "tan": times(sin2, inverse(cos2)), "cot": times(cos2, inverse(sin2))}.get(tree[1])
        if square is None:
            square = inverse(cos2 if tree[1] == "sec" else sin2)
    except NotKnown:
        return None
    up, right = 0 < q % 2 < 1, not HALF < q % 2 < mpq(3, 2)
    return square, 1 if {"sin": up, "csc": up, "cos": right, "sec": right}.get(tree[1], up == right) else -1


@functools.cache
def squares(name):
    """From the square and the sign of a sine, cosine or tangent to its angle, as a multiple of π."""
    out = {}
    for d in (5, 8, 10):
        for n in range(-d, d + 1):
            if (0 < n < d if name == "acos" else 0 < abs(n) * 2 < d) and (n * 2 != d):
                found = from_table(("call", name[1:], ("div", ("mul", num(n), ("pi",)), num(d))))
                if found:
                    out[frozenset(found[0].items()), found[1]] = mpq(n, d)
    return out


def squared(tree):
    match tree:
        case ("neg", a):
            return squared(a)
        case ("call", "sqrt", a):
            return worked_out(a)
        case ("mul", a, b):
            return times(squared(a), squared(b))
        case ("div", a, b):
            return times(squared(a), inverse(squared(b)))
    return power(worked_out(tree), mpq(2))


def angle_back(name, x):
    """The angle to which a root with another root in it belongs."""
    square, side = squared(x), with_mpmath.answer(x, 5)
    q = squares(name).get((frozenset(square.items()), side.sign)) if side.kind == "number" else None
    if q is None:
        raise NotKnown
    return {frozenset([("π", mpq(1))]): q}


def sum_below(tree):
    """Whether it divides by a sum of roots, or by the root of one: then the simplest form is hard to find."""
    for t in walk(tree):
        below = t[2] if t[0] == "div" else t[1] if t[0] == "pow" and t[2][0] == "neg" else None
        if below is not None and any(len(closed(part) or ()) > 1 for part in (below, *(f[2] for f in factors(below) if f[:2] == ("call", "sqrt")))):
            return True
    return False


def due(tree):
    """The exact form that a reply must have beside digits that go on, as a tree, or `None` and why there need be none."""
    form = closed(tree)
    if form is not None:
        why = why_none(form)
        return (None, why) if why else (written(form), "")
    if found := from_table(tree):
        square, sign = found
        below = functools.reduce(gmpy2.lcm, (c.denominator for c in square.values()), mpz(1))
        d = next(d for d in range(1, int(below) + 1) if d * d % below == 0)
        root = ("call", "sqrt", written(times(square, fraction(d * d))))
        root = ("div", root, num(d)) if d > 1 else root
        return (root if sign > 0 else ("neg", root)), ""
    return None, "none that the referee knows"


def size_of_power(t):
    """How many binary digits a fraction to the power of one has."""
    base, exponent = (with_mpmath.as_fraction(x) if rational(x) else None for x in t[1:])
    return 0 if base is None or exponent is None else with_mpmath.bits(base) * abs(exponent)


def outside(tree):
    """All parts that do not stand in a function."""
    if tree[0] != "call" or tree[1] in ("sqrt", "root"):
        yield tree
        for part in parts(tree):
            yield from outside(part)


def unsimplified(tree, case_tree):
    """What is wrong with the way in which an exact form is written, or ""."""
    names = {t[1] for t in walk(tree) if t[0] == "call"} - {"sqrt", "root"}
    form = closed(case_tree)
    table = form is None and from_table(case_tree)
    if form is None and tree == case_tree and tree[0] == "call":  # of a sum of functions nobody promises that it is seen
        form = with_mpmath.plain_value(case_tree)  # its digits tell what the function hides
        form = form and times(fraction(form[1]), {frozenset([("π", mpq(1))] if form[0] == "π" else []): mpq(1)})
    if names and (form is not None or table):
        return f"with the function {names.pop()} in it"
    rooted = {t[1] for t in walk(tree) if t[0] == "pow" and rational(t[2]) and (q := with_mpmath.as_fraction(t[2])) and q.denominator > 1}
    for t in walk(tree):  # of a root of a function nobody promises how it is written
        if t[0] == "call" and t[1] not in ("sqrt", "root") and t not in rooted and (closed(t) is not None or from_table(t)):
            return f"with the function {t[1]} in it, where roots can say it"
    if form is not None and not all(map(worked_out_part, walk(tree))):
        return "with something in it that is not worked out"
    for t in walk(tree):
        if t[0] == "call" and t[1] not in ("sqrt", "root") and closed(t[-1]) is not None and (why := unsimplified(t[-1], t[-1])):
            return f"with an argument {why}"
        if t[0] == "pow" and closed(t[2]) is not None and (why := unsimplified(t[2], t[2])):
            return f"with an exponent {why}"
        if t[0] == "num" and t[2]:
            return "with a decimal fraction in it"
        if t[0] == "num" and int(t[1]).bit_length() > LONGEST:
            return "with a whole number in it that is too long"
        if t[0] == "div" and t[1][0] == t[2][0] == "num" and (int(t[2][1]) == 1 or gmpy2.gcd(int(t[1][1]), int(t[2][1])) != 1):
            return "not in lowest terms"
        if why := simpler_root(t):
            return why
    tree = tree[1] if tree[0] == "neg" else tree
    top, below = (tree[1], factors(tree[2])) if tree[0] == "div" else (tree, [])
    if tree[0] == "div" and tree[2][0] == "neg":
        return "with a sign below the line"
    terms = summands(top)
    if len(terms) > MOST:
        return "with more than four terms"
    if len(terms) > 1 and num(0) in terms:
        return "with a zero in it"
    if form is not None and len(terms) > max(1, len(form)):
        return "with more terms than it needs"
    if form is None and any(t[0] == "pow" and size_of_power(t) > LONGEST for t in outside(tree)):
        return ""  # 2^(10^9 ÷ 7) is a whole number too long to be written times a root
    if why := wrong_below(below):
        return why
    fronts, rests, lines = [], [], []
    for t in terms:
        one, own = (factors(t[1]), factors(t[2])) if t[0] == "div" else (factors(t), [])  # a term may have a line of its own
        if own and below:
            return "with a line above the line"
        if why := wrong_below(own):
            return why
        fractions = [[int(f[1]) for f in part if f[0] == "num"] for part in (own, one)]
        if all(fractions) and functools.reduce(gmpy2.gcd, sum(fractions, []), mpz(0)) != 1:
            return "not in lowest terms"
        whole = [int(f[1]) for f in one if f[0] == "num"]
        rest = [f for f in one if f[0] != "num"]
        if len(whole) > 1 or whole and rest and (whole[0] == 1 or one[0][0] != "num") or any(f[0] in ("div", "neg") for f in rest):
            return "with a product that is not worked out"
        if form is not None and any(f[0] in ("add", "sub") for f in rest):
            return "with a product that is not worked out"
        which = [k for f in rest if (k := root_of_number(f))]
        bases = [f[1] if f[0] == "pow" else f for f in rest + [f for f in below if f[0] != "num"]]
        if len(set(which)) < len(which) or len(set(bases)) < len(bases):
            return "with a product that is not worked out"
        fronts.append(whole[0] if whole else 1)
        rests.append(frozenset(rest))
        lines.append(own or below)
    if len(set(rests)) < len(rests):
        return "with terms that belong together"
    if form is None:  # a function stands beside it, but what is made of fractions and roots is as simple as alone
        for rest, line in zip(rests, lines):
            known, under = ([f for f in part if f[0] != "num" and closed(f) is not None] for part in (rest, line))
            product = lambda these: functools.reduce(lambda a, b: ("mul", a, b), these) if these else num(1)
            part = ("div", product(known), product(under)) if under else product(known)
            worth = closed(part) if known or under else None
            if worth is not None and part != tree and not why_none(worth) and (why := unsimplified(part, part)):
                return why
    if (
        functools.reduce(gmpy2.gcd, [*fronts, *(int(f[1]) for f in below if f[0] == "num")], mpz(0)) != 1
        and below
        and any(f[0] == "num" for f in below)
    ):
        return "not in lowest terms"
    if form is not None and not table and any(t[0] == "call" and t[-1][0] != "num" and t[-1] not in (("pi",), ("e",)) for t in walk(tree)):
        return "with a root in a root"
    return ""


def wrong_below(below):
    """What must not stand below a line, or ""."""
    if any(f[:2] == ("call", "sqrt") and f[2][0] in ("add", "sub") for f in below):
        return "with the root of a sum below the line"
    if num(1) in below:
        return "with 1 below the line"
    if any(f[0] == "pow" and closed(f[1]) is not None and (n := with_mpmath.as_fraction(f[2])) is not None and n < 0 for f in below):
        return "with a negative power below the line"
    if any(f[0] in ("add", "sub", "neg", "div") or root_of_number(f) for f in below) or sum(f[0] == "num" for f in below) > 1:
        return "with more than a whole number below the line"
    return ""


def worked_out_part(t):
    """Whether it may stand in a closed form that is written as simply as it can be."""
    match t:
        case ("num" | "pi" | "e" | "neg" | "add" | "sub" | "mul" | "div", *_) | ("call", "sqrt", _):
            return True
        case ("call", "root", ("num", *_), ("num", *_)) | ("pow", ("num", *_), ("div", ("num", *_), ("num", *_))):
            return True
        case ("pow", ("pi",) | ("e",), x):
            x = x[1] if x[0] == "neg" else x
            return x[0] == "num" or x[0] == "div" and x[2][0] == "num" and (x[1][1] if x[1][0] == "neg" else x[1])[0] == "num"
    return False


def summands(tree):
    out = []
    while tree[0] in ("add", "sub"):
        out.append(tree[2])
        tree = tree[1]
    return [*out, tree[1] if tree[0] == "neg" else tree]


def factors(tree):
    """Without the sign at the beginning."""
    out = []
    while tree[0] == "mul":
        out[:0] = [tree[2]] if tree[2][0] != "mul" else factors(tree[2])
        tree = tree[1]
    return [tree[1] if tree[0] == "neg" else tree, *out]


def root_of_number(t):
    """Which root of a whole number it is, or 0."""
    match t:
        case ("call", "sqrt", ("num", _, 0)):
            return 2
        case ("call", "root", ("num", k, 0), ("num", _, 0)):
            return int(k)
        case ("pow", ("num", _, 0), ("div", ("num", _, 0), ("num", k, 0))):
            return int(k)
    return 0


def simpler_root(t):
    """Whether something can be taken out of a root of a whole number, or a root of a lower degree would do."""
    k = root_of_number(t)
    if not k:
        return ""
    n = mpz(t[1][1] if t[0] == "pow" else t[-1][1])
    if n < 2 or n.bit_length() > LONGEST:
        return "with a root that is none" if n < 2 else ""
    found = primes(n, sharp=n <= TAKEN_APART)
    if any(m >= k and (n <= TAKEN_APART or p <= SMALL[-1]) for p, m in found):
        return "with a root that something can be taken out of"
    return "with a root of too high a degree" if functools.reduce(gmpy2.gcd, (m for _, m in found), k) > 1 else ""
