"""Holds one reply against what the two references say. Every claim in a reply is checked as a claim; there is no tolerance in any digit."""

import os.path
from dataclasses import dataclass, field

import closed
import reasons
import with_mpmath
from mpmath import libmp as lib
from outcome import BEHIND, COUNTED, NOT_COUNTED, PLAIN, WRITTEN_OUT, reply
from typed import NOT_PARDON, UNREAD
from trees import Unreadable, num, parts, plain, rational, read_plain, walk

KINDS = {"number", "true", "false", "no", "none", "open", "cant", "much", "pardon", "offline", "notyet", "unfinished", "over"}
SHRUGS = {"cant", "much", "over"}
NEVER = {"none", "open", "offline"}  # for equations, problems and data, and none of these is ever an entry here
DEEPEST = 200  # things inside one another that are always read
# A fault that is known and waits to be mended. It is counted by itself, so that a new one stands out; in the lists it counts as wrong.
LARGE = "known: a prime above 8192 that two roots share is not seen everywhere, and never in the form"
OF_LARGE = "form of exact:"
OF_UNSEEN = ("exact: missing", "more: it ends there", "refused: 'cant'")
ROUND, NOTHING = "round number shown, truth on the other side", "zeros shown, truth has a first digit"  # both allowed as far as that goes


@dataclass
class Case:
    """An entry, what it means, and how it was asked."""

    name: str  # seed:batch:index, enough to make it again
    family: str
    tree: tuple
    text: str
    locale: str
    digits: int
    never: frozenset = frozenset()  # the kinds that its making rules out
    only: str = ""  # the one kind that is right, for an entry whose refusal is the answer


@dataclass
class Truth:
    """What both references say."""

    outcome: object
    alone: str = None  # set when only one of them knows
    quarrel: str = None  # set when they contradict each other


@dataclass
class Verdict:
    status: str  # ok, wrong, known, shrug, unsure, quarrel
    what: str = ""  # one class of finding, to be counted
    notes: list = field(default_factory=list)


def same(a, b, digits):
    """The two outcomes as one, or `None` when they contradict each other. Of a long number each may know a part the other does not."""
    if a.kind == b.kind == "huge":
        if a.sign != b.sign or a.last != b.last or any(None not in pair and pair[0] != pair[1] for pair in ((a.count, b.count), (a.first, b.first))):
            return None
        a.count, a.first = a.count or b.count, a.first or b.first
        return a
    if a.kind == "number" and b.kind == "huge" and a.ends and a.e == 0:  # one wrote it out, the other did not
        written = reply(a, digits)["int"]
        ends = (
            len(written) > 40 and a.rational and written[-20:] == b.last and b.count in (None, str(len(written))) and b.first in (None, written[:20])
        )
        return a if ends and a.sign == b.sign else None
    if a.kind == "number" and b.kind == "long" and a.rational and len(reply(a, digits)["int"]) > 100_000:  # not whole, and written out by one
        return a if a.why is None else None
    if {a.kind, b.kind} == {"huge", "long"}:
        whole, long = (a, b) if a.kind == "huge" else (b, a)
        return whole if long.why else None
    if a.kind == b.kind == "long":
        return b if a.why else a
    return a if reply(a, digits) == reply(b, digits) else None


def truth(tree, digits, pari):
    a = with_mpmath.answer(tree, digits)
    b = pari.answer(tree, digits)
    if a.kind == "unsure" or b.kind == "unsure":
        known, silent = (a, b) if b.kind == "unsure" else (b, a)
        out = Truth(known, alone=silent.why)
    else:
        both = same(a, b, digits)
        out = Truth(both or a, quarrel=None if both else f"mpmath: {shown(a, digits)}   PARI: {shown(b, digits)}")
    return out


def shown(outcome, digits):
    text = str(reply(outcome, digits))
    return text if len(text) < 600 else text[:400] + " … " + text[-100:]


def easy(tree):
    """Small sums with fractions: there is no excuse for not answering these."""
    return rational(tree) and sum(1 for _ in walk(tree)) < 60 and all(small(t) for t in walk(tree))


