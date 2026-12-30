"""Why an entry may go unanswered: a reason that can be named from the entry and from what the document says is looked at. Without one a refusal is wrong."""

import functools
import math

import closed
import with_mpmath
from gmpy2 import mpq
from mpmath import libmp as lib
from outcome import BEHIND, WRITTEN_OUT
from trees import CIRCULAR, num, parts, walk
from with_mpmath import Big, Evaluator, Interval, NotReal, NoValue, Open, Unsure

LOOKED = 1000  # places behind the mark: what differs by less may go undecided where a function, π or e is in it
ROOTS, NESTED, PROOF = (
    12,
    8,
    5_000_000,
)  # different roots, roots inside one another and digits: up to these everything made of fractions and roots is proven
MOST = 2**53  # the largest exponent in a reply
MILLION = 3_321_930  # binary digits
FOLLOWED = 2 * 10**11  # digits before or behind the mark up to which a number that is no power of a fraction is followed
HALF = 500_000  # digits below the line up to which it is known what a power of a quotient lacks to 1
EXPONENT = 10_000  # digits of an exponent up to which a power of a quotient has its side of 1
BEYOND = "a number longer than is followed"
TOO_FAR = "a power of ten that cannot be said"
UNSHOWN = "a number that nothing shows to be whole"
LACKS = "what a power of a quotient lacks to 1"
UNTOLD = "that the references cannot tell either"
UNDECIDED = {
    "rel": "two sides that agree as far as is looked",
    "div": "a divisor next to 0",
    "mod": "a quotient next to a whole number",
    "pow": "a base next to 0",
    "fact": "the factorial of something next to a whole number",
    "sqrt": "the root of something next to 0",
    "root": "the root of something next to 0",
    "ln": "the logarithm of something next to 0",
    "log": "the logarithm of something next to 0",
    "abs": "the amount of something next to 0",
    "asin": "a function at the end of its range",
    "acos": "a function at the end of its range",
    "acosh": "a function at the end of its range",
    "atanh": "a function at the end of its range",
}


