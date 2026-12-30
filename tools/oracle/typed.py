"""What a person types and no other family writes, each beside what it means by the document of the language.

A pattern has holes: {a}, {b} and {c} are whole numbers from 2 to 9, {n} one of two digits, {ppp} and {qqq} three digits, {k} and {l} raised ones.
"""

from trees import read_plain, settled

UNREAD = ("pardon", "unfinished")
NOT_PARDON = "anything but pardon"  # the start of something valid: it may be valid itself, and then nobody knows here what it means

BOTH = [
    # powers of ten
    ("{a}e{n}", "{a} × 10^{n}"),
    ("{a}E-{b}", "{a} × 10^(−{b})"),
    ("{a}e+{b}", "{a} × 10^{b}"),
    ("{a}.{b}e{c}", "{a}.{b} × 10^{c}"),
    ("{a}e{b}^2", "({a} × 10^{b})^2"),
    ("{a}^{b}e1", "{a}^({b} × 10^1)"),
    ("{a}/{b}e{c}", "{a} ÷ ({b} × 10^{c})"),
    ("{a}e−{b}", "{a} × e − {b}"),
    ("{a} e - {b}", "{a} × e − {b}"),
    # raised signs and what stands behind an operand
    ("sin⁻¹ 0.{a}", "asin(0.{a})"),
    ("sin^-1 0.{a}", "asin(0.{a})"),
    ("cos⁻¹(0.{a})", "acos(0.{a})"),
    ("tan^-1({a})", "atan({a})"),
    ("sinh⁻¹ {a}", "asinh({a})"),
    ("cosh^-1({a})", "acosh({a})"),
    ("tanh⁻¹(0.{a})", "atanh(0.{a})"),
    ("ln⁻¹({a})", "ln({a})^(−1)"),
    ("sin⁻² {a}", "sin({a})^(−2)"),
    ("{a}²!", "({a}^2)!"),
    ("{a}%%", "{a}%%"),
    ("{a}{k}{l}", "{a}^{kl}"),
    ("−{a}²", "−{a}^2"),
    ("2^-{a}!", "2^(−({a}!))"),
    ("{a}^−{b}^2", "{a}^(−({b}^2))"),
    # signs before an operand
    ("+{a}", "{a}"),
    ("{a} × (+{b})", "{a} × {b}"),
    ("--{a}", "−(−{a})"),
    ("{a} - --{b}", "{a} − (−(−{b}))"),
    ("√-{a}", "√(−{a})"),
    # functions without brackets
    ("sin {n}°", "sin({n}°)"),
    ("cos {n}°", "cos({n}°)"),
    ("tan{a}°", "tan({a}°)"),
    ("sin{a}", "sin({a})"),
    ("ln{a}", "ln({a})"),
    ("lg{n}", "log({n})"),
    ("log{n}", "log({n})"),
    ("exp{a}", "exp({a})"),
    ("sqrt{n}", "√{n}"),
    ("sinx", "sin(x)"),
    ("lnx", "ln(x)"),
    ("tgx", "tan(x)"),
    ("{a}cosy", "{a} × cos(y)"),
    ("sinπ", "sin(π)"),
    ("cospi", "cos(π)"),
    ("lnpi", "ln(π)"),
    ("lne", "ln(e)"),
    ("sin cos {a}", "sin(cos({a}))"),
    ("ln sin {a}", "ln(sin({a}))"),
    ("sin √{a}", "sin(√{a})"),
    ("{a}ln √{b}", "{a} × ln(√{b})"),
    ("ln |−{a}|", "ln(abs(−{a}))"),
    ("ln |{a} − {b}.5|", "ln(abs({a} − {b}.5))"),
    ("cos |{a}|x", "cos(abs({a}) × x)"),
    ("gyök {a}", "√{a}"),
    ("négyzetgyök {a}", "√{a}"),
    ("köbgyök({a})", "root(3; {a})"),
    ("log_{a} {b}", "log({a}; {b})"),
    ("log₂ {b}", "log(2; {b})"),
    # numbers
    ("00{a}", "{a}"),
    ("00.{a}", "0.{a}"),
    (".{ppp}", "0.{ppp}"),
    ("{a}.{ppp} {qqq}", "{a}.{ppp}{qqq}"),
    ("{a}.{ppp}.{qqq}", "{a}{ppp}{qqq}"),
    ("{a},{ppp},{qqq}", "{a}{ppp}{qqq}"),
    ("{a} {ppp} {qqq}", "{a}{ppp}{qqq}"),
    ("{a},{ppp}.{b}", "{a}{ppp}.{b}"),
    ("{a}.{ppp},{b}", "{a}{ppp}.{b}"),
    ("{a} {ppp},{b}", "{a}{ppp}.{b}"),
    ("{a}.{ppp}", "{a}.{ppp}"),
    ("{a},{b}", "{a}.{b}"),
    ("0,{ppp}", "0.{ppp}"),
    # letters, capitals and the signs of other keyboards
    ("PI", "π"),
    ("{a}Pi", "{a} × π"),
    ("SIN({a})", "sin({a})"),
    ("GYÖK({a})", "√{a}"),
    ("{a}X{b}", "{a} × {b}"),
    ("xy", "x × y"),
    ("A + {a}", "A + {a}"),
    ("αβ", "α × β"),
    ("{a}•{b}", "{a} × {b}"),
    ("{a}∙{b}", "{a} × {b}"),
    ("{a}✕{b}", "{a} × {b}"),
    ("{a}⁄{b}", "{a} ÷ {b}"),
    ("{a}∕{b}", "{a} ÷ {b}"),
    ("{a}∶{b}", "{a} ÷ {b}"),
    ("（{a}＋{b}）×{c}", "({a} + {b}) × {c}"),
    ("{a}‐{b}", "{a} − {b}"),
    ("{a}‑{b}", "{a} − {b}"),
    ("{a}—{b}", "{a} − {b}"),
    ("{a}－{b}", "{a} − {b}"),
    ("{a}\t+\t{b}", "{a} + {b}"),
    ("arcsinh({a})", "asinh({a})"),
    ("arccosh({a})", "acosh({a})"),
    ("arctanh(0.{a})", "atanh(0.{a})"),
    # products without a sign, and what comes first
    ("{a}({b})", "{a} × {b}"),
    ("({a}){b}", "{a} × {b}"),
    ("{[({a})]}", "{a}"),
    ("e e", "e × e"),
    ("π{a}", "π × {a}"),
    ("√{a}√{b}", "√{a} × √{b}"),
    ("{a}√{b}", "{a} × √{b}"),
    ("√√{a}", "√(√{a})"),
    ("{a}/{b}/{c}", "{a} ÷ {b} ÷ {c}"),
    ("{a}/{b}x", "{a} ÷ {b} × x"),
    ("{a}÷{b}(1+{c})", "{a} ÷ {b} × (1 + {c})"),
    ("{a}x{b}x{c}", "{a} × {b} × {c}"),
    # a mark with no digit after it, and signs that cannot be seen
    ("{a}.", "{a}"),
    ("{n}. + {a}", "{n} + {a}"),
    ("{a}^{b}.", "{a}^{b}"),
    ("{a}\u2062{b}", "{a} × {b}"),
    ("{a}\u2062sin\u2061({b})", "{a} × sin({b})"),
    ("{a}\u2062x", "{a} × x"),
    ("sin\u2061{a}\u2062π", "sin({a} × π)"),
    ("ln\u2061{a}\u2062e/{b}", "ln({a} × e) ÷ {b}"),
    ("cos\u2061{a}\u2062π/{b}", "cos({a} × π ÷ {b})"),
    ("log{a}\u2062{b}", "log({a} × {b})"),
    ("ln\u2061{a}", "ln({a})"),
    ("{a}\u2060{ppp}", "{a}{ppp}"),
    ("{a}\u00ad{ppp}", "{a}{ppp}"),
    ("\u200e{a}\u2060+{b}\u200f", "{a} + {b}"),
    ("{a}e\u200b-{b}", "{a} × 10^(−{b})"),
    ("{a}e-\u200b{b}", "{a} × 10^(−{b})"),
    ("{a}e\u200b×{b}", "{a} × e × {b}"),
    ("log{a}\u200b({b})", "log({a}; {b})"),
    ("{a}\u200b+\u200b{b}", "{a} + {b}"),
    ("{a}\u200b {ppp}", "{a}{ppp}"),
    # two arguments
    ("log({a}, {n})", "log({a}; {n})"),
    ("root({a},{b})", "root({a}; {b})"),
    ("mod({n},{b})", "{n} mod {b}"),
]
IN_ONE = {
    "en": [("{a},{ppp}", "{a}{ppp}"), ("log({a},{b})", "log({a}; {b})")],
    "hu": [
        ("{a},{ppp}", "{a}.{ppp}"),
        ("log({a},{b})", "log({a}.{b})"),
        (",{a}", "0.{a}"),
        ("{a}-,{b}", "{a} − 0.{b}"),
        ("{a},", "{a}"),
        ("{n},+{a}", "{n} + {a}"),
    ],
}
LATER = ["prove {a}+{b}={c}", "∫ x dx", "d/dx x^{a}", "floor({a}.5)", "{a}!!", "{a}! !", "{b} + ({a}!)!!", "{a}!!! ÷ {b}"]
PARDON = [
    "{a} + +{b}",
    "{a},{n},{ppp}",
    "{a}.{b}.{c}",
    "sin π/{a}y",
    "{a}x2+{b}x+1",
    "{a}%({b})",
    "({a}+{b}]",
    "[{a}+{b})",
    "{a}+{b})",
    "*{a}",
    "× {a}",
    "= {a}",
    "{a} ÷ × {b}",
    "{a}***{b}",
    "()",
    "{a} × ()",
    "{a}={b}={c}",
    "{a}<{b}<{c}",
    "({a}={b})",
    "{a};{b}",
    "({a};{b})",
    "hello",
    "{a} hello",
    "{a} mod mod {b}",
    "{a}\u2062-{b}",
    "\u2062{a}",
    "{a}\u200b{ppp}",
    "log{n}\u200b{a}",
    "{a}{k}\u200b{l}",
    "log({a},\u200b{ppp})",
    "{n}%\u200bπ",
    "sin\u200bπ",
    "{a}e\u200b{n}",
    "{a}\u200be{n}",
    "√\u200b{a}",
    "\u202e{n}",
    "{a}\u2063{b}",
    "{a}\u2064{b}",
    "{a}\u2061{ppp}",
    "{a}\t{ppp}",
]
UNFINISHED = [
    "",
    " ",
    "({a}+{b}",
    "{a}+",
    "{a} ×",
    "{a}÷",
    "{a}−",
    "−",
    "sin",
    "sin(",
    "sin(π",
    "{a}ln",
    "(",
    "{[(",
    "√",
    "{a}√",
    "{a}^",
    "{a}**",
    "|{a}",
    "ln |{a}",
    "{a}=",
    "{a} <",
    "{a} mod",
    "log({a};",
    "root({a}",
    "{a}e-",
    "{n} {n}",
    "{a}.{ppp}.{b}",
]
SPOILED = [("", ")"), ("", " = 1 = 2"), ("", " × ÷ 2"), ("", " + ()"), ("(", "]"), ("* ", ""), ("(", " = 1)")]