def small(t):
    if t[0] == "num":
        return len(t[1]) < 40
    if t[0] == "fact":
        return t[1][0] == "num" and len(t[1][1]) < 4
    return (
        t[0] != "pow"
        or t[1][0] == "num"
        and (t[2] if t[2][0] == "num" else t[2][1])[1:] < ("999", 1)
        and len((t[2] if t[2][0] == "num" else t[2][1])[1]) < 4
    )


class Wrong(Exception):
    pass


def check_form(r, digits):
    """What docs/reply.md says about the fields, whatever the value."""
    kind = r.get("kind")
    if kind not in KINDS:
        raise Wrong(f"form: no such kind: {kind!r}")
    for name in ("entry", "link"):
        if not isinstance(r.get(name), str):
            raise Wrong(f"form: {name} is missing")
    allowed = {"kind", "entry", "link"} | ({"sign", "int", "frac", "more", "e", "exact", "huge"} if kind == "number" else set())
    if set(r) - allowed:
        raise Wrong(f"form: fields that do not belong: {sorted(set(r) - allowed)}")
    if kind != "number":
        return
    if r.get("sign") not in ("", "−"):
        raise Wrong("form: the sign")
    if "huge" in r:
        huge = r["huge"]
        if {"int", "frac", "more", "e", "exact"} & set(r) or set(huge) - {"count", "first", "last"}:
            raise Wrong("form: the fields of a huge number")
        if (
            not all(isinstance(v, str) and v.isascii() and v.isdigit() for v in huge.values())
            or len(huge.get("last", "")) != 20
            or len(huge.get("first", "1" * 20)) != 20
            or huge.get("first", "1").startswith("0")
            or "count" in huge
            and (huge["count"].startswith("0") or len(huge["count"]) < 8 and int(huge["count"]) <= WRITTEN_OUT)
        ):
            raise Wrong("form: the digits of a huge number")
        return
    whole, rest = r.get("int"), r.get("frac")
    if not (isinstance(whole, str) and isinstance(rest, str) and isinstance(r.get("more"), bool)):
        raise Wrong("form: int, frac or more")
    if not (whole.isascii() and whole.isdigit()) or len(whole) > 1 and whole[0] == "0" or rest and not (rest.isascii() and rest.isdigit()):
        raise Wrong(f"form: not a row of digits: {whole[:20]!r}, {rest[-20:]!r}")
    if len(rest) > digits:
        raise Wrong("form: more digits than were asked for")
    if r["more"] and len(rest) < digits:
        raise Wrong(f"form: {len(rest)} digits after the mark, and not all that were asked for")
    if not r["more"] and rest.endswith("0"):
        raise Wrong("form: zeros at the end of all there is")
    if "e" in r and (not isinstance(r["e"], int) or isinstance(r["e"], bool) or r["e"] == 0 or whole == "0" or len(whole) != 1):
        raise Wrong("form: scientific notation")
    if "e" in r and r["e"] >= -PLAIN or whole == "0" and len(rest) - len(rest.lstrip("0")) >= PLAIN and rest.strip("0"):
        raise Wrong(f"form: scientific notation starts where the first digit is more than {PLAIN} places behind the mark")


def check_reading(case, r):
    """The entry as it was understood, in the notation of the language and in that of links."""
    if any(t[0] == "later" for t in walk(case.tree)):  # its meaning is not known here, but both notations have to be of the same entry
        if r["entry"] != r["link"] and r["entry"].replace(",", ".").replace("gyök(", "root(") != r["link"].replace(",", "."):
            raise Wrong("reading: entry and link are not the same")
        return
    for name, mark in (("link", "."), ("entry", "," if case.locale == "hu" else ".")):
        try:
            understood = read_plain(r[name], mark)
        except (Unreadable, IndexError) as why:
            raise Wrong(f"reading: {name} cannot be read: {why}"[:300]) from None
        if understood != case.tree:
            raise Wrong(f"reading: {name} means {plain(understood)}"[:300])


def value(r):
    """What the digits of a reply say, in one form for equal numbers."""
    return r["sign"], r["int"], r["frac"].rstrip("0"), r.get("e", 0)


def value_tree(r):
    tree = ("num", (r["int"] + r["frac"]).lstrip("0") or "0", len(r["frac"]))
    if r.get("e"):
        tree = ("mul", tree, ("pow", num(10), num(r["e"])))
    return ("neg", tree) if r["sign"] else tree


