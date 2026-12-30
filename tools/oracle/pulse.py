"""Whether a reference is there at all: a few entries whose answers are known beforehand, each needing another part of it."""

from outcome import reply
from trees import read_plain

LONG = {"count": "369693100", "first": "42812477317574704803", "last": "99359681422627177289"}


def number(whole, frac, sign=""):
    return {"kind": "number", "sign": sign, "int": whole, "frac": frac, "more": True}


KNOWN = [
    ("2 ÷ 3", 5, number("0", "66666")),
    ("sin(10^22)", 20, number("0", "85220084976718880177", "−")),
    ("e^(π × √163)", 30, number("262537412640768743", "999999999999250072597198185688")),
    ("1 ÷ 0", 5, {"kind": "no"}),
    ("√(−1)", 5, {"kind": "notyet"}),
    ("√2 × √3 = √6", 5, {"kind": "true"}),
    ("√2 + √3 = √9.8989794855663", 5, {"kind": "false"}),
    ("9^(9^9)", 5, {"kind": "number", "sign": "", "huge": LONG}),
]


def missing(answer):
    """What of all this a reference does not know; `answer(tree, digits)` gives its outcome."""
    out = []
    for text, digits, right in KNOWN:
        try:
            said = reply(answer(read_plain(text), digits), digits)
        except Exception as why:
            said = repr(why)
        if said != right:
            out.append(f"{text}: {said}"[:200])
    return out