class Looking(Evaluator):
    """Sees so many places behind the mark and nothing below them."""

    def sign(self, x):
        side = super().sign(x)
        if isinstance(x, Interval) and not x.of and all(not end[1] or end[2] + end[3] < -LOOKED * MILLION // 1_000_000 for end in (x.lo, x.hi)):
            raise Open
        return side

    def absolute(self, x):
        self.sign(x)
        return super().absolute(x)

    def remainder(self, a, b):
        out = super().remainder(a, b)
        if not isinstance(b, Big) and isinstance(ratio := self.over(a, b), Interval):  # on which side of a whole number is it?
            self.sign(self.minus(ratio, mpq(int(lib.to_int(lib.mpf_nint(ratio.lo))))))
        return out

    def log(self, base, x):
        """That (1 + 10^−34)^34 is a power of 1 + 10^−34 is nothing that has to be seen."""
        out = super().log(base, x)
        long = any(not isinstance(y, (Interval, Big)) and with_mpmath.bits(y) > closed.SEEN for y in (base, x))
        return self.over(self.ln(x), self.ln(base)) if long and not isinstance(out, Interval) else out


def looking():
    return Looking(LOOKED * MILLION // 1_000_000 - 10, False)


def value(ev, tree):
    return ev.compare(*ev.all(list(tree[2:]))) if tree[0] == "rel" else ev.value(tree)


@functools.lru_cache(maxsize=2000)
def tried(tree):
    """What comes of it when it is worked out to as many places as are looked at: "" for a value, "no", "notyet", "open" or "beyond"."""
    try:
        value(looking(), tree)
        return ""
    except NoValue:
        return "no"
    except NotReal:
        return "notyet"
    except Open:
        found = "open"
    except Unsure:
        found = "beyond"
    below = {tried(part) for part in parts(tree)}  # in this order the reasons of the parts count
    return next((kind for kind in ("no", "notyet") if kind in below), found)


def smallest(tree, what):
    """The smallest parts of which this comes."""
    below = [found for part in parts(tree) if tried(part) == what for found in smallest(part, what)]
    return below or [tree]


def written_whole(tree):
    return all(t[0] in ("add", "mul", "pow", "fact") or t[0] == "num" and not t[2] for t in walk(tree))


ARITHMETIC = ("num", "neg", "add", "sub", "mul", "div", "mod", "fact", "pct", "own", "rel")


@functools.lru_cache(maxsize=2000)
def whole(tree):
    """Whether an exponent is a whole number, however long and however it is written."""
    if written_whole(tree):
        return True
    if tree[0] in ("neg", "sub") and all(map(whole, parts(tree))):
        return True
    if of_fractions(tree):
        return with_mpmath.is_whole(tree)
    q = closed.as_fraction(form) if algebraic(tree) and (form := closed.closed(tree)) is not None else None
    return q is not None and q.denominator == 1


@functools.lru_cache(maxsize=2000)
def of_fractions(tree):
    """Whether fractions are enough, all the way."""
    return all(t[0] in ARITHMETIC or t[:2] == ("call", "abs") or t[0] == "pow" and whole(t[2]) for t in walk(tree))


@functools.lru_cache(maxsize=2000)
def algebraic(tree):
    """Whether it is built from fractions and roots: everything about such a number can be proven."""

    def fraction(t):
        return of_fractions(t) or algebraic(t) and is_fraction(t)

    return all(
        t[0] in ARITHMETIC
        or t[:2] in (("call", "abs"), ("call", "sqrt"))
        or t[0] == "pow"
        and (whole(t[2]) or fraction(t[2]))
        or t[:2] == ("call", "root")
        and fraction(t[2])
        for t in walk(tree)
    )


def found_roots(tree):
    found = {t for t in walk(tree) if t[:2] in (("call", "sqrt"), ("call", "root")) or t[0] == "pow" and not whole(t[2])}
    return {t for t in found if not is_fraction(t)}


def roots(tree):
    """The different roots in it, and how many are inside one another."""

    def nested(t):
        return max(map(nested, parts(t)), default=0) + (t in found)

    found = found_roots(tree)
    return len(found), nested(tree)


def degree_of(root):
    """Which root it is, 1 where that is no number."""
    n = with_mpmath.as_fraction(root[2]) if root[0] == "pow" or root[1] == "root" else mpq(2)
    return 1 if n is None else int(n.denominator if root[0] == "pow" else abs(n.numerator) or 1)


def simple_root(root):
    """Whether it is a root of something that is no power, or of numbers that are not too long: then it shows by itself on which side of 1 it is."""
    base = root[1] if root[0] == "pow" else root[-1]
    exponent = with_mpmath.as_fraction(root[2]) if root[0] == "pow" or root[1] == "root" else mpq(2)
    times = 1 if exponent is None else abs(exponent.numerator if root[0] == "pow" else exponent.denominator)
    return base[0] != "pow" and times == 1 or longest_fraction(base) * times <= PROOF * 3.33


def powers_of(tree):
    """It, what it is a power of, and so on, also through signs and 1 or −1 ÷ it."""
    yield tree
    while tree[0] in ("neg", "own") or tree[0] == "div" and tree[1] in (num(1), ("neg", num(1))) or tree[0] == "pow" and whole(tree[2]):
        tree = tree[2] if tree[0] == "div" else tree[1]
        yield tree


def quotient_of(tree):
    """The quotient whose power it is: that is on the same side of 1."""
    return list(powers_of(tree))[-1]


def quotient_in(tree):
    """Whether something is divided in it by what is not short."""
    return any(t[0] == "div" and with_mpmath.length(t[2]) > 1000 for t in walk(tree))


def longest_fraction(tree):
    """The binary digits of the longest number in it that is worked out with fractions alone."""
    found = [(t, with_mpmath.as_fraction(t)) for t in walk(tree) if of_fractions(t)]
    return max((with_mpmath.length(t) * 3.33 if q is None else with_mpmath.bits(q) for t, q in found), default=1)


def unproven(tree, shown=("num", "0", 0), e=0):
    """Why the document promises no proof on which side of `shown` × 10^`e` a number of fractions and roots lies, or ""."""
    many, deep = roots(tree)
    if many > ROOTS:
        return "more than a dozen different roots"
    if deep > NESTED:
        return "more than eight roots inside one another"
    root = tree[1] if tree[0] == "neg" else tree
    root = root[2] if root[0] == "div" and root[1] == num(1) else root
    if many == 1 and root in found_roots(tree) and simple_root(root):
        beside_one = not e and abs(with_mpmath.as_fraction(shown)) == 1
        # both sides of the line, and those twice: numbers longer than a proof are not written out, and their size tells
        return "a root of numbers too long" if beside_one and PROOF / 4 < longest_fraction(root) / 3.33 <= PROOF else ""
    if many:
        exponents = [with_mpmath.as_fraction(t[2]) for t in walk(tree) if t[0] == "pow" or t[:2] == ("call", "root")]
        degree = max((with_mpmath.bits(q) for q in exponents if q is not None), default=1)
        size = longest_fraction(tree) * 2**many
        size *= 1 + any(quotient_in(part[-1] if part[0] == "call" else part[1]) for part in found_roots(tree))  # what is below a line counts too
        if degree > 22 or size > PROOF * 3.33:
            return "a root of numbers too long"
        # or both sides, as often times themselves as takes all roots away
        times = math.lcm(*(degree_of(t) for t in found_roots(tree)))
        return "a root of numbers too long" if 2 * times * max(multiplied_out(tree)) > PROOF else ""
    if not e and abs(with_mpmath.as_fraction(shown)) == 1 and (base := quotient_of(tree)) != tree:
        if any(t[0] == "pow" and with_mpmath.length(t[2]) > EXPONENT for t in powers_of(tree)):
            return "an exponent of more than ten thousand digits"
        if base[0] == "div" and all(map(whole, base[1:])):  # however long the numbers are
            return ""
        tree, shown = base, num(1)
    lengths = with_mpmath.proof_lengths(tree, shown, e) or [max(multiplied_out(tree))]
    return "more than five million digits" if min(lengths) > PROOF else ""


def multiplied_out(tree):
    """How many digits there are above and below the line when all of it is brought on one, at most. A root has its share of what is under it."""
    kind, inside = tree[1] if tree[0] == "call" else tree[0], parts(tree)
    if whole(tree) or not inside:
        return longest(tree), 0
    if kind in ("pow", "root", "sqrt"):
        n = with_mpmath.as_fraction(tree[2]) or 1 if kind == "pow" else mpq(1, degree_of(tree))
        top, below = (float(min(abs(n), 10**18)) * length for length in multiplied_out(tree[1] if kind == "pow" else tree[-1]))
        return (below, top) if n < 0 else (top, below)
    if kind in ("add", "sub", "mul", "div"):
        (a, b), (c, d) = map(multiplied_out, inside)
        return (a + c, b + d) if kind == "mul" else (a + d, b + c) if kind == "div" else (max(a + d, b + c), b + d)
    return multiplied_out(inside[-1])


def provable(tree):
    """Whether the document promises an answer however close it is."""
    kind, inside = tree[1] if tree[0] == "call" else tree[0], parts(tree)
    if kind == "rel" and closed.closed(inside[0]) is not None and closed.closed(inside[0]) == closed.closed(inside[1]):
        return True
    if all(map(is_fraction, inside)):
        return True
    if kind in CIRCULAR:
        return closed.closed(inside[0]) is not None and is_fraction(("div", inside[0], ("pi",)))
    if kind == "mod":
        return told(inside[1]) and (
            is_fraction(inside[0]) and not closed.closed(inside[0]) or is_fraction(("div", *inside)) or proven(("add", *inside))
        )
    if kind == "fact":
        return False
    return all(map(told, sides(kind, *inside)))


def sides(kind, *inside):
    """The numbers whose side of 0 decides whether there is a value."""
    if kind == "rel":
        return [("sub", *inside)]
    if kind == "div":
        return inside[1:]
    if kind == "log":
        return [*inside, ("sub", inside[0], num(1))]
    if kind in ("asin", "acos", "acosh", "atanh"):
        return [("sub", inside[0], num(1)), ("add", inside[0], num(1))]
    return inside


def is_fraction(tree):
    form = closed.closed(tree)
    return form is not None and closed.as_fraction(form) is not None


def proven(tree):
    """Whether it is made of fractions and roots, and of so few that the document promises a proof."""
    return algebraic(tree) and not unproven(tree)


def power_beside_one(tree):
    """Whether it is what a power of a quotient lacks to 1: the side is promised however long the numbers are."""
    if tree[0] not in ("add", "sub"):
        return False
    return any(
        with_mpmath.as_fraction(one) in (1, -1) and quotient_of(power) != power and algebraic(power) and not unproven(power, num(1))
        for power, one in (tree[1:], tree[:0:-1])
    )


def told(tree):
    """Whether its side of 0 can be known: as a fraction, by a proof or by looking."""
    if is_fraction(tree) or proven(tree) or power_beside_one(tree):
        return True
    ev = looking()
    try:
        ev.sign(ev.value(tree))
        return True
    except (NoValue, NotReal, Open, Unsure):
        return False


def below_zero(tree):
    ev = looking()
    try:
        return ev.sign(ev.value(tree)) < 0
    except Open:
        return False


def undecided(tree):
    """What cannot be decided by looking, in words, or ""."""
    if tried(tree) != "open":
        return ""
    found, known = "", {}
    for part in smallest(tree, "open"):
        if why := open_question(part):
            found = found or why
            continue
        right = with_mpmath.answer(part, 50)
        if right.kind in ("no", "notyet"):  # this goes before all that is not known
            return ""
        if right.kind == "number":
            known[part] = as_number(right, 50)
    # with those in place that are known although they are close, there may be another question behind them
    return found or (undecided(replaced(tree, known)) if known and tree not in known else "")


def large_primes_hide_it(tree):
    """Whether everything that cannot be decided by looking has two roots in it that share a large prime. Nothing else in the entry is excused by them."""
    return tried(tree) == "open" and all(map(closed.large_shared, smallest(tree, "open")))


def as_number(o, digits):
    behind = digits - o.e
    return num(o.sign * int(o.cut) * 10 ** max(0, -behind), max(0, behind))


def replaced(tree, known):
    if tree in known:
        return known[tree]
    return tuple(replaced(t, known) if isinstance(t, tuple) else t for t in tree)


def factorial_multiplied_out(tree):
    """Whether quotients are compared that have a long factorial in a product, as in n × (n − 1)!: only multiplied out are they the same."""
    products = [t for t in walk(tree) if t[0] == "mul" and any(f[0] == "fact" and with_mpmath.length(f) > 1000 for f in t[1:])]
    quotients = [t for t in walk(tree) if t[0] == "div"]
    return bool(products and quotients) and all(map(algebraic, parts(tree))) and 4 * longest(tree) * 2 ** len(found_roots(tree)) > PROOF


def open_question(part):
    power = part[1:] if part[0] == "pow" else part[:1:-1] if part[:2] == ("call", "root") else None
    if power and below_zero(power[0]):
        form = closed.closed(power[1])
        if form is not None and not closed.sum_below(power[1]) and not {"π", "e"} <= {base for term in form for base, _ in term}:
            return ""  # what has both π and e in it may be a fraction for all that is known
        return "a negative number to a power that may be a fraction"
    if provable(part):
        return ""
    return UNDECIDED.get(part[1] if part[0] == "call" else part[0], "an angle next to one where the function has no value")


@functools.lru_cache(maxsize=2000)
def longest(tree):
    """How many digits the longest number on the way to its value has before or behind the mark."""
    sides_of = [("sub", *tree[2:])] if tree[0] == "rel" else [tree]
    return max(with_mpmath.length(t) for whole in (*sides_of, *parts(tree)) for t in walk(whole))


def first_digit_due(tree):
    """Whether a small number has to have its first digit: nothing cancels in it, and it is no longer than is followed."""
    return with_mpmath.seen(tree) and not too_long(tree)


def plain_to_see(tree):
    """Whether a statement is told by the size of a giant alone, which has a short number on its other side and no second giant beside it."""
    if tree[0] != "rel" or not (look := with_mpmath.first_look(tree)) or lib.mpf_sign(look.lo) * lib.mpf_sign(look.hi) <= 0:
        return False
    giants = [t for t in walk(tree) if t[0] in ("add", "sub", "rel") and min(map(longest, parts(t))) > WRITTEN_OUT]
    return look.lo[2] + look.lo[3] > MILLION and not giants


def of_powers(tree):
    """Whether it is a product or a quotient of powers of fractions."""
    if tree[0] == "pow":
        return of_powers(tree[1]) and whole(tree[2])
    return tree[0] == "num" or tree[0] in ("neg", "mul", "div") and all(map(of_powers, parts(tree)))


def too_long(tree):
    """The reason of a number that is longer than is followed, or ""."""
    return BEYOND if longest(tree) > (MOST if of_powers(tree) else FOLLOWED) else ""


def shown_whole(tree):
    """Whether it can be seen from its writing that a number too long to write out is whole or not."""
    if written_whole(tree) or tree[0] == "num":
        return True
    if tree[0] == "call" and tree[1] not in ("sqrt", "root", "abs"):
        return False
    if tree[0] == "pow" and (n := with_mpmath.as_fraction(tree[2])) is not None and n < 0:  # that is a line as well
        return shown_whole(tree[1]) and whole(tree[1])
    return all(map(shown_whole, parts(tree))) and (tree[0] != "div" or whole(tree[2]))


def long_power(tree):
    """Whether it is a power of a quotient with too many digits below the line."""
    return tree[0] == "pow" and any(with_mpmath.length(("pow", y[2], tree[2])) > HALF for y in walk(tree[1]) if y[0] == "div")


def lacks(tree):
    """Whether a sum with such a power in it goes away as far as is looked, so that what the power lacks to a round number is all that is left."""
    sums = [t for t in walk(tree) if t[0] in ("add", "sub") and any(map(long_power, walk(t)))]
    return any(with_mpmath.differ_by_less(t, num(0), LOOKED) is not False for t in sums)


def proof_too_long(tree):
    """Why nobody has to prove on which side of 0 something in it lies that decides, and is too near to be told by looking, or ""."""
    for part in walk(tree):
        kind = part[1] if part[0] == "call" else part[0]
        if kind not in UNDECIDED:
            continue
        for side in sides(kind, *parts(part)):
            if whole(side) or not algebraic(side) or power_beside_one(side) or with_mpmath.differ_by_less(side, num(0), LOOKED) is False:
                continue
            if why := unproven(side):
                return why
    return ""


def side_unproven(tree, right, digits):
    """Why nobody has to know on which side of a round number of so many digits it lies, or ""."""
    if right.kind != "number" or not algebraic(tree):
        return ""
    for cut, e in ((right.cut, right.e), (right.cut + 1, right.e), (0, 0)):
        shown = ("num", str(cut), digits) if right.sign >= 0 else ("neg", ("num", str(cut), digits))
        scaled = ("mul", tree, ("pow", num(10), num(-e))) if e else tree
        if with_mpmath.differ_by_less(scaled, shown, digits + BEHIND) and (why := unproven(tree, shown, e)):
            return why
    return ""


def reason(tree, kind, right, digits):
    """Why `kind` ("cant" or "much") may stand where the references have the outcome `right`, or ""."""
    found = tried(tree)
    if found in ("no", "notyet") and right.kind in (found, "unsure"):  # it is plain, unless a number has to be seen through that is too long
        failing = [too_long(part) for part in smallest(tree, found)]
        return failing[0] if kind == "much" and all(failing) else ""
    if kind == "cant":
        if tree[0] == "rel" and factorial_multiplied_out(tree):
            return "more than five million digits"
        return (
            undecided(tree)
            or proof_too_long(tree)
            or (UNTOLD if right.kind == "unsure" and found == "beyond" and longest(tree) <= WRITTEN_OUT else "")
        )
    if with_mpmath.large_tangent(tree, digits) or plain_to_see(tree):  # however long the number in it is
        return ""
    if right.kind == "unsure":
        look = with_mpmath.first_look(tree)
        known = (
            look
            and lib.mpf_sign(look.lo) * lib.mpf_sign(look.hi) > 0
            and (tree[0] == "rel" or max(e[2] + e[3] for e in (look.lo, look.hi)) < MILLION)
        )
        return too_long(tree) or (LACKS if lacks(tree) else "") or (UNTOLD if longest(tree) > WRITTEN_OUT and not known else "")
    if right.kind == "number" and abs(right.e) > MOST:
        return TOO_FAR
    if right.kind == "huge" or right.kind == "number" and right.ends and not right.e and with_mpmath.length(tree) > WRITTEN_OUT:
        return "" if shown_whole(tree) else UNSHOWN
    return too_long(tree) or (LACKS if lacks(tree) else "") or side_unproven(tree, right, digits)