def shows_nothing(r):
    return not (r["int"] + r["frac"]).strip("0")


def shown_between(r):
    """Between which two amounts a number lies of which these digits are shown."""
    row, power = int(r["int"] + r["frac"]), r.get("e", 0) - len(r["frac"])
    return [
        lib.mpf_mul(lib.from_int(n), lib.mpf_pow_int(lib.from_int(10), power, 400, way), 400, way) for n, way in ((row, "d"), (row + r["more"], "u"))
    ]


def check_first_look(case, r):
    """What needs no reference: some 60 digits are known at a first look, unless something cancels, and with them kind, sign, size and the first digits."""
    look = with_mpmath.first_look(case.tree)
    if look is None:
        return
    if r["kind"] in ("no", "notyet"):
        raise Wrong(f"kind: {r['kind']!r}, and it has a value")
    side = lib.mpf_sign(look.lo) if lib.mpf_sign(look.lo) == lib.mpf_sign(look.hi) else 0
    if case.tree[0] == "rel":
        if side and (r["kind"] == "true") != (case.tree[1] in ("≠", *(("<", "≤") if side < 0 else (">", "≥")))):
            raise Wrong(f"kind: {r['kind']!r}, and the {'left' if side > 0 else 'right'} side is larger")
        return
    if not side:
        return
    near, far = (lib.mpf_abs(end) for end in ((look.lo, look.hi) if side > 0 else (look.hi, look.lo)))
    size = f"it is {'−' if side < 0 else ''}{lib.to_str(near, 20)}"
    if "huge" in r:
        if far[2] + far[3] < WRITTEN_OUT * 3.32 or (r["sign"] == "−") != (side < 0):
            raise Wrong(f"digits: a long whole number, and {size}")
        (_, few, tens), (_, many, tens_of_far) = (lib.to_digits_exp(end, 70, 10) for end in (near, far))
        if tens == tens_of_far:
            known = os.path.commonprefix([few, many])[:30]
            count, first = r["huge"].get("count", str(tens + 1)), r["huge"].get("first", "")
            if count != str(tens + 1) or os.path.commonprefix([first, known]) not in (first, known):
                raise Wrong(f"huge: it has {tens + 1} digits, the first of which are {known}")
        return
    low, high = shown_between(r)
    nothing = shows_nothing(r)
    if lib.mpf_lt(far, low) or lib.mpf_gt(near, high) or (r["sign"] == "−") != (side < 0) and (r["sign"] or not nothing):
        raise Wrong(f"digits: {size}")
    if nothing and lib.mpf_lt(far, lib.mpf_pow_int(lib.from_int(10), -PLAIN, 100, "f")) and reasons.first_digit_due(case.tree):
        raise Wrong(f"digits: nothing but zeros, and {size}")


def excused(case, r, o):
    """Whether a value is so close to the number that is shown that the documents allow it to be taken for that number."""
    if r["sign"] and shows_nothing(r):
        return False  # who knows the sign knows the first digit
    tree, shown_tree = case.tree, value_tree({**r, "e": 0})
    if r.get("e"):  # of a very small number the digits count from its first one
        tree = ("mul", tree, ("pow", num(10), num(-r["e"])))
    return with_mpmath.differ_by_less(tree, shown_tree, case.digits + BEHIND)


def allowed(case, r, o):
    """Why the document lets the round number that is shown stand for a value on its other side, or ""."""
    if with_mpmath.large_tangent(case.tree, case.digits) or shows_nothing(r) and reasons.first_digit_due(case.tree) or not excused(case, r, o):
        return ""
    if not reasons.algebraic(case.tree):
        return f"a function, π or e in what is within 10^−(digits + {BEHIND}) of it"
    # what is made of fractions and roots alone is never shown on a side that is not proven; as zeros it may be
    why = reasons.unproven(case.tree) if shows_nothing(r) else ""
    return f"no proof is promised, {why}" if why else ""


