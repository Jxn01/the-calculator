#!/usr/bin/env python3
"""Times the number crate at 10^2, 10^3, ... digits, natively and as WebAssembly in node, and keeps the times in a table.

    tools/speed.py                                  every operation, up to 10^7 digits or two seconds
    tools/speed.py mul square --only wasm --digits 20000 30000
"""
import argparse
import os
import subprocess
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CACHE = Path(os.environ.get("CALC_CACHE") or Path.home() / ".cache" / "the-calculator")
OPERATIONS = ["mul", "square", "div", "to_decimal", "parse", "root", "gcd", "pi"]
FEATURES = ["--enable-simd", "--enable-bulk-memory", "--enable-sign-ext", "--enable-nontrapping-float-to-int"]


def build():
    """The command that runs crates/num/examples/bench.rs, for each target."""
    target = Path(os.environ.get("CARGO_TARGET_DIR") or CACHE / "targets" / str(ROOT).replace("/", "_"))
    env = {**os.environ, "CARGO_TARGET_DIR": str(target)}
    wasm = target / "wasm32-unknown-unknown" / "release" / "examples"
    for more in [], ["--target", "wasm32-unknown-unknown"]:
        subprocess.run(["cargo", "build", "-q", "--release", "-p", "num", "--example", "bench", *more], cwd=ROOT, env=env, check=True)
    subprocess.run(["wasm-opt", "-O4", *FEATURES, "-o", wasm / "bench.opt.wasm", wasm / "bench.wasm"], check=True)
    return {
        "native": [target / "release" / "examples" / "bench"],
        "wasm": ["node", ROOT / "tools" / "bench.mjs", wasm / "bench.opt.wasm"],
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("operations", nargs="*", default=OPERATIONS)
    parser.add_argument("--only", choices=["native", "wasm"])
    parser.add_argument("--digits", nargs="+", type=int, default=[10**k for k in range(2, 8)])
    parser.add_argument("--limit", type=float, default=2, help="seconds; no larger sizes after an operation that takes longer")
    given = parser.parse_args()
    commit = subprocess.run(["git", "describe", "--always", "--dirty"], cwd=ROOT, capture_output=True, text=True, check=True).stdout.strip()
    commands = build()
    table = CACHE / "speed.tsv"
    CACHE.mkdir(parents=True, exist_ok=True)
    with table.open("a") as out:
        if out.tell() == 0:
            print("when", "commit", "target", "operation", "digits", "ns", "fuel", sep="\t", file=out)
        print(f"{'':8}{'':12}{'digits':>10}{'µs':>14}{'ns per unit':>13}")
        for target, command in commands.items():
            for operation in given.operations if given.only in (None, target) else []:
                for digits in given.digits:
                    line = subprocess.run([*command, "time", operation, str(digits)], capture_output=True, text=True, check=True)
                    nanoseconds, fuel = map(float, line.stdout.split())
                    when = time.strftime("%Y-%m-%dT%H:%M:%S")
                    print(when, commit, target, operation, digits, round(nanoseconds), int(fuel), sep="\t", file=out, flush=True)
                    print(f"{target:8}{operation:12}{digits:10}{nanoseconds / 1000:14.2f}{nanoseconds / fuel:13.2f}", flush=True)
                    if nanoseconds > given.limit * 1e9:
                        break


if __name__ == "__main__":
    main()
