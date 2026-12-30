"""Makes a failing entry shorter for as long as it fails in the same way."""

import dataclasses
import time

from trees import num, parts, plain, settled, size, with_parts

SECONDS = 15


def simpler(tree):
    """Trees with one thing in them made simpler."""
    if tree[0] == "num":
        digits, scale = tree[1], tree[2]
        for keep in {1, 2, len(digits) // 2, len(digits) - 1}:
            if 0 < keep < len(digits):
                yield ("num", digits[:keep].lstrip("0") or "0", max(0, scale - (len(digits) - keep)))
                yield ("num", digits[-keep:].lstrip("0") or "0", min(scale, keep))
        if scale:
            yield ("num", digits, 0)
        for n in (1, 2, 3):
            if len(digits) > 1 or int(digits) > n:
                yield num(n)
        return
    if tree[0] != "rel":
        yield from parts(tree)
        for n in (1, 2):
            yield num(n)
    children = parts(tree)
    for at, child in enumerate(children):
        for new in simpler(child):
            yield with_parts(tree, children[:at] + [new] + children[at + 1 :])


def shrink(case, fails):
    """`fails(cases)` tells for each of several cases whether it still fails."""
    end = time.monotonic() + SECONDS
    mark = "," if case.locale == "hu" else "."
    clean = dataclasses.replace(case, text=plain(case.tree, mark))
    if not fails([clean])[0]:
        return case  # it takes this very spelling
    case = clean
    for digits in (5, 12, 30):
        if digits < case.digits and time.monotonic() < end:
            fewer = dataclasses.replace(case, digits=digits)
            if fails([fewer])[0]:
                case = fewer
                break
    while time.monotonic() < end:
        now = size(case.tree)
        found = sorted({t for t in map(settled, simpler(case.tree)) if size(t) < now}, key=size)
        for at in range(0, len(found), 40):
            tries = [dataclasses.replace(case, tree=t, text=plain(t, mark), never=frozenset()) for t in found[at : at + 40]]
            failing = [c for c, bad in zip(tries, fails(tries)) if bad]
            if failing:
                case = failing[0]
                break
            if time.monotonic() > end:
                return case
        else:
            return case
    return case