UNSEEN = "\u200b"  # the space without width
DROPPED = UNSEEN + "\u00ad\u2060\u200e\u200f"
BESIDE = " \t\n\u00a0\u2061+−-‐‑–—－＋*×•∙·⋅✕÷/⁄∕:∶^=<>≤≥≠()[]{}（）|"  # it changes nothing next to these


def goes_unseen(text, at):
    """Whether a space without width in this place changes nothing. Anywhere else nobody knows what it stands for, and the entry is refused."""
    left, right = text[:at].rstrip(DROPPED), text[at:].lstrip(DROPPED)
    return not left or not right or left[-1] in BESIDE or right[0] in BESIDE


def filled(rng, *patterns):
    holes = {name: str(rng.randint(2, 9)) for name in "abc"} | {name: f"{rng.randint(0, 999):03}" for name in ("ppp", "qqq")}
    k, l = rng.randint(1, 3), rng.randint(0, 9)
    holes |= {"n": str(rng.randint(10, 99)), "k": "⁰¹²³⁴⁵⁶⁷⁸⁹"[k], "l": "⁰¹²³⁴⁵⁶⁷⁸⁹"[l], "kl": f"{k}{l}"}
    out = []
    for text in patterns:
        for name, value in holes.items():
            text = text.replace("{" + name + "}", value)
        out.append(text)
    return out