def check_long(case, r, o, notes):
    """A whole number for which one of the two, the reply or the references, has only a length and the digits at both ends."""
    if o.kind == "huge":
        true, minus = {"last": o.last, "count": o.count, "first": o.first}, o.sign < 0
    else:
        want = reply(o, case.digits)
        if want["frac"] or want["more"] or "e" in want:
            raise Wrong("huge: not a whole number")
        whole, minus = want["int"], bool(want["sign"])
        true = {"last": whole[-20:].zfill(20), "count": str(len(whole)), "first": whole[:20]}
    if bool(r["sign"]) != minus:
        raise Wrong("sign")
    if "huge" not in r:
        if len(r["int"]) > WRITTEN_OUT:
            raise Wrong("huge: written out, although it has more than a million digits")
        if r["frac"] or r["more"] or "e" in r or r["int"][-20:] != o.last or o.why == NOT_COUNTED:
            raise Wrong("huge: written out, and not right")
        said = {"last": o.last, "count": str(len(r["int"])), "first": r["int"][:20]}
    else:
        said = r["huge"]
        if true["count"] and int(true["count"]) <= WRITTEN_OUT:
            raise Wrong("huge: it has a million digits at most and has to be written out")
    counted = true["count"] is not None and len(true["count"]) <= COUNTED
    untold = []
    for name, is_true in true.items():
        if name in said and is_true is not None and said[name] != is_true:
            raise Wrong(f"huge: {name} is {is_true}"[:300])
        if name in said and is_true is None:
            if name == "count" and o.why == NOT_COUNTED and len(said[name]) <= COUNTED:
                raise Wrong(f"huge: {name} is wrong, {o.why}")
            untold.append(name)
        if name not in said and counted:
            if is_true is not None:
                raise Wrong(f"huge: {name} is missing, it is {is_true}"[:300])
            untold.append(name)
    if untold:
        raise Wrong(f"unsure: {' and '.join(untold)} of a long whole number")
    if true["count"] is None and o.why != NOT_COUNTED:
        raise Wrong("unsure: the length of a long whole number")
    if not counted and "count" not in said:
        notes.append(f"a long whole number without count and first: {NOT_COUNTED}")


def check_number(case, r, o, notes):
    if o.kind == "long" and "huge" in r and (whole := with_mpmath.as_whole(case.tree, case.digits)) and whole.kind == "huge":
        notes.append("a long whole number whose base or exponent was recognised, not proven, by one reference")
        o = whole
    if o.kind == "long":
        raise Wrong(f"unsure: {o.why}" if o.why and "huge" in r else "kind: digits for a number that is too long to have been worked out")
    if o.kind == "huge" or "huge" in r:
        return check_long(case, r, o, notes)
    want = reply(o, case.digits)
    if len(r["int"]) > WRITTEN_OUT or len(want["int"]) > WRITTEN_OUT:
        raise Wrong("kind: written out, although it has more than a million digits before the mark")
    got = {name: r.get(name) for name in ("sign", "int", "frac", "more", "e")}
    if got == {name: want.get(name) for name in got}:
        return
    # not the digits of the value: may the engine have been unable to tell it from a number that ends?
    if r["more"]:
        if o.ends and value(r) == value(want):
            if closed.closed(case.tree) is not None or reasons.algebraic(case.tree):
                raise Wrong("more: it ends there")
            notes.append("more to come, although it ends: not known to be equal")
            return
        if why := allowed(case, r, o):
            notes.append(f"{NOTHING if shows_nothing(r) else ROUND}: {why}")
            return
    if not r["more"] and not o.ends and want["int"] == r["int"] and want["frac"].startswith(r["frac"]):
        raise Wrong("more: it goes on")
    raise Wrong("digits: should be " + shown(o, case.digits))


