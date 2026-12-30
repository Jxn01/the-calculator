"""Replies made wrong on purpose. A referee that lets one of these pass is no referee.

Each control takes a right reply and gives one that claims something false, or `None` where it does not apply.
"""

from gmpy2 import mpz

import with_mpmath
import closed
import reasons
from judge import allowed, deep, value_tree
from outcome import COUNTED
from trees import num, plain, read_plain


def _shown(r):
    return r["kind"] == "number" and "huge" not in r


def digit(rng, case, r, truth):
    """One digit is another."""
    if not _shown(r):
        return None
    text = r["int"] + r["frac"]
    at = rng.randrange(len(text))
    if text == "0" or len(r["int"]) > 1000 and at < 900:
        return None
    other = rng.choice([d for d in "0123456789" if d != text[at]])
    text = text[:at] + other + text[at + 1 :]
    whole, rest = text[: len(r["int"])], text[len(r["int"]) :]
    if whole[0] == "0" and len(whole) > 1 or "e" in r and whole == "0" or not r["more"] and rest.endswith("0"):
        return None  # caught by its form alone, which would prove nothing about digits
    return {**r, "int": whole, "frac": rest}


def rounded(rng, case, r, truth):
    """The last digit is rounded instead of cut."""
    if not _shown(r) or not r["more"] or not r["frac"]:
        return None
    further = with_mpmath.answer(case.tree, case.digits + 1)
    if further.kind != "number" or further.cut % 10 < 5 or len(r["frac"]) != case.digits:
        return None
    text = str(mpz(r["int"] + r["frac"]) + 1).zfill(len(r["int"] + r["frac"]))
    whole, rest = text[: len(text) - len(r["frac"])], text[len(text) - len(r["frac"]) :]
    out = {**r, "int": whole, "frac": rest}
    return None if "e" in r and len(whole) > 1 or allowed(case, out, further) else out


def ends(rng, case, r, truth):
    """What goes on is said to end."""
    if truth.ends:  # it does, and the reply only did not know
        return None
    return {**r, "more": False} if _shown(r) and r["more"] and r["frac"].rstrip("0") == r["frac"] != "" else None


def goes_on(rng, case, r, truth):
    """What ends is said to go on, once more with zeros behind it. Where no closed form tells, this may be ignorance, which is counted instead."""
    if not _shown(r) or r["more"] or closed.closed(case.tree) is None:
        return None
    return {**r, "more": True, "frac": rng.choice([r["frac"], r["frac"].ljust(case.digits, "0")])}


def fewer(rng, case, r, truth):
    """Only the first of the digits that were asked for."""
    return {**r, "frac": r["frac"][: rng.randrange(len(r["frac"]))]} if _shown(r) and r["more"] and r["frac"] else None


def sign(rng, case, r, truth):
    """The other sign."""
    if r["kind"] != "number" or (r.get("int"), r.get("frac"), r.get("more")) == ("0", "", False):
        return None
    return {**r, "sign": "" if r["sign"] else "−"}


def power(rng, case, r, truth):
    """Off by a power of ten."""
    return {**r, "e": r["e"] + rng.choice([-1, 1])} if "e" in r and r["e"] != -1 else None


def kind(rng, case, r, truth):
    """One kind stands in for another."""
    swap = {"no": "notyet", "notyet": "no", "true": "false", "false": "true"}
    return {**r, "kind": swap[r["kind"]]} if r["kind"] in swap else None


def equal(rng, case, r, truth):
    """Two numbers that are not the same are called equal."""
    return {**r, "kind": "true"} if r["kind"] == "false" and case.tree[1] == "=" else None


def nothing_there(rng, case, r, truth):
    """A value is said not to exist."""
    return {"kind": rng.choice(["no", "notyet", "none"]), "entry": r["entry"], "link": r["link"]} if r["kind"] == "number" else None


def exact(rng, case, r, truth):
    """An exact form that is close and not equal."""
    if not _shown(r) or not r["more"] or "e" in r or len(r["frac"]) < 10:
        return None
    mark = "," if case.locale == "hu" else "."
    text = r["int"] + mark + r["frac"]
    if with_mpmath.are_equal(case.tree, value_tree(r)):  # the value does end there, and the reply only did not know
        return None
    return {**r, "exact": f"−{text}" if r["sign"] else text}


def length(rng, case, r, truth):
    """A long number has one digit more or less."""
    if "huge" not in r or "count" not in r["huge"] or not truth.count:
        return None
    return {**r, "huge": {**r["huge"], "count": str(int(r["huge"]["count"]) + rng.choice([-1, 1]))}}


