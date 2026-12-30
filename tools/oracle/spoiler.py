#!/usr/bin/env python3
"""Passes everything on to another calculator and makes one reply in so many wrong. The referee has to notice each time.

spoiler.py 1000 calc-cli ...

Which ones is told by the entry alone: every batch is a new process, and an entry that is asked again has to be wrong again.
"""

import json
import subprocess
import sys
import zlib

OTHER = {"true": "false", "false": "true", "no": "notyet", "notyet": "no"}


def chosen(entry, every):
    return zlib.crc32(entry.encode()) % every == 0


def spoiled(reply):
    """One digit or the kind is another; a refusal stays, as it claims nothing."""
    if reply["kind"] != "number":
        return {**reply, "kind": OTHER.get(reply["kind"], reply["kind"])}
    if "huge" in reply:
        return {**reply, "huge": {**reply["huge"], "last": other(reply["huge"]["last"])}}
    name = "frac" if reply["frac"] else "int"
    return {**reply, name: other(reply[name])}


def other(digits):
    return digits[:-1] + ("8" if digits[-1] == "9" else str(int(digits[-1]) + 1))


def main():
    every, command = int(sys.argv[1]), sys.argv[2:]
    process = subprocess.Popen(command, stdin=sys.stdin, stdout=subprocess.PIPE)
    for line in process.stdout:
        reply = json.loads(line)
        print(json.dumps(spoiled(reply) if chosen(reply["entry"], every) else reply, ensure_ascii=False), flush=True)
    sys.exit(process.wait())


if __name__ == "__main__":
    main()
