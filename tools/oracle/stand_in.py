#!/usr/bin/env python3
"""A calculator that answers with PARI's digits, or with mpmath's where PARI has none, to try the referee out. It reads clean notation only."""

import argparse
import json
import sys

import closed
import reasons
import with_mpmath
from outcome import WRITTEN_OUT, reply
from trees import Unreadable, plain, read_plain
from with_pari import Pari


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("locale", nargs="?", default="en")
    parser.add_argument("digits", nargs="?", type=int, default=50)
    parser.add_argument("budget", nargs="?")
    given = parser.parse_args()
    sys.set_int_max_str_digits(0)
    mark = "," if given.locale == "hu" else "."
    pari = Pari()
    for line in sys.stdin:
        line = line.rstrip("\n")
        try:
            tree = read_plain(line, mark)
        except Unreadable:
            out = {"kind": "notyet", "entry": line, "link": line}  # a word of a later stage
        else:
            out = reply(pari.answer(tree, given.digits), given.digits)
            ends = out.get("huge")
            if ends and ("first" not in ends or int(ends["count"]) <= WRITTEN_OUT):  # where PARI stops, or what can be written out
                out = reply(with_mpmath.answer(tree, given.digits), given.digits)
            if out["kind"] == "unsure":
                out = reply(with_mpmath.answer(tree, given.digits), given.digits)
            if out["kind"] == "unsure":
                out = {"kind": "much" if reasons.longest(tree) > WRITTEN_OUT else "cant"}
            if len(whole := out.get("int", "")) > WRITTEN_OUT and not out["more"] and not out["frac"]:
                out = {"kind": "number", "sign": out["sign"], "huge": {"count": str(len(whole)), "first": whole[:20], "last": whole[-20:]}}
            if out.get("more") and (form := closed.due(tree)[0]):
                out["exact"] = plain(form, mark)
            out |= {"entry": plain(tree, mark), "link": plain(tree)}
        print(json.dumps(out, ensure_ascii=False), flush=True)
    pari.close()


if __name__ == "__main__":
    main()
