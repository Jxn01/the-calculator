"""What an entry is worth, by PARI: pari.gp does the work, this hands it the entries and reads what it says."""

import os
import select
import subprocess
import time
from pathlib import Path

from outcome import MAYBE_WHOLE, Outcome
from trees import RELATIONS

HERE = Path(__file__).parent
CHAINS = {"add": "add", "sub": "sub", "mul": "mul", "div": "div", "mod": "xmod"}
KINDS = {"no": "no", "ny": "notyet", "true": "true", "false": "false", "long": "long", "maybe": "long"}


def source(tree, depth=0):
    """The tree as calls to pari.gp. A long chain becomes steps, as a parser has only so much room for brackets."""
    match tree:
        case ("num", digits, scale):
            return f"({digits}/10^{scale})" if scale else digits
        case ("pi",):
            return "pi()"
        case ("e",):
            return "xexp(1)"
        case ("var" | "later", _):
            return '"ny"'
        case ("own", x):
            return source(x, depth + 1)
        case ("neg" | "fact" | "pct" | "deg", x):
            return f"{tree[0]}({source(x, depth + 1)})"
        case ("rel", sign, a, b):
            return f"rel({RELATIONS.index(sign) + 1},{source(a, depth + 1)},{source(b, depth + 1)})"
        case ("call", "sqrt", x):
            return f"xroot(2,{source(x, depth + 1)})"
        case ("call", "log", x):
            return f"xlog(10,{source(x, depth + 1)})"
        case ("call", name, *args):
            return f"x{name}({','.join(source(a, depth + 1) for a in args)})"
        case ("pow", a, b):
            return f"xpow({source(a, depth + 1)},{source(b, depth + 1)})"
    chain = []
    while tree[0] in CHAINS:
        op, right = CHAINS[tree[0]], tree[2]
        if right[0] == "pct" and op in ("add", "sub"):
            op, right = {"add": "more", "sub": "less"}[op], right[1]
        chain.append((op, right))
        tree = tree[1]
    if len(chain) <= 8:
        text = source(tree, depth + 1)
        for op, right in reversed(chain):
            text = f"{op}({text},{source(right, depth + 1)})"
        return text
    name = f"t{depth}"
    steps = [f"{name}={source(tree, depth + 1)}"] + [f"{name}={op}({name},{source(right, depth + 1)})" for op, right in reversed(chain)]
    return f"if(1,{';'.join(steps)};{name})"


def outcome(fields):
    kind = fields[0]
    if kind == "number":
        _, sign, ends, e, cut = fields
        return Outcome("number", int(sign), int(cut), ends == "1", int(e))
    if kind == "huge":
        _, sign, last, count, first = fields
        return Outcome("huge", int(sign), last=last.zfill(20), count=count or None, first=first or None)
    if kind in KINDS:
        return Outcome(KINDS[kind], why=MAYBE_WHOLE if kind == "maybe" else None)
    return Outcome("unsure", why="PARI: " + " ".join(fields[1:] or ["not settled"]))


class Pari:
    """One running gp, started again when it dies."""

    def __init__(self):
        self.gp = None

    def start(self):
        self.gp = subprocess.Popen(
            ["gp", "-q", "-f", "-s", "64M", str(HERE / "pari.gp")], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, bufsize=0
        )
        os.set_blocking(self.gp.stdout.fileno(), False)
        self.left = b""

    def close(self):
        if self.gp:
            self.gp.kill()
            self.gp.wait()
            self.gp.stdin.close()
            self.gp.stdout.close()
            self.gp = None

    def line(self, deadline):
        while b"\n" not in self.left:
            if not select.select([self.gp.stdout], [], [], max(0, deadline - time.monotonic()))[0]:
                return None
            data = os.read(self.gp.stdout.fileno(), 1 << 20)
            if not data:
                return None
            self.left += data
        line, _, self.left = self.left.partition(b"\n")
        return line.decode()

    def answer(self, tree, digits):
        if self.gp is None:
            self.start()
        self.gp.stdin.write(f'Q(1,{digits},()->{source(tree)})\nprint("end")\n'.encode())
        said = []
        deadline = time.monotonic() + 30
        while (line := self.line(deadline)) != "end":
            if line is None:
                self.close()
                break
            said.append(line)
        if said and said[-1].startswith("1|"):
            return outcome(said[-1].split("|")[1:])
        return Outcome("unsure", why="PARI: " + (" ".join(said)[:200] or "no answer"))
