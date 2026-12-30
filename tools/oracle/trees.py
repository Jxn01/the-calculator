"""An entry as a tree with a meaning, and the clean notation of docs/reply.md, written and read.

A tree is a tuple, the name of the node first:

    ("num", digits, scale)    digits ÷ 10^scale         ("neg" | "fact" | "pct" | "deg", x)
    ("pi",)  ("e",)  ("var", letter)  ("later", text)   ("add" | "sub" | "mul" | "div" | "mod" | "pow", a, b)
    ("call", function, x, ...)                          ("rel", sign, a, b)
    ("own", x)                a percentage in brackets right after + or −, which is a number of its own and not one of what stands before

`root` has two arguments, which root and of what; `log` has one, or the base and then of what.
"""

import sys

sys.setrecursionlimit(200_000)  # a chain of ten thousand terms is ten thousand levels

PI, E = ("pi",), ("e",)
SIGNS = {"add": " + ", "sub": " − ", "mul": " × ", "div": " ÷ ", "mod": " mod ", "pow": "^"}
RELATIONS = ["=", "≠", "<", "≤", ">", "≥"]
CIRCULAR = ["sin", "cos", "tan", "cot", "sec", "csc"]
FUNCTIONS = ["sqrt", "root", "abs", "exp", "ln", "log", *CIRCULAR, "asin", "acos", "atan", "sinh", "cosh", "tanh", "asinh", "acosh", "atanh"]
HUNGARIAN = {"root": "gyök"}  # the one name of clean notation that depends on the language


def num(value, scale=0):
    """`value` ÷ 10^`scale`; a minus is not part of a number."""
    if value < 0:
        return ("neg", num(-value, scale))
    return ("num", str(value), scale)


def decimal(text):
    """The number written in `text` with a dot."""
    whole, _, rest = text.partition(".")
    return ("num", (whole + rest).lstrip("0") or "0", len(rest))


def call(name, *args):
    return ("call", name, *args)


def parts(tree):
    return [p for p in tree[1:] if isinstance(p, tuple)]


def with_parts(tree, new):
    new = iter(new)
    return tuple(next(new) if isinstance(p, tuple) else p for p in tree)


def settled(tree):
    """Brackets around a percentage are kept only right after + or −, where they make a difference."""
    if tree[0] == "own":
        return settled(tree[1])
    new = [settled(t) for t in parts(tree)]
    if tree[0] in ("add", "sub") and tree[2][0] == "own" and new[1][0] == "pct":
        new[1] = ("own", new[1])
    return with_parts(tree, new)


def walk(tree):
    waiting = [tree]
    while waiting:
        tree = waiting.pop()
        yield tree
        waiting += parts(tree)


def size(tree):
    """How much there is to read: nodes, and the digits of the numbers."""
    return sum(1 + (len(t[1]) + (t[2] > 0) if t[0] == "num" else 0) for t in walk(tree))


def rational(tree):
    """Whether fractions are enough, all the way."""
    return all(
        t[0] in ("num", "neg", "add", "sub", "mul", "div", "mod", "fact", "pct", "own", "rel")
        or t[0] == "pow"
        and whole_power(t[2])
        or t[:2] == ("call", "abs")
        for t in walk(tree)
    )


def whole_power(tree):
    return tree[0] == "num" and tree[2] == 0 or tree[0] == "neg" and whole_power(tree[1])


# Writing. How firmly a node holds together: relation 0, sum 1, product 2, minus 3, power 4, a sign before or after 5, whole 6.


def hold(tree):
    match tree:
        case ("rel", *_):
            return 0
        case ("add" | "sub", *_):
            return 1
        case ("mul" | "div" | "mod", *_):
            return 2
        case ("neg", _):
            return 3
        case ("pow", *_):
            return 4
        case ("fact" | "pct" | "deg", _) | ("call", "sqrt", _):
            return 5
        case _:
            return 6


def number(digits, scale, mark="."):
    digits = digits.rjust(scale + 1, "0")
    return digits[: len(digits) - scale] + (mark + digits[len(digits) - scale :] if scale else "")


def shape(tree):
    """The entry with an n for every number: what entries of one kind have in common."""
    if tree[0] == "num":
        return ("var", "n")
    return with_parts(tree, [shape(t) for t in parts(tree)])


def plain(tree, mark=".", edge=True):
    """One clean notation, with every product written out. A minus needs no bracket at the `edge`, where nothing stands before it."""

    def inside(t, least):
        return plain(t, mark, False) if hold(t) >= least else f"({plain(t, mark)})"

    match tree:
        case ("num", digits, scale):
            return number(digits, scale, mark)
        case ("pi",):
            return "π"
        case ("e",):
            return "e"
        case ("var", letter):
            return letter
        case ("later", text):
            return text
        case ("neg", x):
            return "−" + inside(x, 4) if edge else f"(−{inside(x, 4)})"
        case ("fact", x):
            return inside(x, 6) + "!"
        case ("pct", x):
            return inside(x, 6) + "%"
        case ("deg", x):
            return inside(x, 6) + "°"
        case ("own", x):
            return f"({plain(x, mark)})"
        case ("rel", sign, a, b):
            return f"{plain(a, mark)} {sign} {plain(b, mark)}"
        case ("call", "abs", x):
            return f"abs({plain(x, mark)})"
        case ("call", "sqrt", x):
            return "√" + inside(x, 6)
        case ("call", name, *args):
            name = HUNGARIAN.get(name, name) if mark == "," else name
            return f"{name}({'; '.join(plain(a, mark) for a in args)})"
        case ("pow", a, b):
            return f"{inside(a, 6)}^{inside(b, 6)}"
    # a chain leans to the left
    chain, least = [], 1 if tree[0] in ("add", "sub") else 2
    while tree[0] in SIGNS and tree[0] != "pow" and hold(tree) >= least:
        least = hold(tree)
        chain.append(SIGNS[tree[0]] + inside(tree[2], least + 1 if tree[2][0] != "neg" else 7))
        tree = tree[1]
    first = plain(tree, mark, edge) if hold(tree) >= least and (edge or tree[0] != "neg") else f"({plain(tree, mark)})"
    return first + "".join(reversed(chain))