def form_of(case, r):
    """The exact form, read and compared with the entry before anything in the reply is excused, and how sure that is: `None` if it cannot be told."""
    text = r["exact"]
    if not r["more"]:
        raise Wrong("exact: beside digits that are all of it")
    try:
        tree = read_plain(text, "," if case.locale == "hu" else ".")
    except (Unreadable, IndexError) as why:
        raise Wrong(f"exact: cannot be read: {why}"[:300]) from None
    if rational(tree) and (of_it := with_mpmath.answer(tree, case.digits)).kind == "number" and of_it.ends:
        if value(reply(of_it, case.digits)) == value(r):
            raise Wrong("exact: a number that ends there, beside digits that go on")
    known, sure = closed.closed(case.tree), "proven"
    same = known is not None and closed.closed(tree) == known or with_mpmath.are_equal(case.tree, tree)
    if same is None:  # then at least in all digits that are shown, and some more
        by = num(-r.get("e", 0))
        same = with_mpmath.differ_by_less(*(("mul", t, ("pow", num(10), by)) for t in (case.tree, tree)), case.digits + 10)
        sure = None if same is None else "digits"
    if same is False:
        raise Wrong(f"exact: {text} is another number"[:300])
    return tree, sure


def check_exact(case, r, form_there, notes):
    """The exact form: is it there, and is it as simple as it can be?"""
    text, (form, why) = r.get("exact"), closed.due(case.tree) if r["more"] else (None, "")
    if text is None:
        if form is not None and reasons.undecided(case.tree):
            notes.append("no exact form: something in it is nearer to a round number than what is looked at")
        elif form is not None:
            raise Wrong(f"exact: missing, it is {plain(form)}"[:300])
        if why:
            notes.append(f"no exact form: {why}")
        return
    tree, sure = form_there
    if sure == "digits":
        notes.append("an exact form compared by its digits alone")
    if (
        closed.closed(case.tree) is None
        and any(t[0] == "call" and t[1] not in ("sqrt", "root") for t in walk(tree))
        and with_mpmath.plain_value(case.tree)
    ):
        notes.append("an exact form with a function in it, where the digits are those of a fraction or of one times π")
    if why := closed.unsimplified(tree, case.tree):
        raise Wrong(f"form of exact: {text[:200]} is written {why}" + (f", it is {plain(form)}"[:200] if form else ""))
    if sure is None:
        raise Wrong("unsure: an exact form that cannot be compared")


def against(case, r, o, form, notes):
    kind = r["kind"]
    if kind == "number":
        if o.kind not in ("number", "huge", "long"):
            raise Wrong(f"kind: a number, where it should be {o.kind!r}")
        check_number(case, r, o, notes)
        if "huge" not in r:
            check_exact(case, r, form, notes)
    elif kind != o.kind:
        raise Wrong(f"kind: {kind!r}, where it should be {shown(o, case.digits)}")


def check_kind(case, r):
    """What can be said about its kind before anything is worked out."""
    if r["kind"] in UNREAD:
        if case.only not in (*UNREAD, NOT_PARDON):
            raise Wrong(f"reading: {r['kind']!r} for an entry that means something")
        if {r["entry"], r["link"]} != {case.text}:
            raise Wrong("reading: what is not understood comes back as it was typed")
    if case.only == NOT_PARDON and r["kind"] == "pardon" or case.only not in ("", NOT_PARDON, r["kind"]):
        raise Wrong(f"kind: {r['kind']!r}, where only {case.only!r} is right")
    if case.only:
        return
    if r["kind"] in NEVER:
        raise Wrong(f"kind: {r['kind']!r}, and no entry of this sort can have that")
    if r["kind"] in ("true", "false", "number") and (r["kind"] == "number") == (case.tree[0] == "rel"):
        raise Wrong(f"kind: {r['kind']!r} for " + ("a statement" if case.tree[0] == "rel" else "an entry that states nothing"))


def judge(case, r, truth):
    """The verdict on a reply (a dictionary), given what the references say."""
    verdict = judged(case, r, truth)
    if verdict.status == "wrong" and (
        verdict.what.startswith(OF_LARGE)
        and closed.large_shared(case.tree)
        and simple_to_dim_eyes(case, r)
        or verdict.what.startswith(OF_UNSEEN)
        and closed.large_shared_unseen(case.tree)
        and (r["kind"] != "cant" or reasons.large_primes_hide_it(case.tree))
    ):
        return Verdict("known", LARGE, verdict.notes)
    return verdict


def simple_to_dim_eyes(case, r):
    """Whether the form is as simple as it can be for one who does not see that two roots share a large prime."""
    with closed.dimly():
        return not closed.unsimplified(read_plain(r["exact"], "," if case.locale == "hu" else "."), case.tree)


