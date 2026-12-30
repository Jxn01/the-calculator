#!/usr/bin/env python3
"""Works out thousands of random operations of the number crate again, with Python's own integers and with GMP."""
import ast
import math
import os
import re
import subprocess
import sys
from collections import Counter
from fractions import Fraction
from pathlib import Path

import gmpy2

CACHE = Path(os.environ.get("CALC_CACHE") or Path.home() / ".cache" / "the-calculator")
CASES = CACHE / "num-cases.txt"


def trunc(a, b):
    quotient = abs(a) // abs(b) * (1 if (a < 0) == (b < 0) else -1)
    return quotient, a - quotient * b


def root(a, k):
    value, exact = gmpy2.iroot(gmpy2.mpz(a), k)
    return int(value), exact


def fraction(work):
    def check(*given):
        value = Fraction(work(*(Fraction(*x) if isinstance(x, tuple) else x for x in given)))
        return value.numerator, value.denominator
    return check


# Each operation in one or two ways that share no code with the crate or with each other.
WAYS = {
    "add": [int.__add__],
    "sub": [int.__sub__],
    "mul": [int.__mul__, lambda a, b: int(gmpy2.mul(a, b))],
    "square": [int.__mul__, lambda a, _: int(gmpy2.square(gmpy2.mpz(a)))],
    "gcd": [math.gcd, lambda a, b: int(gmpy2.gcd(a, b))],
    "shr": [int.__rshift__],
    "shl": [int.__lshift__],
    "trunc": [trunc, lambda a, b: tuple(map(int, gmpy2.t_divmod(a, b)))],
    "floor": [divmod, lambda a, b: tuple(map(int, gmpy2.f_divmod(a, b)))],
    "mod_pow": [pow, lambda a, e, m: int(gmpy2.powmod(a, e, m))],
    "root": [root],
    "pow": [pow, lambda a, e: int(gmpy2.mpz(a) ** e)],
    "factorial": [math.factorial, lambda n: int(gmpy2.fac(n))],
    "decimal": [str, lambda a: gmpy2.mpz(a).digits()],
    "rat_add": [fraction(lambda a, b: a + b)],
    "rat_sub": [fraction(lambda a, b: a - b)],
    "rat_mul": [fraction(lambda a, b: a * b)],
    "rat_div": [fraction(lambda a, b: a / b)],
    "rat_pow": [fraction(lambda a, e: a**e)],
    "rat_floor": [lambda a: math.floor(Fraction(*a))],
}


def main():
    sys.set_int_max_str_digits(0)
    CACHE.mkdir(parents=True, exist_ok=True)
    CASES.unlink(missing_ok=True)
    command = ["cargo", "test", "-q", "-p", "num", "--lib", "--", "--ignored", "--exact", "tests::cases::write_cases"]
    subprocess.run(command, cwd=Path(__file__).parent, env={**os.environ, "NUM_CASES": str(CASES)}, check=True,
                   stdout=subprocess.DEVNULL)
    counts, wrong = Counter(), []
    for line in CASES.read_text().splitlines():
        line = re.sub(r"Rat \{ num: (\S+), den: (\S+) \}", r"(\1, \2)", line)
        name, seed, given, got = ast.literal_eval(line.replace("true", "True").replace("false", "False"))
        counts[name] += 1
        wrong += [f"{name}, seed {seed}" for way in WAYS[name] if way(*given) != got]
    CASES.unlink()
    if missing := WAYS.keys() - counts.keys():
        sys.exit(f"no cases for {', '.join(sorted(missing))}")
    print("\n".join(wrong[:20]) or f"{counts.total()} operations agree with Python and GMP")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
