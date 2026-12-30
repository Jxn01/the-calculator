#!/usr/bin/env python3
"""A calculator with one answer to everything, to try the referee out: one_answer.py KIND. It reads clean notation only."""

import json
import sys

from trees import plain, read_plain

for line in sys.stdin:
    kind, locale = sys.argv[1:3]
    said = line.rstrip("\n")
    link = plain(read_plain(said, "," if locale == "hu" else "."))
    value = {"sign": "", "int": "1", "frac": "", "more": False} if kind == "number" else {}
    print(json.dumps({"kind": kind, "entry": said, "link": link, **value}, ensure_ascii=False), flush=True)
