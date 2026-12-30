#!/usr/bin/env python3
"""Works out thousands of random expressions of real numbers again, with mpmath, and measures how far the crate's answers are off."""
import os
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

import mpmath
from mpmath import mp, mpf

CACHE = Path(os.environ.get("CALC_CACHE") or Path.home() / ".cache" / "the-calculator")
CASES = CACHE / "num-approximations.txt"
# Numbers of up to 2^1000 and differences down to 2^-300 lose digits on the way, and the longest answers have 4,000.
PRECISION = 9000

NAMES = {name: getattr(mpmath, name) for name in ("sin", "cos", "exp", "log", "atan")}
NAMES |= {"fraction": lambda num, den: mpf(num) / den, "root": lambda x, k: mpmath.root(x, k)}


def main():
    CACHE.mkdir(parents=True, exist_ok=True)
    CASES.unlink(missing_ok=True)
    command = ["cargo", "test", "-q", "-p", "num", "--lib", "--", "--ignored", "--exact",
               "tests::promise::write_approximations"]
    subprocess.run(command, cwd=Path(__file__).parent, env={**os.environ, "NUM_CASES": str(CASES)}, check=True,
                   stdout=subprocess.DEVNULL)
    mp.prec = PRECISION
    names = NAMES | {"pi": +mp.pi}
    furthest, count, wrong, last_seed, x = defaultdict(float), 0, [], None, []
    for line in CASES.read_text().splitlines():
        seed, step, bits, answer = line.split("\t")
        if seed != last_seed:
            last_seed, x = seed, []
        x.append(eval(step, {"x": x, **names}))
        off = abs(mpmath.ldexp(x[-1], int(bits)) - int(answer, 16))
        kind = re.sub(r"x?\[\d+\]|\(.*", "", step).strip()
        furthest[kind] = max(furthest[kind], float(off))
        count += 1
        if off > 1:
            wrong.append(f"seed {seed}, {step}, {bits} bits: {mpmath.nstr(off, 5)} units off")
    CASES.unlink()
    if count < 20_000:
        sys.exit(f"only {count} answers to check")
    print("\n".join(wrong[:20]) or f"{count} answers are at most 1 unit off")
    print("furthest off:", ", ".join(f"{kind} {off:.2f}" for kind, off in sorted(furthest.items())))
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