def judged(case, r, truth):
    notes = []
    try:
        check_form(r, case.digits)
        if r["kind"] == "much" and deep(case.text, case.tree) and r["entry"] == r["link"] == case.text:
            return Verdict("ok" if case.only else "shrug", "much: nested deeply")
        check_kind(case, r)
        check_reading(case, r)
    except Wrong as why:
        return Verdict("wrong", str(why))
    if case.only:
        return Verdict("ok")
    if r["kind"] in case.never:
        return Verdict("wrong", f"made otherwise: {r['kind']!r} is ruled out by the making of the entry")
    if truth.outcome.kind in case.never or truth.outcome.kind in ("huge", "long") and "number" in case.never:
        return Verdict("quarrel", f"the references say {truth.outcome.kind!r}, which is ruled out by the making of the entry")
    if truth.quarrel:
        return Verdict("quarrel", truth.quarrel)
    o, form = truth.outcome, None
    if "exact" in r and o.kind in ("number", "unsure"):
        try:
            form = form_of(case, r)
        except Wrong as why:
            return Verdict("wrong", str(why))
    if r["kind"] == "much" and o.kind == "long":
        return Verdict("ok")
    if r["kind"] == "over":  # whether that is so is seen with a larger budget
        return Verdict("wrong", "refused: 'over' for a small sum") if easy(case.tree) else Verdict("shrug", "over")
    if r["kind"] in SHRUGS:
        why = reasons.reason(case.tree, r["kind"], o, case.digits)
        return (
            Verdict("shrug", f"{r['kind']}: {why}")
            if why
            else Verdict("wrong", f"refused: {r['kind']!r} without a reason, for {shown(o, case.digits)}")
        )
    if o.kind == "unsure" and form and form[1] == "proven" and (of_form := with_mpmath.answer(form[0], case.digits)).kind == "number":
        o = of_form
    try:
        if o.kind == "unsure":
            check_first_look(case, r)
            if r["kind"] == "number" and "huge" not in r:
                check_exact(case, r, form, notes)
            if {"true": "false", "false": "true"}.get(r["kind"]) in case.never:
                return Verdict("ok", "", ["known by its making alone"])
            return Verdict("unsure", truth.alone or "")
        against(case, r, o, form, notes)
    except Wrong as why:
        if str(why).startswith("unsure"):
            return Verdict("unsure", str(why).removeprefix("unsure: "))
        return Verdict("wrong", str(why), notes)
    if truth.alone:
        notes.append("checked by one reference only")
    return Verdict("ok", "", notes)


def judge_by_making(case, r):
    """The same without the references: only what the making of the entry tells."""
    try:
        check_form(r, case.digits)
        check_kind(case, r)
        check_reading(case, r)
    except Wrong as why:
        return Verdict("wrong", str(why))
    if r["kind"] in case.never:
        return Verdict("wrong", f"made otherwise: {r['kind']!r} is ruled out by the making of the entry")
    if r["kind"] in ("no", "notyet") and not {"number", "true", "false"} & set(case.never):  # nobody confirms that there is no answer
        return Verdict("shrug", f"{r['kind']}, of which the making tells nothing")
    return (
        Verdict("shrug", r["kind"])
        if r["kind"] in SHRUGS
        else Verdict("ok" if case.never else "unsure", "" if case.never else "not told by its making")
    )


def deep(text, tree):
    """Whether more brackets, functions, roots, powers, signs, products and sums stand around something in it than are always read."""
    level = most = 0
    for c in text:
        level += (c in "([{") - (c in ")]}")
        most = max(most, level)
    return most * 4 > DEEPEST if tree[0] == "later" else most + levels(tree) > DEEPEST


def levels(tree):
    """How much stands inside one another, where a sum or a product is one however long it is."""
    most, waiting = 0, [(tree, 0, None)]
    while waiting:
        t, level, chain = waiting.pop()
        sort = {"add": 1, "sub": 1, "mul": 2, "div": 2, "mod": 2}.get(t[0])
        level += bool(parts(t)) and (sort is None or sort != chain)
        most = max(most, level)
        waiting += [(x, level, sort if n == 0 else None) for n, x in enumerate(parts(t))]
    return most