def end(rng, case, r, truth):
    """A digit at one of the two ends of a long number is another."""
    if "huge" not in r:
        return None
    name = rng.choice([n for n in ("first", "last") if n in r["huge"]])
    text = r["huge"][name]
    at = rng.randrange(1, 20)
    text = text[:at] + rng.choice([d for d in "0123456789" if d != text[at]]) + text[at + 1 :]
    return {**r, "huge": {**r["huge"], name: text}}


def uncounted(rng, case, r, truth):
    """The length of a long number, its first digits or both are left out."""
    if "huge" not in r or "count" not in r["huge"] or len(r["huge"]["count"]) > COUNTED:
        return None
    gone = rng.choice([{"count"}, {"first"}, {"count", "first"}])
    return {**r, "huge": {k: v for k, v in r["huge"].items() if k not in gone}}


def made_up(rng, case, r, truth):
    """A length and first digits for a number that is too long for them."""
    if "huge" not in r or "count" in r["huge"]:
        return None
    return {**r, "huge": {**r["huge"], "count": str(rng.randrange(10**7, 10**30)), "first": str(rng.randrange(10**19, 10**20))}}


def not_written(rng, case, r, truth):
    """Of a number that can be written out only the ends are given."""
    if not _shown(r) or r["more"] or r["frac"] or "e" in r or len(r["int"]) < 21:
        return None
    out = {k: v for k, v in r.items() if k not in ("int", "frac", "more", "exact")}
    ends = {"last": r["int"][-20:]}
    return {**out, "huge": rng.choice([ends, {"count": str(len(r["int"])), "first": r["int"][:20], **ends}])}


def reading(rng, case, r, truth):
    """The entry is shown as something else: two signs that bind alike have changed places."""
    for a, b in ((" × ", " ÷ "), (" + ", " − "), ("^", " × ")):
        if a in r["link"]:
            changed = r["link"].replace(a, b, 1)
            try:
                read_plain(changed)
            except Exception:
                continue
            return {**r, "link": changed}
    return None


def refused(rng, case, r, truth):
    """What has an answer is refused, although nothing in it is a reason for that."""
    kind = rng.choice(["cant", "much"])
    if r["kind"] in ("cant", "much", "over") or deep(case.text, case.tree) or reasons.reason(case.tree, kind, truth, case.digits):
        return None
    return {"kind": kind, "entry": r["entry"], "link": r["link"]}


def no_exact(rng, case, r, truth):
    """An exact form that has to be there is left out."""
    return (
        {k: v for k, v in r.items() if k != "exact"}
        if r.get("more") and "exact" in r and closed.due(case.tree)[0] and not reasons.undecided(case.tree)
        else None
    )


def not_simple(rng, case, r, truth):
    """An exact form that is right and could be shorter: 2/6, √8, or the entry over again."""
    if not _shown(r) or "exact" not in r:
        return None
    mark = "," if case.locale == "hu" else "."
    tree = read_plain(r["exact"], mark)
    worse = [("div", ("mul", num(2), tree), num(2)), ("mul", tree, ("call", "sqrt", num(4)))]
    if tree[0] == "div" and tree[1][0] == tree[2][0] == "num":
        worse.append(("div", num(2 * int(tree[1][1])), num(2 * int(tree[2][1]))))
    if tree[0] == "mul" and tree[1][0] == "num" and tree[2][:2] == ("call", "sqrt") and tree[2][2][0] == "num":
        taken = int(tree[1][1])
        under = taken**2 * int(tree[2][2][1])
        if taken > 1 and (under <= closed.TAKEN_APART or closed.primes(taken)[0][0] <= closed.SMALL[-1]):  # else the document lets it stand there
            worse.append(("call", "sqrt", num(under)))
    if closed.closed(case.tree) is not None and case.tree[0] != "neg" and closed.closed(tree) is not None and plain(case.tree) != plain(tree):
        worse = [case.tree] if rng.random() < 0.5 and closed.unsimplified(case.tree, case.tree) else worse
    return {**r, "exact": plain(rng.choice(worse), mark)}


CONTROLS = {
    f.__name__.replace("_", " "): f
    for f in (
        digit,
        rounded,
        ends,
        goes_on,
        fewer,
        sign,
        power,
        kind,
        equal,
        nothing_there,
        exact,
        no_exact,
        not_simple,
        refused,
        length,
        end,
        uncounted,
        made_up,
        not_written,
        reading,
    )
}
# These need a giant of a certain sort, which not every run has. The self-test tries them all.
RARE = {"end", "not written", "uncounted", "made up"}
