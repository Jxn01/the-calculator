"""An entry written the way people write it: products without a sign, brackets left out where precedence allows, words of both languages.

What is written must mean the tree it came from by the rules the reader documents, so every freedom taken here tests one of those rules.
"""

from trees import CIRCULAR, number, walk

WORDS = {
    "sqrt": ["sqrt", "gyök", "gyok", "négyzetgyök"],
    "root": ["root", "gyök"],
    "abs": ["abs"],
    "exp": ["exp"],
    "ln": ["ln", "LN"],
    "log": ["log", "lg", "Log"],
    "sin": ["sin", "sin", "Sin"],
    "cos": ["cos", "cos", "COS"],
    "tan": ["tan", "tg"],
    "cot": ["cot", "ctg", "cotg"],
    "sec": ["sec"],
    "csc": ["csc", "cosec"],
    "asin": ["asin", "arcsin"],
    "acos": ["acos", "arccos"],
    "atan": ["atan", "arctan", "arctg"],
    "sinh": ["sinh", "sh"],
    "cosh": ["cosh", "ch"],
    "tanh": ["tanh", "th"],
    "asinh": ["asinh", "arsinh", "arsh"],
    "acosh": ["acosh", "arcosh", "arch"],
    "atanh": ["atanh", "artanh", "arth"],
}
RAISED = str.maketrans("0123456789-", "⁰¹²³⁴⁵⁶⁷⁸⁹⁻")
LOWERED = str.maketrans("0123456789", "₀₁₂₃₄₅₆₇₈₉")
SPELLED = {"≠": ["≠", "<>"], "≤": ["≤", "<="], "≥": ["≥", ">="], "=": ["="], "<": ["<"], ">": [">"]}
SPACES = [" ", " ", " ", "\u00a0", "\u202f", "\u2009"]
RELATION, SUM, PRODUCT, MINUS, POWER, SIGNED, WHOLE = range(7)


ROOTS = ("sqrt", "cbrt", "gyök", "gyok", "négyzetgyök", "köbgyök")


def starts_with_percent(tree):
    """Whether a percentage stands directly after the sign at the start."""
    tree = tree[1] if tree[0] == "neg" else tree
    while tree[0] in ("mul", "div", "mod"):
        tree = tree[1]
        tree = tree[1] if tree[0] == "neg" else tree
    return tree[0] == "pct"


def front(tree):
    """What is written first."""
    while tree[0] in ("mul", "div", "mod", "pow", "fact", "pct", "deg"):
        tree = tree[1]
    return tree


class Text(str):
    """What is written, how firmly it holds together, and whether it ends in a function without brackets, which would swallow what follows."""

    level: int
    open_end: bool
    angle: bool  # the open end is an angle that ends in π, so that a division would join it


def made(text, level, open_end=False, angle=False):
    out = Text(text)
    out.level, out.open_end, out.angle = level, open_end, angle
    return out


