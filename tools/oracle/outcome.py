"""What a reference says about an entry, and the reply that would say the same."""

from dataclasses import dataclass

CERTAIN = 6650  # bits, about 2,000 digits: two values that agree this far are called equal
BEHIND = 1000  # places behind the last one asked for: if these do not tell a value from a number that ends, it may be shown as that number, with more to come
WRITTEN_OUT = 1_000_000  # digits; whole numbers are written out so far and no further
COUNTED = 1000  # digits; the length of a longer one is due as long as it has no more itself
PLAIN = 12  # places after the mark within which a first digit keeps the plain notation

NOT_COUNTED = "its length itself has more than a thousand digits"
MAYBE_WHOLE = "too many digits, and not known whether it is whole"


@dataclass
class Outcome:
    kind: str  # a kind of docs/reply.md, "huge", "long" (too many digits, and not whole; or MAYBE_WHOLE) or "unsure"
    sign: int = 0
    cut: int = 0  # the digits as one whole number: |value| × 10^(digits − e), cut
    ends: bool = False  # nothing is lost by the cut
    e: int = 0
    rational: bool = False  # worked out with fractions alone
    last: str = None
    count: str = None
    first: str = None
    why: str = None


def reply(outcome, digits):
    """The reply in the format of docs/reply.md, without `entry` and `link`."""
    o = outcome
    if o.kind == "huge":
        huge = {"last": o.last, **({"count": o.count} if o.count else {}), **({"first": o.first} if o.first else {})}
        return {"kind": "number", "sign": "−" if o.sign < 0 else "", "huge": huge}
    if o.kind == "long":
        return {"kind": "much"}
    if o.kind != "number":
        return {"kind": o.kind}
    text = str(o.cut).rjust(digits + 1, "0")
    whole, rest = text[: len(text) - digits], text[len(text) - digits :]
    out = {"kind": "number", "sign": "−" if o.sign < 0 else "", "int": whole, "frac": rest.rstrip("0") if o.ends else rest, "more": not o.ends}
    if o.e:
        out["e"] = o.e
    return out
