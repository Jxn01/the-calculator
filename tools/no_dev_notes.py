#!/usr/bin/env python3
"""Public code carries no development notes: no dated decisions, no attributions, no references to private plans.

Checks every tracked or new file and the newest commit message. The patterns prove themselves on a sample first.
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PATTERNS = {
    "alarm emoji": (re.compile("\U0001F6A8"), "\U0001F6A8 never do this"),
    "a dated note": (re.compile(r"(?<![\w.-])20\d\d-(?:0[1-9]|1[0-2])-[0-3]\d(?![\dT:])"), "found 2031-10-11 on the box"),
    "an attribution": (re.compile(r"\bthe " + r"owner\b|\bowner's\b", re.I), "chosen by the " + "owner"),
    "a private reference": (re.compile(r"\bKB\b(?=\s+\d\d-)|super" + r"powers|\bthe plan\b|\bTask \d+\b"), "see Task " + "4"),
}


def git(*args):
    return subprocess.run(["git", "-C", str(ROOT), *args], capture_output=True, encoding="utf-8", check=True).stdout


def hits(where, text):
    return [f"{where}:{text.count(chr(10), 0, m.start()) + 1}: {name}: {m.group(0)!r}"
            for name, (rx, _) in PATTERNS.items() for m in rx.finditer(text)]


def main():
    for name, (rx, sample) in PATTERNS.items():
        if not rx.search(sample):
            sys.exit(f"the pattern for {name} does not catch its own sample")
    bad = []
    for path in sorted(set(git("ls-files", "-co", "--exclude-standard").splitlines())):
        data = (ROOT / path).read_bytes() if (ROOT / path).is_file() else b""
        if path != Path(__file__).relative_to(ROOT).as_posix() and b"\0" not in data[:4096]:
            bad += hits(path, data.decode("utf-8", errors="ignore"))
    if subprocess.run(["git", "-C", str(ROOT), "rev-parse", "-q", "--verify", "HEAD"], capture_output=True).returncode == 0:
        for commit in git("log", "-1", "--format=%h%x00%B%x01").split("\x01"):
            sha, _, message = commit.strip().partition("\0")
            bad += hits(f"commit {sha}", message)
    print("\n".join(bad) or "no development notes")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