class Writer:
    """`wild` from 0 to 1: how often the less usual way is taken."""

    def __init__(self, rng, locale, wild, letters=()):
        self.rng, self.locale, self.wild = rng, locale, wild
        self.x_is_a_letter = "x" in letters
        self.arguments = 0  # inside a function with two arguments, where a comma may separate

    def often(self, p):
        return self.rng.random() < p * self.wild

    def pick(self, *options):
        return self.rng.choice(options)

    def space(self):
        return self.pick(*SPACES, "", "", "") if self.wild else " "

    # Numbers

    def number(self, digits, scale):
        text = number(digits, scale)
        whole, _, rest = text.partition(".")
        mark = "."
        if self.locale == "hu" and rest and (self.arguments == 0 and self.rng.random() < 0.6):
            mark = ","
        elif self.locale == "en" and rest and self.arguments == 0 and self.often(0.1) and (len(rest) != 3 or whole == "0" or len(whole) > 3):
            mark = ","  # a comma that groups nothing is the decimal mark
        if len(whole) > 3 and self.often(0.3):
            groups = []
            for at in range(len(whole), 0, -3):
                groups.insert(0, whole[max(0, at - 3) : at])
            separator = self.pick(" ", "\u00a0", "\u202f")
            if self.arguments == 0:
                if rest:
                    separator = self.pick(separator, "." if mark == "," else ",")
                elif self.locale == "en" or len(groups) > 2:
                    separator = self.pick(separator, ",")
                if len(groups) > 2 and not rest:
                    separator = self.pick(separator, ".")
            whole = separator.join(groups)
        if whole == "0" and rest and mark == "." and self.often(0.2):
            whole = ""
        text = whole + (mark + rest if rest else "")
        if self.often(0.03):
            text = "".join(chr(ord(c) + 0xFEE0) if c.isdigit() else c for c in text)
        return made(text, WHOLE)

    # Brackets

    def bracket(self, tree):
        """In brackets, outside of any list of arguments. What is written already is only wrapped, or the work would double at every level."""
        inside = tree if isinstance(tree, Text) else self.outside(tree)
        opened, closed = ("()", "[]", "{}")[self.pick(0, 0, 0, 1, 2) if self.wild else 0]
        gap = self.pick("", "", " ") if self.wild else ""
        return made(opened + gap + inside + gap + closed, WHOLE)

    def least(self, tree, level):
        """The tree so that it holds at least so firmly, in brackets if it must, or now and then because one may."""
        if tree[0] != "num" and self.often(0.08):
            return self.bracket(tree)
        text = self.write(tree)
        return text if text.level >= level else self.bracket(text)

    # Functions

    def called(self, name, args):
        if name == "abs":
            if not any(t[0] == "call" and t[1] == "abs" for t in walk(args[0])) and self.rng.random() < 0.6:
                return made("|" + self.outside(args[0]) + "|", WHOLE)
        if name == "sqrt" and self.rng.random() < 0.75:
            return self.radical("√", args[0])
        if name == "root" and args[0] in (("num", "3", 0), ("num", "4", 0)) and self.rng.random() < 0.6:
            if args[0][1] == "3" and self.often(0.4):
                return made(self.pick("cbrt", "köbgyök") + self.bracket(args[1]), WHOLE)
            return self.radical("∛" if args[0][1] == "3" else "∜", args[1])
        word = self.pick(*WORDS[name]) if self.wild else WORDS[name][0]
        if name == "log" and len(args) == 2 and args[0][0] == "num" and self.often(0.7) and args[0] != ("num", "1", 0):
            if args[0][2] == 0 and self.often(0.5):
                base = args[0][1].translate(LOWERED)
            else:
                base = self.pick("_", "") + number(args[0][1], args[0][2])
            return self.applied("log" + base, args[1], base=True)
        if len(args) == 2:
            before, self.arguments = self.arguments, 1
            a, b = (self.write(t) for t in args)
            self.arguments = before
            if name == "log":
                word = "log"
            return made(f"{word}({a}{self.pick(';', '; ', '; ', ', ') if self.wild else '; '}{b})", WHOLE)
        return self.applied(word, args[0], circular=name in CIRCULAR, root=name == "sqrt")

    def outside(self, tree):
        before, self.arguments = self.arguments, 0
        text = self.write(tree)
        self.arguments = before
        return text

    def radical(self, sign, x):
        """A root sign takes one factor: a number, a letter, a power of one, another root."""
        if x[0] in ("num", "pi", "e") or x[0] == "call" and x[1] in ("sqrt", "abs") and self.often(0.6):
            text = self.write(x)
            if not text.open_end:
                return made(sign + text, SIGNED)
        if x[0] == "pow" and x[1][0] in ("num", "pi", "e") and x[2][0] == "num" and x[2][2] == 0 and self.often(0.5):
            return made(sign + self.write(x[1]) + x[2][1].translate(RAISED), SIGNED)
        return made(sign + self.bracket(x), SIGNED)

    def factors(self, x):
        """A product without a written sign and without a function, as may follow a function's name. `None` when it is not one."""
        first, x = ("−" if x[0] == "neg" else ""), (x[1] if x[0] == "neg" else x)
        chain = []
        while x[0] == "mul":
            chain.append(x[2])
            x = x[1]
        chain.append(x)
        chain.reverse()
        if not all(
            t[0] in ("num", "pi", "e") or t[0] == "pow" and t[1][0] in ("num", "pi", "e") and t[2][0] == "num" and t[2][2] == 0 for t in chain
        ):
            return None
        if any(t[0] == "num" or t[0] == "pow" and t[1][0] == "num" for t in chain[1:]) or first and len(chain) > 1:
            return None
        texts = [self.write(t) if t[0] != "pow" else self.write(t[1]) + t[2][1].translate(RAISED) for t in chain]
        return first + " ".join(texts), chain[-1] == ("pi",)

    def applied(self, word, x, circular=False, base=False, root=False):
        if not root and self.often(0.5):
            if x[0] == "div" and circular and x[2][0] == "num":  # sin π/6
                top = self.factors(x[1])
                if top and top[1]:
                    return made(f"{word} {top[0]}{self.pick('/', ' / ', '÷')}{self.number(x[2][1], x[2][2])}", WHOLE, open_end=True)
            found = self.factors(x)
            if found and not (base and x[0] == "neg"):  # log2 −1 is log(2) − 1
                text, angle = found
                return made(f"{word} {text}", WHOLE, open_end=True, angle=angle and circular)
        gap = " " if self.often(0.1) and not base else ""
        if word.lower() in ("log", "gyök", "gyok"):  # these may have two arguments, so a comma may separate
            before, self.arguments = self.arguments, 1
            inside = self.write(x)
            self.arguments = before
            return made(word + gap + self.bracket(inside), WHOLE)
        return made(word + gap + self.bracket(x), WHOLE)

    # The tree

    def write(self, tree):
        match tree:
            case ("num", digits, scale):
                return self.number(digits, scale)
            case ("pi",):
                return made("π" if not self.often(0.3) else "pi", WHOLE)
            case ("e",):
                return made("e", WHOLE)
            case ("var" | "later", text):
                return made(text, WHOLE, open_end=tree[0] == "later")
            case ("neg", x):
                text = self.least(x, POWER)
                return made(self.minus() + text, MINUS, text.open_end, text.angle)
            case ("fact" | "pct" | "deg", x):
                text = self.least(x, WHOLE)
                if text.open_end or x[0] == "call" and text[-1] not in ")]}":
                    text = self.bracket(text)
                return made(text + {"fact": "!", "pct": "%", "deg": self.pick("°", "°", "º") if self.wild else "°"}[tree[0]], SIGNED)
            case ("own", x):
                return self.bracket(x)
            case ("rel", sign, a, b):
                gap = self.space()
                left = self.write(a)
                if left[-1] in "!" and sign == "=":
                    gap = " "
                return made(left + gap + (self.pick(*SPELLED[sign]) if self.wild else sign) + gap + self.write(b), RELATION)
            case ("call", name, *args):
                return self.called(name, args)
            case ("pow", a, b):
                return self.power(a, b)
            case ("add" | "sub", a, b):
                return self.sum(tree[0], a, b)
        return self.product(tree[0], tree[1], tree[2])

    def minus(self):
        return self.pick("−", "-", "−", "–") if self.wild else "−"

    def power(self, a, b):
        if a[0] == "call" and a[1] in CIRCULAR + ["sinh", "cosh", "tanh"] and b[0] == "num" and b[2] == 0 and self.often(0.6):  # sin² x
            word = self.pick(*WORDS[a[1]])
            return self.applied(word + (b[1].translate(RAISED) if self.often(0.6) else "^" + b[1]), a[2], circular=a[1] in CIRCULAR)
        base = self.least(a, WHOLE)
        if base.open_end:
            base = self.bracket(base)
        exponent, sign = (b[1], "-") if b[0] == "neg" else (b, "")
        if exponent[0] == "num" and exponent[2] == 0 and self.often(0.5):
            return made(base + (sign + exponent[1]).translate(RAISED), POWER)
        hat = self.pick("^", "^", "**") if self.wild else "^"
        # from right to left, and a minus may follow directly
        if exponent[0] == "pow" and self.often(0.7) or exponent[0] in ("num", "pi", "e"):
            text = self.write(exponent)
            if not (sign and text.level < POWER):
                return made(base + hat + (self.minus() if sign else "") + text, POWER, text.open_end, text.angle)
        text = self.least(b, SIGNED)
        if text.open_end:
            text = self.bracket(text)
        return made(base + hat + text, POWER)

    def sum(self, op, a, b):
        left = self.least(a, SUM)
        if left[-1] == "%" and self.arguments:
            left = self.bracket(left)
        if b[0] == "pct" and b[1][0] == "neg" and b[1][1][0] == "num" and self.often(0.6):  # this sign belongs to the percentage
            right = made(self.minus() + self.write(("pct", b[1][1])), SIGNED)
            return made(left + (gap := self.space() or " ") + ("+" if op == "add" else self.minus()) + gap + right, SUM)
        if b[0] == "neg" and b[1][0] == "pct" and self.often(0.4):  # a sign before brackets
            right = made(self.minus() + self.bracket(b[1]), MINUS)
            return made(left + (gap := self.space() or " ") + ("+" if op == "add" else self.minus()) + gap + right, SUM)
        right = self.write(b)
        if right.level == SUM or right.level == RELATION:
            right = self.bracket(right)
        elif right[0] in "-−–" and (starts_with_percent(b) or not self.often(0.5)):  # 2 − −3 may be written, but seldom is
            right = self.bracket(right)
        elif b[0] != "pct" and self.often(0.05):
            right = self.bracket(right)
        gap = self.space()
        sign = "+" if op == "add" else self.minus()
        if left[-1:] in ("e", "E") or left[-1] == "%":
            gap = gap or " "  # 2e+3 would be two thousand
        return made(left + gap + sign + gap + right, SUM, right.open_end, right.angle)

    def product(self, op, a, b):
        left = self.least(a, PRODUCT)
        right = self.write(b)
        if right.level < MINUS or right.level == MINUS and not self.often(0.3):
            right = self.bracket(right)
        if op == "div" and left.angle:
            left = self.bracket(left)
        space = self.space()
        if op == "mul":
            silent = self.silent(left, right, a, b)
            if silent is not None and self.often(0.7):
                return made(left + silent + right, PRODUCT, right.open_end, right.angle)
            if a[0] == "pct" and left[-1] == "%" and self.often(0.5) and right[0] not in "-−–":
                return made(left + " of " + right, PRODUCT, right.open_end, right.angle)
            if left[-1] in "0123456789)π" and right[0] in "0123456789" and not self.x_is_a_letter and not left.open_end and self.often(0.15):
                space = space or " "[: left[-1] == "0"]  # 0x10 is a programmer's
                return made(left + space + "x" + space + right, PRODUCT, right.open_end, right.angle)
            sign = self.pick("×", "*", "·", "×", "⋅") if self.wild else "×"
        elif op == "div":
            sign = self.pick("÷", "/", "/", ":") if self.wild else "÷"
        else:
            if self.often(0.2):
                before, self.arguments = self.arguments, 1
                text = f"mod({self.write(a)}; {self.write(b)})"
                self.arguments = before
                return made(text, PRODUCT)  # nothing may be multiplied with it silently
            if self.often(0.3) and left[-1] != "%" and not left.open_end and right[0] not in "-−–([{|":
                return made(left + self.pick("%", " % ") + right, PRODUCT, right.open_end, right.angle)
            sign, space = "mod", space or " "
        if left[-1] == "%":
            space = space or " "
        return made(left + space + sign + space + right, PRODUCT, right.open_end, right.angle)

    def silent(self, left, right, a, b):
        """What may stand between two factors instead of a sign, or `None`."""
        if left[-1] == "%" or left.startswith("mod(") or right.startswith("mod(") or b[0] == "neg" or b[0] == "later":
            return None
        first, last = right[0], left[-1]
        if left.open_end:  # only the name of a function ends an argument without brackets, and those of roots are signs
            more = first in "πe" or right.lower().startswith(("pi", *ROOTS)) or front(b)[0] in ("var", "later")
            return " " if first.isalpha() and not more and not left.angle else None
        if first.isdigit() or first in ".,":
            return "" if last in ")]}" and self.wild else None
        if first == "|":
            return None if "|" in left else ""
        if first in "([{":
            # a name before a bracket would be a function, and x(…) of a letter is a product
            return "" if last.isdigit() or last in ")]}" else None
        if first in "√∛∜π":
            return self.pick("", " ")
        if last.isdigit() and first == "e":
            return " "
        return " "


def spell(tree, rng, locale, wild):
    letters = {t[1] for t in walk(tree) if t[0] == "var"}
    if any(t[0] == "later" for t in walk(tree)):
        letters.add("x")
    return str(Writer(rng, locale, wild, letters).write(tree))