# Reading the clean notation: entry, link and exact of a reply.


class Unreadable(Exception):
    pass


SMALL = {"√": None, "∛": "3", "∜": "4"}


def names(mark):
    """What a name in brackets stands for, in the notation that has this decimal mark. The links have the English one."""
    return {HUNGARIAN.get(name, name) if mark == "," else name: name for name in FUNCTIONS}


def tokens(text, mark):
    at, found = 0, []
    while at < len(text):
        c, start = text[at], at
        if c in " \u00a0":
            at += 1
            continue
        if c.isascii() and c.isdigit():
            while at < len(text) and (text[at].isascii() and text[at].isdigit() or text[at] == mark):
                at += 1
            whole, _, rest = text[start:at].partition(mark)
            if mark in rest or text[at - 1] == mark:
                raise Unreadable(text[start:at])
            found.append(("num", (whole + rest).lstrip("0") or "0", len(rest)))
        elif c.isalpha() and c != "π":
            while at < len(text) and text[at].isalpha() and text[at] != "π":
                at += 1
            word = text[start:at]
            if word == "log" and text[at : at + 1] == "_":
                word, at = "log_", at + 1
            found.append(("word", word))
        else:
            found.append(("sign", c))
            at += 1
    return found


def read_plain(text, mark="."):
    """The tree of a text in clean notation, or `Unreadable`."""
    found, called = tokens(text, mark), names(mark)
    found.append(("end", ""))
    at = 0

    def see(*signs):
        return found[at][0] == "sign" and found[at][1] in signs

    def take(sign=None):
        nonlocal at
        if sign is not None and found[at] != ("sign", sign):
            raise Unreadable(f"{sign!r} is missing in {text!r}")
        at += 1
        return found[at - 1]

    def total():
        left = product(True)
        while see("+", "−"):
            sign = take()[1]
            left = ("add" if sign == "+" else "sub", left, signed_percent() if see("−") else product(False))
        return left

    def signed_percent():
        """After a sign another one may stand only directly before a percentage, and belongs to it."""
        take("−")
        x = after()
        if x[0] != "pct":
            raise Unreadable(f"a sign after a sign in {text!r}")
        return ("pct", ("neg", x[1]))

    def starts_factor():
        kind, what = found[at][:2]
        return kind == "num" or kind == "word" and what != "mod" or kind == "sign" and what in "(√∛∜π|" and not (what == "|" and bars)

    def product(edge):
        left = signed(edge)
        while True:
            if see("×", "÷", "/"):
                left = ("mul" if take()[1] == "×" else "div", left, signed(False))
            elif found[at] == ("word", "mod"):
                take()
                left = ("mod", left, signed(False))
            elif starts_factor():
                left = ("mul", left, power())
            else:
                return left

    def signed(edge):
        if see("−"):
            if not edge:
                raise Unreadable(f"a sign after a sign in {text!r}")
            take()
            return ("neg", power())
        return power()

    def power():
        base = after()
        if not see("^"):
            return base
        take()
        if see("−"):
            raise Unreadable(f"a bare minus in a power in {text!r}")
        return ("pow", base, power())

    def after():
        x = one()
        while see("!", "%", "°"):
            x = ({"!": "fact", "%": "pct", "°": "deg"}[take()[1]], x)
        return x

    def bracket():
        nonlocal bars
        take("(")
        outside, bars = bars, 0
        args = [total()]
        while see(";"):
            take()
            args.append(total())
        take(")")
        bars = outside
        return args

    def one():
        nonlocal bars
        kind, what = found[at][0], found[at][1]
        if kind == "num":
            return take()
        if kind == "word":
            take()
            if what == "log_":
                return ("call", "log", take(), *bracket())
            if what in called:
                return ("call", called[what], *bracket())
            if what == "e":
                return E
            if len(what) == 1:
                return ("var", what)
            raise Unreadable(f"{what!r} in {text!r}")
        if see("π"):
            take()
            return PI
        if see("("):
            args = bracket()
            if len(args) == 1:
                return ("own", args[0]) if args[0][0] == "pct" else args[0]
        elif see("|"):
            take()
            bars += 1
            x = total()
            take("|")
            bars -= 1
            return ("call", "abs", x)
        elif see(*SMALL):
            which = SMALL[take()[1]]
            x = one()
            return ("call", "sqrt", x) if which is None else ("call", "root", ("num", which, 0), x)
        raise Unreadable(f"{what!r} in {text!r}")

    bars = 0
    left = total()
    if see(*RELATIONS):
        sign = take()[1]
        left = ("rel", sign, left, total())
    if found[at][0] != "end":
        raise Unreadable(f"{found[at][1]!r} is left over in {text!r}")
    return settled(left)