def valid(rng, locale):
    """A pattern beside its meaning, now and then as a part of something larger."""
    text, meaning = filled(rng, *rng.choice(BOTH + IN_ONE[locale] * 5))
    tree = read_plain(meaning)

    def bracketed():
        return ("own", tree) if tree[0] == "pct" else tree

    while rng.random() < 0.35:
        a = str(rng.randint(2, 9))
        way = rng.randrange(5)
        if way == 0:
            text, tree = f"{a} + ({text})", ("add", ("num", a, 0), bracketed())
        elif way == 1:
            text, tree = f"({text})^{a}", ("pow", bracketed(), ("num", a, 0))
        elif way == 2:
            text, tree = f"sin({text})", ("call", "sin", tree)
        elif way == 3:
            text, tree = f"[{text}] = {a}", ("rel", "=", bracketed(), ("num", a, 0))
            break
        else:
            text, tree = f"{{{text}}}/{a}", ("div", bracketed(), ("num", a, 0))
    return text, settled(tree)


def entry(rng, locale, written):
    """(text, tree, the one kind that is right or ""); `written` gives the text of some entry of another family."""
    sort = rng.random()
    if sort < 0.6:
        text, tree = valid(rng, locale)
        if rng.random() > 0.1:
            return text, tree, ""
        at = rng.randint(0, len(text))
        spoiled = text[:at] + UNSEEN + text[at:]
        return (spoiled, tree, "") if goes_unseen(text, at) else (spoiled, ("later", spoiled), "pardon")
    if sort < 0.63:
        text, kind = filled(rng, rng.choice(LATER))[0], "notyet"
    elif sort < 0.72:
        text, kind = filled(rng, rng.choice(PARDON))[0], "pardon"
    elif sort < 0.81:
        text, kind = filled(rng, rng.choice(UNFINISHED))[0], "unfinished"
    else:
        text = valid(rng, locale)[0] if rng.random() < 0.3 else written()
        if sort < 0.88:
            before, behind = rng.choice(SPOILED)
            text, kind = before + text + behind, "pardon"
        else:
            text, kind = text[: rng.randint(0, len(text))].rstrip("\u2062"), NOT_PARDON
    return text, ("later", text), kind
