"""Whether two replies to one value can both be so: written in two ways, or asked with two budgets. No reference takes part."""

VALUES = {"number", "true", "false"}
ANSWERS = VALUES | {"no", "notyet"}
SORTS = ANSWERS | {"cant", "much", "over"}
ALIKE, ONE_ONLY, NEITHER, APART = "alike", "one of the two was answered", "neither was answered", "apart"


def agree(a, b):
    """(sort, what) for two replies."""
    if isinstance(a, str) or isinstance(b, str):
        return APART, a if isinstance(a, str) else b
    if strange := {a["kind"], b["kind"]} - SORTS:
        return APART, f"{min(strange)}, and no entry of this sort can have that"
    known = [r["kind"] in ANSWERS for r in (a, b)]
    if not all(known):
        return (ONE_ONLY, (b if known[0] else a)["kind"]) if any(known) else (NEITHER, a["kind"])
    if a["kind"] != b["kind"]:
        return APART, f"{a['kind']} and {b['kind']}"
    if a["kind"] != "number":
        return ALIKE, ""
    if "huge" in a or "huge" in b:
        if not ("huge" in a and "huge" in b):
            return APART, "written out and not"
        both = a["huge"].keys() & b["huge"].keys()
        return (ALIKE, "") if a["sign"] == b["sign"] and all(a["huge"][k] == b["huge"][k] for k in both) else (APART, "long numbers")
    if all(a.get(k) == b.get(k) for k in ("sign", "int", "frac", "more", "e")):
        fractions = [r["exact"] for r in (a, b) if "exact" in r and not r["exact"].strip("−0123456789 ÷/")]
        return (ALIKE, "") if len(set(fractions)) < 2 else (APART, "exact forms")
    if beside(a, b) or beside(b, a):
        return ALIKE, "one as the round number beside it, or not known to end"
    return APART, "digits"


def beside(a, b):
    """Whether `a` may stand for a value next to a number that ends, or for that number itself, and `b` for the same."""
    if not a["more"] or "e" in a or len(set(a["frac"][-1:] + a["frac"][len(a["frac"].rstrip("0")) :])) > 1:
        return False
    if a["frac"].strip("0") and not a["frac"].endswith("0"):
        return False
    if "e" in b:  # b is worked out, and a is 0.000…
        return b["e"] < -1000 - len(a["frac"]) and not a["sign"] and not (a["int"] + a["frac"]).strip("0")
    if a["int"] == b["int"] and a["frac"].rstrip("0") == b["frac"].rstrip("0"):
        return a["sign"] == b["sign"]
    if b["more"] and set(b["frac"][-1:]) == {"9"}:  # just below: 0.999… beside 1.000…
        places = len(a["frac"])
        up = int(b["int"] + b["frac"].ljust(places, "9")) + 1
        return len(b["frac"]) == places and up == int(a["int"] + a["frac"])
    return False


def grown(a, b):
    """What is wrong if a larger budget turned `a` into `b`, or "": only `over` may become something else, and digits may only be added."""
    if a["kind"] == "over":
        return ""
    if a["kind"] != b["kind"]:
        return f"{a['kind']}, with more budget {b['kind']}"
    if any(a.get(k) != b.get(k) for k in ("entry", "link")):
        return "read in another way"
    if a["kind"] != "number":
        return ""
    if ("huge" in a) != ("huge" in b):
        return "written out and not"
    if "huge" in a:
        if a["sign"] != b["sign"] or any(b["huge"].get(k) != part for k, part in a["huge"].items()):
            return "another long number"
    else:
        if any(a.get(k) != b.get(k) for k in ("sign", "int", "e")) or not b["frac"].startswith(a["frac"]):
            return "other digits"
        if a["more"] != b["more"] or b["frac"] != a["frac"] and not a["more"]:
            return "where the digits end"
    if a.get("exact") != b.get("exact"):
        return "an exact form with more budget only" if "exact" not in a else "an exact form lost or changed"
    return ""
