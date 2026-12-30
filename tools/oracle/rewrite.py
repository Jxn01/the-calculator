"""The same value written in another way. No reference is needed then: two replies of one calculator must agree, and cost about the same."""

import with_mpmath
from trees import E, call, num, parts, settled, with_parts

ONE, TWO, TEN = num(1), num(2), num(10)


def is_whole(t, least, most):
    return t[0] == "num" and t[2] == 0 and len(t[1]) < 9 and least <= int(t[1]) <= most


def ways(t):
    """(name, tree) for every way to write this very expression otherwise. Only what holds for each value, for none, and for complex ones."""
    match t:
        case ("rel", sign, a, b):
            turned = {"<": ">", ">": "<", "≤": "≥", "≥": "≤"}.get(sign, sign)
            yield "sides changed", ("rel", turned, b, a)
            yield "all on one side", ("rel", sign, ("sub", a, b), num(0))
            return
        case ("add" | "sub", _, ("pct", _)):  # a percentage of what stands before
            a, b = t[1], t[2][1]
            yield "a percentage worked out", ("mul", a, (t[0], ONE, ("div", b, num(100))))
            return
        case ("add", a, b):
            if a[0] != "pct" and b[0] != "pct":
                yield "terms changed", ("add", b, a)
                yield "less the opposite", ("sub", a, ("neg", b))
            if a[0] in ("add", "sub") and a[2][0] != "pct":
                yield "terms bracketed", ("add", a[1], (a[0], b, a[2]) if a[0] == "sub" else ("add", a[2], b))
        case ("sub", a, b):
            yield "plus the opposite", ("add", a, ("neg", b))
            yield "turned around", ("neg", ("sub", b, a)) if a[0] != "pct" else ("add", ("neg", b), ("mul", ONE, a))
        case ("mul", a, b):
            yield "factors changed", ("mul", b, a)
            yield "by the inverse", ("div", a, ("div", ONE, b)) if b[0] == "num" and b[1] != "0" else ("mul", ("mul", ONE, a), b)
            if a[0] in ("add", "sub") and a[2][0] != "pct":
                yield "multiplied out", (a[0], ("mul", a[1], b), ("mul", a[2], b))
            if b == a:
                yield "a square", ("pow", a, TWO)
        case ("div", a, b):
            yield "times the inverse", ("mul", a, ("div", ONE, b))
            yield "times a power of −1", ("mul", a, ("pow", b, num(-1)))
            if a[0] in ("add", "sub") and a[2][0] != "pct":
                yield "divided term by term", (a[0], ("div", a[1], b), ("div", a[2], b))
            if a[0] == "div":
                yield "divided once", ("div", a[1], ("mul", a[2], b))
        case ("pow", a, b):
            if b[0] == "neg" and b[1][0] in ("num", "pi", "e"):  # above 0, or 0 to it would have a value on one side only
                yield "one over a power", ("div", ONE, ("pow", a, b[1]))
            if is_whole(b, 2, 40):
                n = int(b[1])
                yield "a power in two parts", ("mul", ("pow", a, num(n // 2)), ("pow", a, num(n - n // 2)))
                yield "a power in steps", ("mul", a, ("pow", a, num(n - 1)))
                yield "one over a negative power", ("div", ONE, ("pow", a, num(-n))) if a[0] == "num" and a[1] != "0" else ("mul", ONE, t)
            if b == ("div", ONE, TWO):
                yield "a square root", call("sqrt", a)
            if a == E:
                yield "exp", call("exp", b)
        case ("neg", x):
            yield "times −1", ("mul", num(-1), x)
            yield "from nothing", ("sub", num(0), x) if x[0] != "pct" else ("mul", num(-1), x)
        case ("pct", x):
            yield "hundredths", ("div", x, num(100))
        case ("fact", x) if is_whole(x, 2, 200_000):
            yield "a factorial in steps", ("mul", x, ("fact", num(int(x[1]) - 1)))
        case ("num", digits, scale) if scale:
            yield "a fraction", ("div", num(int(digits)), ("pow", TEN, num(scale)))
        case ("num", digits, 0) if 1 < len(digits) < 30:
            yield "a sum", ("add", num(int(digits) - 1), ONE)
        case ("call", "sqrt", x):
            yield "a power of a half", ("pow", x, ("div", ONE, TWO))
            yield "the second root", call("root", TWO, x)
        case ("call", "root", n, x) if is_whole(n, 2, 50):
            yield "a power that is a fraction", ("pow", x, ("div", ONE, n))
        case ("call", "exp", x):
            yield "a power of e", ("pow", E, x)
            yield "one over exp", ("div", ONE, call("exp", ("neg", x)))
        case ("call", "tan", x):
            yield "sin ÷ cos", ("div", call("sin", x), call("cos", x))
        case ("call", "cot", x):
            yield "cos ÷ sin", ("div", call("cos", x), call("sin", x))
        case ("call", "sec", x):
            yield "1 ÷ cos", ("div", ONE, call("cos", x))
        case ("call", "csc", x):
            yield "1 ÷ sin", ("div", ONE, call("sin", x))
        case ("call", "tanh", x):
            yield "sinh ÷ cosh", ("div", call("sinh", x), call("cosh", x))
        case ("call", "sinh", x):
            yield "half of two powers of e", ("div", ("sub", ("pow", E, x), ("pow", E, ("neg", x))), TWO)
        case ("call", "cosh", x):
            yield "half of two powers of e", ("div", ("add", ("pow", E, x), ("pow", E, ("neg", x))), TWO)
        case ("call", "log", x):
            yield "ln ÷ ln", ("div", call("ln", x), call("ln", TEN))
        case ("call", "log", base, x):
            yield "ln ÷ ln", ("div", call("ln", x), call("ln", base))
        case ("call", "sin" | "atan" | "asin" | "sinh" | "asinh", x):
            yield "odd", ("neg", call(t[1], ("neg", x)))
        case ("call", "cos" | "abs", x):
            yield "even", call(t[1], ("neg", x))
    if t[0] != "pct" and t[0] != "later":  # a percentage would no longer be one of what stands before
        yield "times 1", ("mul", t, ONE)
        yield "two signs", ("neg", ("neg", t))


GROWING = ("exp", "sinh", "cosh")


def with_lengths(tree, change):
    """The entry with every exponent and factorial that makes a long number changed, `exp`, `sinh` and `cosh` of whole numbers with them."""
    if tree[0] == "call" and tree[1] in GROWING and (n := with_mpmath.as_fraction(tree[2])) is not None and n.denominator == 1 and abs(n) >= 1000:
        size = num(change(int(abs(n))))
        return call(tree[1], size if n > 0 else ("neg", size))
    if tree[0] in ("pow", "fact") and (n := with_mpmath.as_fraction(tree[-1])) is not None and n.denominator == 1 and abs(n) >= 1000:
        size = num(change(int(abs(n))))
        return ("fact", size) if tree[0] == "fact" else ("pow", with_lengths(tree[1], change), size if n > 0 else ("neg", size))
    return with_parts(tree, [with_lengths(t, change) for t in parts(tree)])


def resized(tree):
    """The same entry with its long numbers a quarter and four times as long, and with short ones, if it has any."""
    changes = (lambda n: n // 4, lambda n: n * 4, lambda n: min(max(n // 1000, 100), 10_000))
    return [new for new in (with_lengths(tree, change) for change in changes) if new != tree]


def places(tree, stem=()):
    """Every place in a tree where something may be put instead. A percentage right after + or − is none: it is one of what stands before."""
    yield stem, tree
    for i, child in enumerate(parts(tree)):
        if tree[0] in ("add", "sub") and i == 1 and child[0] == "pct":
            yield from places(child[1], (*stem, 1, 0))
        else:
            yield from places(child, (*stem, i))


def put(tree, place, new):
    if not place:
        return new
    children = parts(tree)
    children[place[0]] = put(children[place[0]], place[1:], new)
    return with_parts(tree, children)


def rewritten(rng, tree):
    """The names of the ways taken, and the tree."""
    names = []
    for _ in range(rng.choice([1, 1, 2, 3])):
        found = [(place, name, new) for place, t in places(tree) for name, new in ways(t)]
        interesting = [way for way in found if way[1] not in ("times 1", "two signs", "terms changed", "factors changed", "a sum")]
        if not found:
            break
        place, name, new = rng.choice(interesting if interesting and rng.random() < 0.8 else found)
        names.append(name)
        tree = put(tree, place, new)
    return names, settled(tree)
