#!/usr/bin/env python3
"""Works out products, quotients and decimal digits of very large numbers again with GMP, and the digits of π with MPFR. The same numbers go to the native build and
to the WebAssembly one, whose vector instructions the crate's own tests cannot reach.

    crates/num/tests/large_against_gmp.py [--digits 1000000 10000000] [--only wasm] [--seed 1]
"""
import argparse
import random
import subprocess
import sys
from pathlib import Path

import gmpy2

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "tools"))
import speed

mpz = gmpy2.mpz
# How much longer the first number of a pair is.
RATIOS = [1, 1, 2, 10, 1000]


def blocks(source, bits):
    """Runs of zeros and of ones, whole limbs and parts of limbs long."""
    value, length = mpz(1), 1
    while length < bits:
        run = min(source.choice([1, 31, 32, 33, 320, bits // 7 + 1]), bits - length)
        value = (value << run) + (source.getrandbits(1) * ((mpz(1) << run) - 1))
        length += run
    return value


SHAPES = {
    "random": lambda source, bits: mpz(source.getrandbits(bits)) | mpz(1) << (bits - 1),
    "ones": lambda source, bits: (mpz(1) << bits) - 1,
    "power": lambda source, bits: mpz(1) << (bits - 1),
    "blocks": blocks,
    "nines": lambda source, bits: mpz(10) ** int(bits * 0.30102) - 1,
}


def pairs(source, digits):
    """Pairs of numbers, the longer one first and of about so many digits."""
    bits = int(digits * 3.3219281)
    for shape, make in SHAPES.items():
        yield f"{shape}, square", make(source, bits), None
        for ratio in RATIOS:
            other = source.choice(list(SHAPES))
            short = max(8, bits // ratio - source.randrange(20))
            yield f"{shape} by {other}, {ratio}:1", make(source, bits), SHAPES[other](source, short)


def questions(source, digits):
    """Names, lines for the bench, and the answers."""
    def text(value):
        return "0x" + value.digits(16)

    for name, a, b in pairs(source, digits):
        if b is None:
            yield f"square, {name}", f"square {a.digits(16)}", text(a * a)
            yield f"digits, {name}", f"to_decimal {a.digits(16)}", a.digits()
            yield f"value, {name}", f"parse {a.digits(16)}", text(a)
            continue
        yield f"product, {name}", f"mul {a.digits(16)} {b.digits(16)}", text(a * b)
        # The first number as the dividend, and a multiple of the second one, exact or one less.
        for dividend in (a, a // b * b, abs(a // b * b - 1)):
            quotient, rest = gmpy2.f_divmod(dividend, b)
            yield f"quotient, {name}", f"div {dividend.digits(16)} {b.digits(16)}", f"{text(quotient)} {text(rest)}"


def pi(digits):
    with gmpy2.context(precision=int(digits * 3.3219281) + 100):
        return str(gmpy2.mpz(gmpy2.floor(gmpy2.const_pi() * mpz(10) ** digits)))


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--digits", nargs="+", type=int, default=[10**6, 10**7])
    parser.add_argument("--only", choices=["native", "wasm"])
    parser.add_argument("--seed", type=int, default=1)
    given = parser.parse_args()
    commands = {target: command for target, command in speed.build().items() if given.only in (None, target)}
    wrong = 0
    for digits in given.digits:
        asked = [("pi", f"pi {digits:x}", pi(digits)), *questions(random.Random(given.seed), digits)]
        # Some hundred million digits at a time.
        size = max(1, 10**8 // digits)
        for target, command in commands.items():
            for part in (asked[i : i + size] for i in range(0, len(asked), size)):
                lines = "\n".join(line for _, line, _ in part)
                # Wrong products can keep a division from ever ending.
                run = subprocess.run([*command, "answer"], input=lines, capture_output=True, text=True, check=True, timeout=600)
                answers = run.stdout.split("\n")
                assert len(answers) == len(part) + 1
                for (name, _, right), answer in zip(part, answers):
                    if answer != right:
                        wrong += 1
                        print(f"wrong: {target}, {digits} digits, {name}")
            print(f"{target}: {len(asked)} answers of {digits} digits compared", flush=True)
    sys.exit(wrong > 0)


if __name__ == "__main__":
    main()
