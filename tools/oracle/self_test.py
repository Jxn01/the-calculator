"""The referee on trial. It must know what is known, and it must not let anything pass that was made wrong on purpose."""

import argparse
import collections
import concurrent.futures
import contextlib
import fnmatch
import importlib.util
import io
import itertools
import json
import os
import random
import re
import shutil
import signal
import struct
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path
from unittest import mock

import closed
import controls
import engine
import entries
import gmpy2
import reasons
import rewrite
import spelling
import typed
import twins
import with_mpmath
from agree import ALIKE, APART, ONE_ONLY, agree, grown
from engine import YARDSTICK, Engine
from judge import LARGE, Case, Truth, judge, judge_by_making, same, truth
from outcome import MAYBE_WHOLE, Outcome, reply
from spoiler import chosen
from trees import num, plain, read_plain, walk
from with_pari import Pari

HERE = Path(__file__).resolve().parent
STAND_IN = [sys.executable, str(HERE / "stand_in.py")]

# Entry, places, and what every table and every other program says: kind, or sign int.frac with … for more, or count first … last.
KNOWN = [
    ("0.1 + 0.2", 20, "0.3"),
    ("2 ÷ 3", 5, "0.66666…"),
    ("e^(π × √163)", 30, "262537412640768743.999999999999250072597198185688…"),
    ("sin(10^22)", 20, "−0.85220084976718880177…"),
    ("π", 50, "3.14159265358979323846264338327950288419716939937510…"),
    ("e", 40, "2.7182818284590452353602874713526624977572…"),
    ("√2", 40, "1.4142135623730950488016887242096980785696…"),
    ("ln(2)", 40, "0.6931471805599453094172321214581765680755…"),
    ("(√2 + 1) × (√2 − 1)", 30, "1"),
    ("√(3 + 2 × √2) − 1 − √2", 30, "0"),
    ("sin(1)^2 + cos(1)^2", 30, "1"),
    ("cos(π ÷ 7) − cos(2 × π ÷ 7) + cos(3 × π ÷ 7)", 30, "0.5"),
    ("4 × atan(1 ÷ 5) − atan(1 ÷ 239) − π ÷ 4", 30, "0"),
    ("sin(π ÷ 6)", 30, "0.5"),
    ("sin(355)", 20, "−0.00003014435335948844…"),
    ("tan(π ÷ 2)", 30, "no"),
    ("tan(90°)", 30, "no"),
    ("1 ÷ 0", 30, "no"),
    ("1 ÷ (√2 × √3 − √6)", 30, "no"),
    ("ln(0)", 30, "no"),
    ("0^(−1)", 30, "no"),
    ("(−1)!", 30, "no"),
    ("5 mod 0", 30, "no"),
    ("atanh(1)", 30, "no"),
    ("log(1; 5)", 30, "no"),
    ("0^0", 30, "1"),
    ("√(−1)", 30, "notyet"),
    ("ln(−1)", 30, "notyet"),
    ("asin(2)", 30, "notyet"),
    ("(1 ÷ 2)!", 30, "notyet"),
    ("(−8)^(1 ÷ 2)", 30, "notyet"),
    ("x + 1", 30, "notyet"),
    ("x ÷ 0", 30, "no"),
    ("√(−1) ÷ (√2 × √3 − √6)", 30, "no"),
    ("√(−1) ÷ (√2 × √3 − √5)", 30, "notyet"),
    ("0 ÷ √(−1)", 30, "notyet"),
    ("x mod sin(π)", 30, "no"),
    ("root(0; √(−8))", 30, "no"),
    ("root(√(−8); 0)", 30, "notyet"),
    ("log(1; x)", 30, "no"),
    ("log(0; x)", 30, "no"),
    ("log(x; 0)", 30, "no"),
    ("log(x; 1)", 30, "notyet"),
    ("1 ÷ 0 + x", 30, "no"),
    ("(−8)^(1 ÷ 3)", 30, "−2"),
    ("(−8)^(2 ÷ 6)", 30, "−2"),
    ("root(3; −8)", 30, "−2"),
    ("−2^2", 30, "−4"),
    ("−7 mod 3", 30, "2"),
    ("7 mod (−3)", 30, "−2"),
    ("100 + −10%", 30, "90"),
    ("100 − −10%", 30, "110"),
    ("100 + (−10%)", 30, "99.9"),
    ("100 + (−10)%", 30, "90"),
    ("100 + 10%", 30, "110"),
    ("100 + (10%)", 30, "100.1"),
    ("100 − ((10%))", 30, "99.9"),
    ("100 + (−(−10%))", 30, "100.1"),
    ("(100) + (10)%", 30, "110"),
    ("100 + (10%) + 5%", 30, "105.105"),
    ("100 + (10%) × 2", 30, "100.2"),
    ("100 + (10%) = 100.1", 30, "true"),
    ("100 + 50 + 10%", 30, "165"),
    ("200 × 10%", 30, "20"),
    ("2^(−40)", 20, "9.09494701772928237915…e-13"),
    ("10^(−12)", 20, "0.000000000001"),
    ("10^(−13)", 20, "1e-13"),
    ("e^(−3000)", 10, "1.3078390189…e-1303"),
    ("1 − 10^(−30)", 20, "0.99999999999999999999…"),
    ("1 − tanh(5000)", 5, "2.27096…e-4343"),
    ("tanh(55)", 20, "0.99999999999999999999…"),
    ("tanh(25)", 20, "0.99999999999999999999…"),
    ("tanh(25)", 22, "0.9999999999999999999996…"),
    ("2 + 2 = 5", 30, "false"),
    ("√2 × √3 = √6", 30, "true"),
    ("√2 + √3 = √9.8989794855663", 30, "false"),
    ("262537412640768744 = e^(π × √163)", 30, "false"),
    ("9^(9^9)", 30, "369693100 42812477317574704803 … 99359681422627177289"),
    ("9^(9^(9^9))", 30, "? ? … 40828233401045865289"),
    ("9^(9^9) mod 7", 30, "1"),
    ("10^(9^11) ÷ 10", 30, "31381059609 10000000000000000000 … 00000000000000000000"),
    ("10^(10^10) − 1", 30, "10000000000 99999999999999999999 … 99999999999999999999"),
    ("25! mod 1000000007", 30, "440732388"),
    ("exp(10^200 × (√(10^400 + 1) − 10^200))", 5, "1.64872…"),  # nothing is known of it at first, not even that it is no giant
]


def spoken(outcome, digits):
    r = reply(outcome, digits)
    if "huge" in r:
        h = r["huge"]
        return f"{h.get('count', '?')} {h.get('first', '?')} … {h['last']}"
    if r["kind"] != "number":
        return r["kind"]
    return r["sign"] + r["int"] + ("." + r["frac"] if r["frac"] else "") + "…" * r["more"] + (f"e{r['e']}" if "e" in r else "")


def right_reply(case, true):
    mark = "," if case.locale == "hu" else "."
    right = reply(true.outcome, case.digits) | {"entry": plain(case.tree, mark), "link": plain(case.tree)}
    return right | {"exact": plain(form, mark)} if right.get("more") and (form := closed.due(case.tree)[0]) else right


def some_cases(name, count, locale, digits, only=None):
    rng = random.Random(name)
    out = []
    for i in range(count):
        family, tree, never = entries.entry(rng, digits, only)
        out.append(Case(f"{name}:{i}", family, tree, plain(tree, "," if locale == "hu" else "."), locale, digits, never))
    return out


def controls_caught(number):
    """Right replies, each made wrong in every way there is. Also: the right ones pass."""
    rng = random.Random(f"controls {number}")
    pari, tally, slipped = Pari(), collections.Counter(), []
    for digits, only in ((5, None), (12, None), (30, None), (60, None), (1000, None), (8, "towers")):
        for case in some_cases(f"controls {number} {digits}", 20 if digits == 1000 or only else 70, rng.choice(["en", "hu"]), digits, only):
            true = truth(case.tree, digits, pari)
            if true.quarrel or true.alone or true.outcome.kind in ("unsure", "long"):
                continue
            right = right_reply(case, true)
            if (found := judge(case, right, true)).status != "ok":
                slipped.append(f"a right reply was refused: {case.text[:200]}: {found.what}")
            for name, spoil in controls.CONTROLS.items():
                wrong = spoil(rng, case, right, true.outcome)
                if wrong is not None:
                    tally[name] += 1
                    if judge(case, wrong, true).status not in ("wrong", "known"):
                        slipped.append(f"{name}: {case.text[:200]}: {str(wrong)[:200]}")
    pari.close()
    return tally, slipped


class KnownValues(unittest.TestCase):
    def test_both_references_know_them(self):
        pari = Pari()
        self.addCleanup(pari.close)
        for text, digits, known in KNOWN:
            tree = read_plain(text)
            for name, outcome in (("mpmath", with_mpmath.answer(tree, digits)), ("PARI", pari.answer(tree, digits))):
                said = spoken(outcome, digits)
                with self.subTest(entry=text, by=name):
                    if "?" in said and "?" not in known:  # next to a power of ten PARI's way has no count
                        self.assertEqual(said.split()[-1], known.split()[-1])
                    else:
                        self.assertEqual(said, known)


class NoClaimWithoutProof(unittest.TestCase):
    """Entries at the edge of what a reference can tell: it may say that it does not know, but nothing else than what is so."""

    EDGE = [
        ("4^(10^6) = 2^(2 × 10^6)", "true"),
        ("4^(10^6) < 2^(2 × 10^6)", "false"),
        ("4^(10^6) − 2^(2 × 10^6)", "0"),
        ("300000! > 300000 × 299999! − 1", "true"),
        ("300000! − 300000 × 299999!", "0"),
        ("1614042! − (1614042 × 1614041! − 1) + 5%", "1.05"),
        ("7 + 1614042! − 1614042 × 1614041!", "7"),
        ("3^(10^9) × 3 > 3^(10^9 + 1) − 1", "true"),
        ("(−8)^(34 ÷ (log(8; 8^34) − 10^(−597)) ÷ 3)", "2.00000…"),
        ("2^(e^1703 ÷ 2 − sinh(1703))", "1.00000…"),
        ("(1 ÷ 2)^(−2^70) > 2^(2^70) − 1", "true"),
        ("1 − 2 × 10^(9^9)", "387420490 19999999999999999999 … 99999999999999999999"),
        ("2 × 10^(9^9) + 1", "387420490 20000000000000000000 … 00000000000000000001"),
        ("atan(−3^(8^(7^7)))", "−1.57079…"),
        ("1 ÷ 9^(9^9)", "2.33576…e-369693100"),
        ("ln(ln(1.5^(4^(5^6))))", "21659.94667…"),
        ("ln(log_2((1 ÷ 3)^(−4^(5^6))))", "21661.30995…"),
        ("10^(9^9) − 10^(9^9 − 2570) × (10^2570 − 3^40)", "387417939 12157665459056928801 … 00000000000000000000"),
        ("6^(10^9) = 2^(10^9) × 3^(10^9) + 5", "false"),  # beside numbers so long nothing can be seen of the 5
        ("15^(10^9) < 3^(10^9) × 5^(10^9) + 2", "true"),
        ("300000! × 250000!", "2753766 44591069111939851770 … 00000000000000000000"),
        ("(300000! × 7)^2 ÷ 300000! = 49 × 300000!", "true"),
        ("300000! ÷ (300000! + 1)", "0.99999…"),  # as close to 1 as 1,512,852 digits
        ("(300000! + 1) ÷ (299999! + 1)", "299999.99999…"),
        ("(9^(9^9) + 1) ÷ (2 × 9^(9^9) + 3)", "0.49999…"),
        ("1 − 9^(9^9) ÷ (9^(9^9) + 1)", "2.33576…e-369693100"),
        ("1 ÷ 300000! − 1 ÷ (300000! + 1)", "4.58151…e-3025703"),
        ("1 ÷ (300000! + 1) < 1 ÷ 300000!", "true"),
        ("sin(π) ÷ 10^(10^30)", "0"),
        ("(√2 × √3 − √6) ÷ 300000! = 0", "true"),
        ("1 ÷ (10^(−239))^(10^6)", "239000001 10000000000000000000 … 00000000000000000000"),
        ("((2^(−1))^(10^7))^(−1) = 2^(10^7)", "true"),
        ("tanh(9^(9^9))", "0.99999…"),
        ("tanh(−(10^30))", "−0.99999…"),
        ("tanh(π × 10^2000000)", "0.99999…"),
        # one over a power of ten, whose logarithm lies on a whole number, and its neighbours
        ("1 ÷ 10^1000000", "1e-1000000"),
        ("0.1^(10^9)", "1e-1000000000"),
        ("1 ÷ 10^(2^53)", "1e-9007199254740992"),
        ("√(1 ÷ 10^2000000)", "1e-1000000"),
        ("1 ÷ √(10^3000000)", "1e-1500000"),
        ("1 ÷ (10^1000000 + 1)", "9.99999…e-1000001"),
        ("1 ÷ (10^1000000 − 1)", "1.00000…e-1000000"),
        ("(10^2000000 − 1) ÷ 10^3000000", "9.99999…e-1000001"),
        # a power of a quotient is on the side of 1 on which the quotient is
        ("(9^(9^9) ÷ (9^(9^9) + 1))^7000", "0.99999…"),
        ("((9^(9^9) + 1) ÷ 9^(9^9))^7000", "1.00000…"),
        ("−(9^(9^9) ÷ (9^(9^9) + 1))^(−7000)", "−1.00000…"),
        ("√(((9^(9^9) + 1) ÷ 9^(9^9))^(−3))", "0.99999…"),
        ("√(1 − 1 ÷ 10^300000)", "0.99999…"),
        ("7 − (1 ÷ 10^(10^7 ÷ 5) − 1 ÷ 10^2000000)", "7"),
        ("1 ÷ (1 − 0.7^1000000)", "1.00000…"),
        ("1 ÷ (1 + 0.7^1000000)", "0.99999…"),
        ("−tanh(10^(10^12))", "−0.99999…"),
        ("tanh(exp(10^13))", "0.99999…"),
        ("−1 ÷ tanh(−9^(9^9))", "1.00000…"),
    ]

    def test_what_may_be_a_fraction_is_not_called_irrational(self):
        fine, sure = 3 * with_mpmath.CERTAIN, with_mpmath.Evaluator(100, True)
        for part, found in (
            (0.1, True),
            (0.3, None),
            (0.45, False),
        ):  # how many of the bits known a fraction takes; half of them, and any number passes for one
            x = gmpy2.mpq(2 ** int(part * fine) + 1, 3 * 2 ** int(part * fine) + 4)
            ends = (with_mpmath.lib.from_rational(int(x.numerator), int(x.denominator), fine, side) for side in "fc")
            with self.subTest(part=part):
                try:
                    said = sure.fraction_near(with_mpmath.Interval(*ends))
                except with_mpmath.Unsure:
                    said = "unsure"
                self.assertEqual(said, {True: x, None: "unsure", False: None}[found])

    def test_a_length_of_a_thousand_digits_is_counted(self):
        with twins.ctx.workdps(1100):
            length = str(int(2**3125 * twins.ctx.log10(2)) + 1)
        self.assertEqual(with_mpmath.answer(read_plain("2^(2^(5^5)) + 114338"), 5).count, length)

    def test_a_whole_part_in_disguise_beside_a_number_far_too_long(self):
        whole = with_mpmath.as_whole(read_plain("10^(10^20) + √5 ÷ √5"), 5)
        self.assertEqual((whole.count, whole.last), (str(10**20 + 1), "00000000000000000001"))
        self.assertEqual(with_mpmath.as_whole(read_plain("1 ÷ (√2 ÷ 10^2)^(10^6)"), 5).count, "1849486")  # 5000^500000
        self.assertNotEqual(with_mpmath.as_whole(read_plain("10^(10^20) + √2 ÷ 10^(10^19)"), 5).kind, "huge")

    def test_at_least_one_knows_and_none_is_wrong(self):
        pari = Pari()
        self.addCleanup(pari.close)
        for text, known in self.EDGE:
            tree = read_plain(text)
            said = [with_mpmath.answer(tree, 5), pari.answer(tree, 5)]
            said = [spoken(o, 5) for o in said if o.kind != "unsure" and o.why != MAYBE_WHOLE]
            with self.subTest(entry=text):
                self.assertIn(known, said)
                for one in said:  # a part that is not known is a "?"
                    self.assertTrue(fnmatch.fnmatchcase(known, one.replace("?", "*")), one)


def shown_as(whole, frac, more=True, sign="", **rest):
    return {"kind": "number", "sign": sign, "int": whole, "frac": frac, "more": more, **rest}


def shown_huge(**known):
    return {"kind": "number", "sign": "", "huge": {**known, "last": "0" * 20}}


def made_and_said(i):
    left, right, equal = twins.pair(entries.Maker(random.Random(f"made:{i}"), 30), entries.same_twice)
    tree, pari = ("rel", "=", left, right), Pari()
    try:
        return plain(tree), equal, truth(tree, 30, pari).outcome.kind
    finally:
        pari.close()


class MadeToBeOneOrTwo(unittest.TestCase):
    """What an entry is made to be is a third witness: the references must see what was put in, down to 3000 places."""

    def test_the_references_say_what_was_made(self):
        said = collections.Counter()
        with concurrent.futures.ProcessPoolExecutor(4) as pool:
            for text, equal, kind in pool.map(made_and_said, range(40)):
                with self.subTest(entry=text):
                    self.assertNotIn(kind, twins.ruled_out("=", equal, True))
                said[equal, kind] += 1
        self.assertGreater(said[True, "true"], 5)
        self.assertGreater(said[False, "false"], 10)

    def test_the_special_values_are_what_they_are_called(self):
        for name, x, *value in twins.SPECIAL:
            value = read_plain(value[0]) if len(value) == 1 else read_plain(f"{value[0]} × π ÷ {value[1]}")
            with self.subTest(function=name, argument=plain(x)):
                self.assertLess(abs(twins.about(("call", name, x)) - twins.about(value)), 1e-190)

    def test_lost_digits_are_no_difference(self):
        for left, right, apart in (
            ("cosh(525)^2 − sinh(525)^2", "1", None),
            ("cosh(5)^2 − sinh(5)^2", "1", False),
            ("e^(cosh(985)^2 − sinh(985)^2)", "e", None),  # nothing is left at 200 digits, and nothing at 800
            ("cosh(525)^2 − sinh(525)^2", "1 + 10^(−90)", None),
            ("cosh(asin(sin(902)))", "cosh(902)", None),  # they differ, and the second is too large to tell
            ("cosh(asin(sin(9)))", "cosh(9)", True),
            ("atan(√2 − 1 + 10^(−90))", "π ÷ 8", True),
            ("√2 × √3", "√6", False),
        ):
            with self.subTest(left=left, right=right):
                self.assertIs(twins.apart(read_plain(left), read_plain(right)), apart)

    def test_a_reply_against_the_making_is_refused(self):
        one, two = read_plain("√2 = √2"), read_plain("√2 = √2 + 10^(−3000)")
        for tree, equal, claimed in ((one, True, "false"), (two, False, "true"), (two, twins.NOWHERE, "false")):
            text = plain(tree)
            case = Case("", "", tree, text, "en", 5, twins.ruled_out("=", equal, True))
            verdict = judge_by_making(case, {"kind": claimed, "entry": text, "link": text})
            self.assertEqual(verdict.status, "wrong", text)
            self.assertIn("ruled out", verdict.what)
        blind = judge(
            Case("", "", two, plain(two), "en", 5, frozenset({"false"})),
            {"kind": "true", "entry": plain(two), "link": plain(two)},
            Truth(Outcome("false")),
        )
        self.assertEqual(blind.status, "quarrel")
        for never, status in ((frozenset({"true"}), "ok"), (frozenset({"no"}), "unsure"), (frozenset({"false"}), "wrong")):  # nobody else knows
            alone = judge(
                Case("", "", two, plain(two), "en", 5, never), {"kind": "false", "entry": plain(two), "link": plain(two)}, Truth(Outcome("unsure"))
            )
            self.assertEqual(alone.status, status)


class BeyondDigits(unittest.TestCase):
    """Values that nobody can write down: with small exponents the same makers write values that can be worked out, so their word can be checked."""

    def test_the_order_is_what_the_values_say(self):
        said = collections.Counter()
        for i in range(400):
            m = entries.Maker(random.Random(f"small:{i}"), 30)
            left, right = twins.two_beyond(m, sizes=(1, 1))
            known = twins.order(left, right)
            with twins.ctx.workdps(8000):
                a, b = twins.about(left[0]), twins.about(right[0])
                if None in (known, a, b):
                    continue
                here = 0 if abs(a - b) < twins.ctx.mpf(10) ** -6000 else int(twins.ctx.sign(a - b))
                ln_apart = abs(left[1]() - right[1]()) > twins.ctx.mpf(10) ** -200
            if ln_apart and (left[2] or right[2]):
                continue  # beside a small exponent a hair is no hair
            with self.subTest(left=plain(left[0]), right=plain(right[0])):
                self.assertEqual(known, here)
            said[known, bool(left[2] or right[2])] += 1
            asked, never = twins.asked_of(m, left[0], right[0], known)
            if asked[0] == "rel":
                with twins.ctx.workdps(8000):
                    a, b = twins.about(asked[2]), twins.about(asked[3])
                    here = 0 if abs(a - b) < twins.ctx.mpf(10) ** -6000 else int(twins.ctx.sign(a - b))
                holds = {"=": here == 0, "≠": here != 0, "<": here < 0, ">": here > 0, "≤": here <= 0, "≥": here >= 0}[asked[1]]
                self.assertEqual(never - {"no", "number"}, {"false" if holds else "true"}, plain(asked))
                said["asked", asked[1]] += 1
        for kind in ((0, False), (1, False), (-1, False), (1, True), (-1, True), ("asked", "<"), ("asked", "≥")):
            self.assertGreater(said[kind], 5, kind)

    def test_what_a_maker_says_of_its_entry_holds_in_fractions(self):
        said = collections.Counter()
        for family, make in entries.FAMILIES.items():
            for i in [*range(150), *((45956, 320390, 494796) if family == "exponents" else ())]:  # these three divide by a small power less a number, which is below 0
                m = entries.Maker(random.Random(f"said:{family}:{i}"), 30)
                asked = make(m)
                if m.known[0] is not asked or asked[0] != "rel":
                    continue
                a, b = with_mpmath.as_fraction(asked[2]), with_mpmath.as_fraction(asked[3])
                if a is None or b is None:
                    continue
                holds = {"=": a == b, "≠": a != b, "<": a < b, ">": a > b, "≤": a <= b, "≥": a >= b}[asked[1]]
                self.assertNotIn("true" if holds else "false", m.known[1], f"{family}:{i}: {plain(asked)}")
                said[family] += 1
        self.assertGreater(said["exponents"], 10)

    def test_two_writings_of_a_quotient_are_one_number(self):
        said = collections.Counter()
        for i in range(600):
            m = entries.Maker(random.Random(f"quotient:{i}"), 30)
            a, long = m.pick(("fact", num(m.rng.randint(150, 300))), num(m.rng.randint(10**40, 10**50))), m.chance(0.3)
            b = num(m.rng.randint(10**30, 10**39)) if long else m.pick(num(1), num(m.rng.randint(2, 99)), read_plain("√2"), read_plain("π"))
            asked, never = entries.written_otherwise(m, a, b, long), m.known[1]
            if m.known[0] is not asked or asked[0] != "rel" or not never & {"true", "false"}:
                continue
            with twins.ctx.workdps(8000):
                x, y = twins.about(asked[2]), twins.about(asked[3])
                here = 0 if abs(x - y) < twins.ctx.mpf(10) ** -6000 else int(twins.ctx.sign(x - y))
            holds = {"=": here == 0, "≠": here != 0, "<": here < 0, ">": here > 0, "≤": here <= 0, "≥": here >= 0}[asked[1]]
            with self.subTest(entry=plain(asked)):
                self.assertEqual(never - {"no", "number"}, {"false" if holds else "true"})
            said[here] += 1
        self.assertGreater(min(said[k] for k in (-1, 0, 1)), 20)

    def test_a_reply_against_the_order_is_refused(self):
        refused = collections.Counter()
        for i in range(200):
            tree, never = twins.beyond_digits(entries.Maker(random.Random(f"beyond:{i}"), 30))
            text = plain(tree)
            for kind in ("true", "false", "no"):
                verdict = judge_by_making(Case("", "", tree, text, "en", 5, never), {"kind": kind, "entry": text, "link": text})
                self.assertEqual(verdict.status == "wrong", kind in never, text)
                refused[kind] += kind in never
        self.assertGreater(min(refused.values()), 30)


class TwoRepliesToOneValue(unittest.TestCase):
    PAIRS = [
        (shown_as("1", "23456"), shown_as("1", "23457"), APART),
        (shown_as("1", "5", False), shown_as("1", "6", False), APART),
        (shown_as("1", "50000"), shown_as("1", "5", False), ALIKE),
        (shown_as("1", "50000"), shown_as("1", "50001"), APART),
        (shown_as("0", "00000"), shown_as("3", "12345", e=-1200), ALIKE),
        (shown_as("0", "00000"), shown_as("3", "12345", e=-900), APART),
        (shown_as("0", "99999"), shown_as("1", "00000"), ALIKE),
        (shown_as("0", "99998"), shown_as("1", "00000"), APART),
        (shown_as("2", "99999"), shown_as("1", "00000"), APART),
        (shown_as("10", "00000"), shown_as("1", "00000", False), APART),
        (shown_as("0", "00000", sign="−"), shown_as("0", "", False), APART),
        (shown_as("1", "00000", sign="−"), shown_as("1", "", False), APART),
        (shown_as("0", "33333", exact="1/3"), shown_as("0", "33333", exact="1/4"), APART),
        ({"kind": "true"}, {"kind": "false"}, APART),
        ({"kind": "cant"}, {"kind": "false"}, ONE_ONLY),
    ]

    def test_only_what_can_be_one_value_passes(self):
        for a, b, sort in self.PAIRS:
            with self.subTest(a=a, b=b):
                self.assertEqual((agree(a, b)[0], agree(b, a)[0]), (sort, sort))

    def test_another_way_to_write_it_keeps_the_value(self):
        for i in range(400):
            rng = random.Random(f"rewritten:{i}")
            _, tree, _ = entries.entry(rng, 9, rng.choice(["everyday", "percents", "powers", "statements", "nothing", "angles", "remainders"]))
            _, other = rewrite.rewritten(rng, tree)
            with self.subTest(entry=plain(tree), other=plain(other)):
                self.assertEqual(reply(with_mpmath.answer(tree, 9), 9), reply(with_mpmath.answer(other, 9), 9))


class LongWholeNumbers(unittest.TestCase):
    """More than a million digits: the ends and the length, each of them due, and nothing that nobody can tell."""

    NINES = {"count": "369693100", "first": "42812477317574704803", "last": "99359681422627177289"}
    FACTORIAL = {"count": "1000005", "first": "25038989316768699469", "last": "0" * 20}
    TOWER = {"last": "40828233401045865289"}
    COUNTED = "845098040014256830712216258592636193483572396323965406503635"

    def without(self, said, *names):
        return {k: v for k, v in said.items() if k not in names}

    def verdicts(self, rows):
        pari = Pari()
        self.addCleanup(pari.close)
        for text, huge, status in rows:
            with self.subTest(entry=text, huge=huge):
                verdict = verdict_on(pari, text, 20, {"kind": "number", "sign": "", "huge": huge})
                self.assertEqual(verdict.status, status, verdict.what)
                self.assertTrue(
                    verdict.what.startswith(("huge: ", "form: the digits of a huge number") if status == "wrong" else ""), verdict.what
                )  # and not by its form

    def test_what_is_due_and_right(self):
        self.verdicts(
            [
                ("9^9^9", self.NINES, "ok"),
                ("205023!", self.FACTORIAL, "ok"),
                ("9^9^9^9", self.TOWER, "ok"),
                ("7^10^60", {"count": self.COUNTED, "first": "1" * 20, "last": "0" * 19 + "1"}, "wrong"),
                ("10^10^1300", {"last": "0" * 20}, "ok"),
                ("10^10^900", {"count": "1" + "0" * 899 + "1", "first": "1" + "0" * 19, "last": "0" * 20}, "ok"),
            ]
        )

    def test_what_is_left_out(self):
        self.verdicts(
            [("9^9^9", self.without(self.NINES, *gone), "wrong") for gone in (["count"], ["first"], ["count", "first"])]
            + [("205023!", self.without(self.FACTORIAL, *gone), "wrong") for gone in (["count"], ["first"], ["count", "first"])]
            + [("10^10^900", {"last": "0" * 20}, "wrong"), ("9^9^9 + 1", {"last": "99359681422627177290"}, "wrong")]
        )

    def test_what_nobody_can_know(self):
        self.verdicts(
            [
                ("9^9^9^9", self.TOWER | {"count": "123456789012"}, "wrong"),
                ("9^9^9^9", self.TOWER | {"count": "1" * 1100}, "unsure"),
                ("9^9^9^9", self.TOWER | {"first": "1" * 20}, "unsure"),
            ]
        )

    def test_what_has_to_be_written_out(self):
        whole = str(7**3000)
        ends = {"count": str(len(whole)), "first": whole[:20], "last": whole[-20:]}
        self.verdicts([("7^3000", ends, "wrong"), ("7^3000", self.without(ends, "count"), "wrong"), ("7^3000", {"last": whole[-20:]}, "wrong")])
        self.verdicts(
            [("10^999999", {"last": "0" * 20}, "wrong"), ("10^1000000", {"count": "1000001", "first": "1" + "0" * 19, "last": "0" * 20}, "ok")]
        )

    def test_what_is_too_long_to_be_written_out(self):
        pari = Pari()
        self.addCleanup(pari.close)
        for text, whole, rest, status in (
            ("10^999999", "1" + "0" * 999999, "", "ok"),
            ("10^1000000", "1" + "0" * 1000000, "", "wrong"),
            ("10^999999 + 0.5", "1" + "0" * 999999, "5", "ok"),
            ("10^1000000 + 0.5", "1" + "0" * 1000000, "5", "wrong"),
        ):
            with self.subTest(entry=text):
                self.assertEqual(verdict_on(pari, text, 20, shown_as(whole, rest, False)).status, status)
        self.assertEqual(verdict_on(pari, "10^1000000 + 0.5", 20, {"kind": "much"}).status, "ok")


class WhatPeopleType(unittest.TestCase):
    """The text and its meaning come from the document of the language, so the calculator's own reading is on trial."""

    def said(self, text, only, **reply):
        case = Case("", "typed", ("later", text), text, "en", 5, only=only)
        return judge(case, {"entry": text, "link": text, **reply}, Truth(Outcome("notyet"))).status

    def test_every_pattern_has_a_meaning(self):
        rng = random.Random("patterns")
        for pattern in [*typed.BOTH, *typed.IN_ONE["en"], *typed.IN_ONE["hu"]]:
            text, meaning = typed.filled(rng, *pattern)
            with self.subTest(text=text, meaning=meaning):
                self.assertNotIn("{a", text + meaning)
                self.assertEqual(read_plain(plain(read_plain(meaning))), read_plain(meaning))
        for text in [*typed.LATER, *typed.PARDON, *typed.UNFINISHED]:
            self.assertNotRegex(typed.filled(rng, text)[0], "[{](a|b|c|n|ppp)[}]")

    def test_what_is_no_mathematics_is_said_to_be_none(self):
        for kind, other in (("pardon", "unfinished"), ("unfinished", "pardon")):
            self.assertEqual(self.said("2 +* 3", kind, kind=kind), "ok")
            for wrong in (other, "cant", "much", "notyet", "no", "true"):
                self.assertEqual(self.said("2 +* 3", kind, kind=wrong), "wrong", wrong)
            self.assertEqual(self.said("2 +* 3", kind, **shown_as("5", "", False)), "wrong")
            self.assertEqual(self.said("2 +* 3", kind, kind=kind, entry="2 + 3"), "wrong")
            self.assertEqual(self.said("2 +* 3", kind, kind=kind, link="2 × 3"), "wrong")

    def test_the_start_of_something_valid_is_no_nonsense(self):
        for kind, status in (("unfinished", "ok"), ("no", "ok"), ("pardon", "wrong")):
            self.assertEqual(self.said("2 + sin", typed.NOT_PARDON, kind=kind), status)
        self.assertEqual(self.said("2 + sin", typed.NOT_PARDON, kind="unfinished", entry="2 + sin("), "wrong")

    def test_what_means_something_is_read(self):
        pari = Pari()
        self.addCleanup(pari.close)
        for kind in typed.UNREAD:
            self.assertEqual(verdict_on(pari, "2 + 3", 5, {"kind": kind}).what[:7], "reading")

    def test_both_notations_of_what_is_not_acted_on_yet_say_the_same(self):
        case = Case("", "", ("later", ""), "2+3,5!!", "hu", 20, only="notyet")
        for entry, link, status in (
            ("2 + 3,5!!", "2 + 3.5!!", "ok"),
            ("2 + 3,5!!", "2 − 3.5!!", "wrong"),
            ("floor(gyök(3; 2,5))", "floor(root(3; 2.5))", "ok"),
            ("floor(gyök(5", "floor(gyök(5", "ok"),  # what is not understood comes back as it was typed
        ):
            with self.subTest(entry=entry, link=link):
                self.assertEqual(judge(case, {"kind": "notyet", "entry": entry, "link": link}, None).status, status)

    def test_a_space_without_width_is_nothing_or_refused(self):
        for text, at, nothing in (
            ("2e-3", 2, True),
            ("2e-3", 3, True),
            ("2e23", 1, False),
            ("2e23", 2, False),
            ("log105", 5, False),
            ("log2(8)", 4, True),
            ("log2(8)", 3, False),
            ("log(2;8)", 6, False),
            ("log(2; 8)", 6, True),
            ("√2", 0, True),
            ("√2", 1, False),
            ("√2", 2, True),
            ("sin\u2061π", 3, True),
            ("sinπ", 3, False),
            ("20%π", 3, False),
            ("|−2|x", 4, True),
            ("2 ≤ 3", 2, True),
            ("2<3", 1, True),
            ("2\u2060\u200b+3", 1, True),
            ("2\u2060\u200b3", 1, False),
            ("2\u20623", 1, False),
            ("（2＋3）", 2, True),
            ("2⁄3", 1, True),
            ("2\u2060\u200b–3", 1, True),
            ("2–\u200b3", 2, True),
        ):
            with self.subTest(text=text, at=at):
                self.assertEqual(typed.goes_unseen(text, at), nothing)
        rng = random.Random("sprinkled")
        kinds = collections.Counter(only for text, _, only in (typed.entry(rng, "en", lambda: "2") for _ in range(4000)) if "\u200b" in text)
        self.assertGreater(min(kinds[""], kinds["pardon"]), 60)

    def test_no_text_ends_behind_a_sign_that_cannot_be_seen(self):
        """What the invisible times waits for is not promised, unlike what a written one does."""
        rng = random.Random("cut")
        texts = [typed.entry(rng, "en", lambda: "2\u20623") for _ in range(3000)]
        self.assertGreater(sum(text == "2" for text, *_ in texts), 20)
        self.assertFalse([text for text, *_ in texts if text.endswith("\u2062")])

    def test_they_are_asked(self):
        """In a run of all families and by themselves, of every sort."""
        batch_of = Trouble.whole_tool(self).batch_of
        some = [c for i in range(20) for c in batch_of("typed", i)[0]]
        self.assertIn(sum(c.family == "typed" for c in some), range(50, 200))
        self.assertFalse([c for i in range(5) for c in batch_of("typed", i, True)[0] if c.family == "typed"])
        alone = collections.Counter(c.only for i in range(5) for c in batch_of("typed", i, only="typed")[0])
        self.assertGreater(min(alone[k] for k in ("", "notyet", "pardon", "unfinished", typed.NOT_PARDON)), 5)

    def test_only_what_is_deep_may_be_too_deep(self):
        """`much` for what the document promises to read is a refusal like any other."""
        pari = Pari()
        self.addCleanup(pari.close)
        for open_, middle, close, times, status in (
            ("(", "1", ")", 200, "wrong"),
            ("(", "1", ")", 201, "shrug"),
            ("√(1 + ", "1", ")", 66, "wrong"),  # a bracket, a root and a sum each
            ("√(1 + ", "1", ")", 67, "shrug"),
            ("", "1", " + 1", 500, "wrong"),
            ("", "7", " mod 9 × 2", 300, "wrong"),
        ):
            with self.subTest(text=open_ + middle + close, times=times):
                self.assertEqual(verdict_on(pari, open_ * times + middle + close * times, 5, {"kind": "much"}).status, status)
        cut = "1 ÷ (1 + " * 150
        self.assertEqual((self.said(cut, "unfinished", kind="much"), self.said("(2 + 3", "unfinished", kind="much")), ("ok", "wrong"))

    def test_a_letter_after_a_function_without_brackets_belongs_to_it(self):
        loose = re.compile(r"ln \S+[ ·*×⋅\u00a0\u202f\u2009]*[ay]")
        for text in ("ln(3) × a", "ln(0) × a^2", "ln(π) × a × 7", "ln(0) × y!", "ln(3) × a ÷ 2"):
            for i in range(300):
                written = spelling.spell(read_plain(text), random.Random(i), "en", 1)
                if re.match(r"ln [^(\[{]", written, re.I) and loose.match(written.lower()):
                    self.assertRegex(written, "[*×·⋅]", text)

    def test_links_have_one_language(self):
        pari = Pari()
        self.addCleanup(pari.close)
        tree = read_plain("root(3; 7)")
        true = truth(tree, 5, pari)
        for locale, entry, link, status in (
            ("en", "root(3; 7)", "root(3; 7)", "ok"),
            ("hu", "gyök(3; 7)", "root(3; 7)", "ok"),
            ("hu", "gyök(3; 7)", "gyök(3; 7)", "wrong"),
            ("en", "gyök(3; 7)", "root(3; 7)", "wrong"),
            ("hu", "root(3; 7)", "root(3; 7)", "wrong"),
        ):
            case = Case("", "", tree, entry, locale, 5)
            said = {**right_reply(case, true), "entry": entry, "link": link}
            with self.subTest(locale=locale, entry=entry, link=link):
                self.assertEqual(judge(case, said, true).status, status)


class WithMoreBudget(unittest.TestCase):
    """The same entry with a larger budget: an `over` may end, digits may be added, and nothing else may change."""

    OVER, CANT, HUGE = {"kind": "over"}, {"kind": "cant"}, shown_as("", "", huge={"last": "7" * 20})
    MAY = [
        (OVER, CANT),
        (OVER, shown_as("1", "5", False)),
        (CANT, CANT),
        (shown_as("0", "333"), shown_as("0", "33333")),
        (HUGE, HUGE | {"huge": {"last": "7" * 20, "count": "2000000"}}),
    ]
    MAY_NOT = [
        (CANT, OVER),
        (CANT, {"kind": "true"}),
        ({"kind": "much"}, shown_as("1", "5", False)),
        ({"kind": "true"}, {"kind": "false"}),
        (shown_as("0", "00000"), shown_as("3", "12345", e=-900)),
        (shown_as("0", "00000"), shown_as("0", "", False)),
        (shown_as("0", "50000"), shown_as("0", "49999")),
        (shown_as("0", "33333"), shown_as("0", "333")),
        (shown_as("0", "33333"), shown_as("0", "33333", False)),
        (shown_as("0", "333"), shown_as("0", "33333", False)),
        (shown_as("0", "333", False), shown_as("0", "33333", False)),
        (shown_as("0", "5", False), shown_as("0", "50000")),
        (shown_as("0", "33333"), shown_as("0", "33333", sign="−")),
        (shown_as("1", "41421"), shown_as("1", "41421", exact="√2")),
        (shown_as("1", "41421", exact="√2"), shown_as("1", "41421")),
        (HUGE, HUGE | {"huge": {"last": "8" * 20}}),
        (HUGE | {"huge": {"last": "7" * 20, "count": "2000000"}}, HUGE),
        (HUGE, {"kind": "much"}),
        (CANT | {"entry": "1"}, CANT | {"entry": "2"}),
    ]

    def test_only_an_over_may_end(self):
        for pairs, fine in ((self.MAY, True), (self.MAY_NOT, False)):
            for a, b in pairs:
                with self.subTest(a=a, b=b):
                    self.assertEqual(grown(a, b) == "", fine)

    def test_a_calculator_that_gives_up_too_early_is_found(self):
        """`1` is always answered, `2` only with the larger budgets, and at `3` it gives up without saying that the budget was why."""
        fake = "import sys\nfor line in sys.stdin: print('{\"kind\": \"%s\"}' % (['true', 'over', 'cant'] if int(sys.argv[3]) < 1000 else ['true'] * 3)[int(line) - 1], flush=True)"
        tool = Trouble.whole_tool(self)
        cases = [Case(f"line {n}", "listed", read_plain(n), n, "en", 5) for n in "123"]
        tally, failures, _ = tool.on_budgets(argparse.Namespace(engine=[sys.executable, "-c", fake], budgets=[10, 100, 1000, 10**10]), cases)
        self.assertEqual([(f["name"], f["budget"], f["what"]) for f in failures], [("line 3", "100 and 1000", "cant, with more budget true")])
        self.assertEqual((tally["ok", "listed"], tally["wrong", "listed"]), (2, 1))
        control = "an `over` that says `cant`"
        self.assertEqual((tally["caught", control], tally["missed", control]), (2, 0))  # `2` is `over` twice


class NextToRoundNumbers(unittest.TestCase):
    """What may be shown of a value that the calculator cannot tell from a number that ends."""

    ZEROS, MINUS_ZEROS, ONE = ("", "0"), ("−", "0"), ("", "1")
    SHOWN = [
        ("ln(1 − 10^(−1100))", 30, ZEROS, "ok"),
        ("ln(1 − 10^(−1100))", 30, MINUS_ZEROS, "wrong"),
        ("ln(1 − 10^(−1100))", 300, ZEROS, "wrong"),  # its first digit is less than a thousand places behind
        ("ln(1 + 10^(−1100))", 30, ZEROS, "ok"),
        ("ln(1 + 10^(−1100))", 30, MINUS_ZEROS, "wrong"),
        ("sin(1)^2 + cos(1)^2 − 1", 30, ZEROS, "ok"),
        ("sin(1)^2 + cos(1)^2 − 1", 30, MINUS_ZEROS, "wrong"),
        ("cos(10^(−600))", 30, ONE, "ok"),
        ("cos(10^(−400))", 30, ONE, "wrong"),
        ("2 − √(4 − 10^(−2000))", 30, ZEROS, "wrong"),
        ("(√2 + √3 + √5) × 10^(−2000)", 30, ZEROS, "wrong"),
        ("1 − (" + " + ".join(f"√{p}" for p in (2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41)) + ") × 10^(−2000)", 30, ONE, "wrong"),
        ("1 − " + "√(2 + " * 7 + "√2" + ")" * 7 + " × 10^(−2000)", 30, ONE, "wrong"),
        ("1 − " + "√(2 + " * 8 + "√2" + ")" * 8 + " × 10^(−2000)", 30, ONE, "wrong"),
        ("√(2 + " * 8 + "√2" + ")" * 8 + " × 10^(−2000)", 30, ZEROS, "wrong"),
        ("1.5^(10^(−2000))", 30, ONE, "ok"),
        ("0.5^(10^(−2000))", 30, ONE, "wrong"),
        ("1 ÷ 1.5^(10^(−2000))", 30, ONE, "wrong"),
        ("0.5^(10^(−2000)) + 1.5^(10^(−2000)) − 1", 30, ONE, "wrong"),
        ("1.5^(1 ÷ 7) × 10^(−2000)", 30, ZEROS, "wrong"),
        ("1 ÷ 10^2000", 30, ZEROS, "wrong"),
        # however the exponent is written: a tower, a sum, a product, a factorial, a quotient, a root of a square
        ("1 − 1 ÷ 2^2^2^4", 20, ONE, "wrong"),
        ("1 − 1 ÷ 10^(10^(2 + 2))", 20, ONE, "wrong"),
        ("1 − 1 ÷ 2^(3 × 7^4)", 20, ONE, "wrong"),
        ("1 − 1 ÷ 2^((2^3)!)", 20, ONE, "wrong"),
        ("1 − 1 ÷ 2^(3^(2^3 ÷ 4 × 5))", 20, ONE, "wrong"),
        ("1 − 1 ÷ 3^√(10^8)", 20, ONE, "wrong"),
        ("1 ÷ 2^2^2^4", 20, ZEROS, "wrong"),
        ("1 − 1 ÷ 2^(3 × 7^4 + sin(π))", 20, ONE, "ok"),
        ("1 − 1 ÷ 2^(√2^√2 × 10^4)", 20, ONE, "ok"),
        # small by its size, and not because something cancels: the first digit is due as far as numbers are followed
        ("1 ÷ π^(10^9)", 20, ZEROS, "wrong"),
        ("1 ÷ π^(4 × 10^11)", 20, ZEROS, "wrong"),
        ("1 ÷ π^(4.1 × 10^11)", 20, ZEROS, "ok"),
        ("sin(1) × exp(−10^6)", 20, ZEROS, "wrong"),
        ("sin(1) × exp(−4.7 × 10^11)", 20, ZEROS, "ok"),
        ("2 ÷ (π − 5 × 205022!)", 20, ZEROS, "wrong"),
        ("√2 ÷ 9^9^9", 20, ZEROS, "wrong"),
        ("sin(1) × 10^(−5000)", 20, ZEROS, "wrong"),
        ("1 ÷ √(3^3789381 + π)", 20, ZEROS, "wrong"),
        ("exp(−10^6) − exp(−10^6 − 1)", 20, ZEROS, "wrong"),
        ("1 − cos(10^(−600))", 20, ZEROS, "ok"),
        ("(sin(1)^2 + cos(1)^2 − 1) ÷ π^(10^3)", 20, ZEROS, "ok"),
        ("1 − sin(1) × 10^(−4000)", 20, ONE, "ok"),
        ("sinh(2 ÷ 7^2000)", 20, ZEROS, "wrong"),
        ("sinh(10^(−1500))", 20, ZEROS, "wrong"),
        ("−sinh(0.3^2010)", 20, ZEROS, "wrong"),
        ("sinh(π ÷ 7^2000)", 20, ZEROS, "wrong"),
        ("sinh(10^(−500)) − 10^(−500)", 20, ZEROS, "ok"),
        # the hyperbolic tangent is short of 1, whatever large number it is of
        ("tanh(9^9^9)", 20, ONE, "wrong"),
        ("tanh(10^10^12)", 20, ONE, "wrong"),
        ("tanh(π × 10^6)", 20, ONE, "wrong"),
        ("tanh(−9^9^9)", 20, ("−", "1"), "wrong"),
        ("−tanh(9^9^9)", 20, ("−", "1"), "wrong"),
        ("1 ÷ tanh(9^9^9)", 20, ONE, "ok"),
        ("tanh(1.5 + 10^(−1300)) ÷ tanh(1.5)", 20, ONE, "ok"),
    ]

    UNPROVEN = [  # numbers of fractions and roots a hair from a round one, on a side for which no proof is promised
        ("1 − (" + " + ".join(f"√{p}" for p in (2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41)) + ") × 10^(−2000)", True),
        ("1 − " + "√(2 + " * 8 + "√2" + ")" * 8 + " × 10^(−2000)", True),
        ("1 − (" + " + ".join(f"√{n * n}" for n in range(2, 15)) + ") × 10^(−2000)", False),  # thirteen roots that are none
        ("0.5^(10^(−2000)) + 1.5^(10^(−2000)) − 1", True),
        ("(10^10^7 − 7 × 10^6000000) ÷ (10^10^7 + 3)", True),
        ("(9^9^9 ÷ (9^9^9 + 1))^(10^10010)", True),
        ("−(9^9^9 ÷ (9^9^9 + 1))^(10^10010)", True),
        ("((10^30000000 − 3) ÷ (10^30000000 + 7))^40 × (1 − 1 ÷ 10^800000)", True),
        ("√(1 − 1 ÷ (10^1500000 − 9))", True),
        ("√((9^9^9 ÷ (9^9^9 + 1))^3)", True),
        ("1 − " + "√(2 + " * 7 + "√2" + ")" * 7 + " × 10^(−2000)", False),
        ("(9^9^9 ÷ (9^9^9 + 1))^7000", False),
        ("(10^10^7 − 7 × 10^4000000) ÷ (10^10^7 + 3)", False),
        ("√(1 − 1 ÷ (10^1200000 − 9))", False),
        ("(9^9^9 ÷ (9^9^9 + 1))^7 − 1 ÷ 3", False),  # nothing round is near
        ("cos(10^(−600))", False),
    ]

    def test_a_number_without_a_function_is_never_shown_on_a_side_that_is_not_proven(self):
        pari = Pari()
        self.addCleanup(pari.close)
        for text, unproven in self.UNPROVEN:
            case = Case("", "", read_plain(text), text, "en", 20)
            true, asked = truth(case.tree, 20, pari), {"entry": text, "link": text}
            with self.subTest(entry=text):
                self.assertEqual(judge(case, {**asked, "kind": "much"}, true).status, "shrug" if unproven else "wrong")
                if unproven:
                    rounded = shown_as("1", "0" * 20, sign="−" if text[0] == "−" else "")
                    self.assertEqual(judge(case, {**asked, **rounded}, true).status, "wrong")

    def test_only_what_is_near_enough(self):
        pari = Pari()
        self.addCleanup(pari.close)
        for text, digits, (sign, whole), status in self.SHOWN:
            case = Case("", "", read_plain(text), text, "en", digits)
            said = shown_as(whole, "0" * digits, sign=sign, entry=text, link=text)
            with self.subTest(entry=text, digits=digits, sign=sign):
                verdict = judge(case, said, truth(case.tree, digits, pari))
                self.assertEqual(verdict.status, status, verdict.what)
                self.assertTrue(status == "ok" or verdict.what.startswith(("digits", "more", "sign")), verdict.what)

    def test_a_quotient_has_its_side_as_far_as_a_proof_is_promised(self):
        pari = Pari()
        self.addCleanup(pari.close)
        for text, said, wrong in (
            ("2 ÷ (10^2100000 + 7)", shown_as("2", "0" * 20, e=-2100000), "digits"),
            ("−2 ÷ (10^2100000 + 7)", shown_as("2", "0" * 20, sign="−", e=-2100000), "digits"),
            ("2 ÷ (10^2499990 + 7)", shown_as("2", "0" * 20, e=-2499990), "digits"),
            ("2 ÷ (10^2500010 + 7)", shown_as("2", "0" * 20, e=-2500010), "digits"),
            ("2 ÷ (10^2100000 + 7)", shown_as("1", "9" * 20, e=-2100000), ""),
            ("3 × 9^(9^9) ÷ (9^(9^9) + 1)", shown_as("3", "0" * 20), "digits"),
            ("3 × 9^(9^9) ÷ (9^(9^9) + 1)", shown_as("3", "0" * 19 + "1"), "digits"),
            ("(10^10^7 − 7 × 10^4000000) ÷ (10^10^7 + 3)", shown_as("1", "0" * 20), "digits"),
            ("(10^10^7 − 7 × 10^6000000) ÷ (10^10^7 + 3)", shown_as("1", "0" * 20), "digits"),
            ("(10^10^7 − 7 × 10^6000000) ÷ (10^10^7 + 3)", shown_as("1", "0" * 19 + "1"), "digits"),
            ("3 × 9^(9^9) ÷ (9^(9^9) + 1)", shown_as("2", "9" * 20), ""),
            ("(9^9^9 ÷ (9^9^9 + 1))^2", shown_as("0", "9" * 20), ""),
            ("(9^9^9 ÷ (9^9^9 + 1))^2", shown_as("1", "0" * 20), "digits"),
            ("(10^8000000 ÷ (10^8000000 + 2))^2", shown_as("1", "0" * 20), "digits"),
            ("(2^(9^9) ÷ (2^(9^9) + 1))^3", shown_as("1", "0" * 20), "digits"),
            ("−(9^9^9 ÷ (9^9^9 + 1))^2", shown_as("1", "0" * 20, sign="−"), "digits"),
            ("(9^9^9 ÷ (9^9^9 + 1))^7000", shown_as("1", "0" * 20), "digits"),
            ("1 ÷ ((9^9^9 + 1) ÷ 9^9^9)^2", shown_as("1", "0" * 20), "digits"),
            ("((10^10^7 − 7 × 10^6000000) ÷ (10^10^7 + 3))^2", shown_as("1", "0" * 20), "digits"),
            ("(1 − 1 ÷ 9^9^9)^2", shown_as("1", "0" * 20), "digits"),
            ("(9^9^9 ÷ (9^9^9 + 1))^(10^9990)", shown_as("1", "0" * 20), "digits"),
            ("(9^9^9 ÷ (9^9^9 + 1))^(10^10010)", shown_as("1", "0" * 20), "digits"),
            ("(9^9^9 ÷ (9^9^9 + 1))^(10^10010)", shown_as("0", "9" * 20), ""),
            ("(9^9^9 ÷ (9^9^9 + 1))^2 × 5", shown_as("5", "0" * 20), "digits"),  # of a product nothing like it is promised
            ("−1 ÷ (1 + 9 ÷ 10^8000000)^2", shown_as("1", "0" * 20, sign="−"), "digits"),
            ("−1 ÷ (1 + 9 ÷ 10^8000000)^2", shown_as("0", "9" * 20, sign="−"), ""),
            ("(9^9^9 ÷ (9^9^9 + √81))^7", shown_as("1", "0" * 20), "digits"),
            ("((10^5000000 − 1) ÷ (10^5000000 + 8))^40", shown_as("1", "0" * 20), "digits"),
            ("((10^5000000 + 8) ÷ (10^5000000 − 1))^40", shown_as("0", "9" * 20), "digits"),
            ("(10^800000 ÷ (10^800000 + 3)) × (10^900000 ÷ (10^900000 − 7))", shown_as("1", "0" * 20), "digits"),
            ("(10^900000 ÷ (10^900000 + 3)) × (10^800000 ÷ (10^800000 − 7))", shown_as("0", "9" * 20), "digits"),
            ("(10^9000 ÷ (10^9000 + 3))^150 × (10^800000 ÷ (10^800000 − 7))", shown_as("1", "0" * 20), "digits"),
            ("(9^9^9 ÷ (9^9^9 + 3))^150 × (10^9000000 ÷ (10^9000000 − 7))", shown_as("0", "9" * 20), "digits"),
            # of what is no power a proof is promised, and only as far as five million digits
            ("((10^30000000 − 3) ÷ (10^30000000 + 7))^40 × (1 − 1 ÷ 10^800000)", shown_as("1", "0" * 20), "digits"),
            ("((10^30000000 − 3) ÷ (10^30000000 + 7))^40 × (1 − 1 ÷ 10^800000)", shown_as("0", "9" * 20), ""),
            ("((10^30000000 − 3) ÷ (10^30000000 + 7))^40 × (1 + 1 ÷ 10^800000)", shown_as("0", "9" * 20), "digits"),
            ("1 ÷ (((7^1910611 + 3) ÷ (7^1910611 − 3))^109 ÷ ((9^9^9 + 7) ÷ (9^9^9 − 4))^18)", shown_as("1", "0" * 20), "digits"),
            ("1 ÷ (((7^19106 + 3) ÷ (7^19106 − 3))^109 ÷ ((7^10000 + 7) ÷ (7^10000 − 4))^18)", shown_as("0", "9" * 20), "digits"),
            ("((1 + 5 ÷ 12^200669)^63)^3 × (1 − 11 ÷ 3^379615)^(28 ÷ 5)", shown_as("1", "0" * 20), "digits"),
            ("((1 + 5 ÷ 12^2006)^63)^3 × (1 − 11 ÷ 3^3796)^(28 ÷ 5)", shown_as("1", "0" * 20), "digits"),
            ("root(35; (3^655556 − 7) ÷ (3^655556 + 5)) − 1", shown_as("0", "0" * 20), "digits"),
            ("√((3^2255556 − 7) ÷ (3^2255556 + 5)) − 1", shown_as("0", "0" * 20), "digits"),
            ("1 − ((3^30000000 − 3) ÷ (3^30000000 + 7))^40", shown_as("0", "0" * 20), ""),
            ("1 − ((3^30000000 − 3) ÷ (3^30000000 + 7))^40", shown_as("9", "12998613927958481189", e=-14313636), ""),
            ("1 − ((3^30000000 − 3) ÷ (3^30000000 + 7))^40", shown_as("9", "12998613927958481189", e=-14313636, sign="−"), "digits"),
            ("1 − ((3^300000 − 3) ÷ (3^300000 + 7))^4", shown_as("0", "0" * 20), "digits"),
            ("tanh(3 × 10^(−1300))", shown_as("3", "0" * 20, e=-1300), ""),
            ("tanh(−10^(−1553))", shown_as("1", "0" * 20, sign="−", e=-1553), ""),
            ("√(9^9^9 ÷ (9^9^9 + 1))", shown_as("1", "0" * 20), "digits"),
            ("root(3; 1 − 1 ÷ 9^9^9)", shown_as("1", "0" * 20), "digits"),
            ("√(1 − 1 ÷ (10^1200000 − 9))", shown_as("1", "0" * 20), "digits"),
            (
                "√(1 − 1 ÷ (10^1500000 − 9))",
                shown_as("1", "0" * 20),
                "digits",
            ),  # numbers written out, and twice as long when compared without the root
            ("√(1 − 1 ÷ (10^1500000 − 9))", shown_as("0", "9" * 20), ""),
            ("√(1 − 1 ÷ (10^1500000 − 9))", shown_as("1", "0" * 19 + "1"), "digits"),
            ("√((9^9^9 ÷ (9^9^9 + 1))^3)", shown_as("1", "0" * 20), "digits"),  # nor of a power with millions of digits under a root
            ("(9^9^9 ÷ (9^9^9 + 1))^(3 ÷ 2)", shown_as("1", "0" * 20), "digits"),
            ("1 ÷ 10^1000000", shown_as("1", "", False, e=-1000000), ""),
            ("1 ÷ 10^1000000", shown_as("1", "0" * 20, e=-1000000), "more"),
            ("1 ÷ 10^1000000", shown_as("2", "", False, e=-1000000), "digits"),
            ("1 ÷ 10^1000000", shown_as("1", "", False, e=-999999), "digits"),
            ("0.1^(10^9)", shown_as("7", "", False, e=-123456), "digits"),
            ("1 ÷ 10^(2^53)", shown_as("9", "9" * 20, e=-(2**53) - 1), "digits"),
        ):
            case = Case("", "", read_plain(text), text, "en", 20)
            with self.subTest(entry=text, said=said["int"]):
                verdict = judge(case, {**said, "entry": text, "link": text}, truth(case.tree, 20, pari))
                self.assertTrue(verdict.what.startswith(wrong) if wrong else verdict.status == "ok", (verdict.status, verdict.what))

    def test_an_exact_form_is_there_beside_long_factorials(self):
        pari = Pari()
        self.addCleanup(pari.close)
        for text, what in (("205022! ÷ 205024!", "exact: missing"), ("200000! ÷ 200002!", "exact: missing"), ("205023! ÷ 205025!", "exact: missing")):
            case = Case("", "", read_plain(text), text, "en", 20)
            true = truth(case.tree, 20, pari)
            with self.subTest(entry=text):
                self.assertIn(what, judge(case, shown_as("0", reply(true.outcome, 20)["frac"], entry=text, link=text), true).what)


def verdict_on(pari, text, digits, said):
    case = Case("", "", read_plain(text), text, "en", digits)
    return judge(case, {"entry": text, "link": text, **said}, truth(case.tree, digits, pari))


class PowersNextToOne(unittest.TestCase):
    """What is next to 1 is on its side of it in every power, and a calculator that works that out can lose it at any length."""

    def test_every_length_and_every_power_is_met(self):
        met = collections.Counter()
        for i in range(3000):
            _, tree, _ = entries.entry(random.Random(f"next to one:{i}"), 20, "next to one")
            for t in walk(tree):
                if t[0] == "pow" and t[1][0] not in ("num", "fact") and (n := with_mpmath.as_fraction(t[2])) is not None and 1 < abs(n) <= 200:
                    met[int(gmpy2.log2(abs(n))), len(str(round(reasons.longest(t[1]))))] += 1
        for octave, figures in itertools.product(range(1, 7), range(4, 9)):  # from a thousand to a hundred million digits
            with self.subTest(powers=f"from {2**octave}", digits=f"of {figures} figures"):
                self.assertGreater(met[octave, figures], 5)

    def test_a_first_estimate_is_the_value(self):
        """Compared with fractions, where all numbers are short enough for them: what it says of the side, the size and the first digits."""
        rng, told = random.Random("estimate"), 0
        for _ in range(1000):
            exact, tree = gmpy2.mpq(1), None
            for _ in range(rng.randint(1, 3)):
                a, n, (p, q) = 10 ** rng.randint(3, 40), rng.randint(2, 60) * rng.choice([1, 1, -1]), rng.sample(range(-9, 10), 2)
                exact *= gmpy2.mpq(a + p, a + q) ** n
                part = ("pow", ("div", num(a + p), num(a + q)), num(n) if n > 0 else ("neg", num(-n)))
                tree = ("mul", tree, part) if tree else part
            ev = with_mpmath.Evaluator(200, False)
            if side := ev.side_of_one(tree):
                told += 1
                self.assertEqual(side[:2], (1, gmpy2.sign(exact - 1)), plain(tree))
                self.assertLess(abs(exact - 1), gmpy2.mpq(*map(int, with_mpmath.lib.to_rational(side[2].hi))), plain(tree))
            if apart := ev.short_of_one(tree, num(1)):
                low, high = (gmpy2.mpq(*map(int, with_mpmath.lib.to_rational(end))) for end in (apart.lo, apart.hi))
                self.assertTrue(low <= exact - 1 <= high, plain(tree))
        self.assertGreater(told, 800)

    def test_the_references_know_the_side(self):
        known = collections.Counter()
        for i in range(200):
            _, tree, never = entries.entry(random.Random(f"next to one:{i}"), 20, "next to one")
            outcome = with_mpmath.answer(tree, 20)
            known[outcome.kind] += 1
            with self.subTest(entry=plain(tree)[:200]):
                self.assertNotIn(outcome.kind, never)
        self.assertLess(known["unsure"], 20, known)
        self.assertGreater(min(known["number"], known["true"], known["false"]), 20, known)

    def test_the_mixture_has_them(self):
        """A thousand entries in a run of a hundred thousand meet every length and power a few times."""
        for family in ("next to one", "barely beside one", "any size"):
            self.assertGreater(entries.WEIGHTS[family] / sum(entries.WEIGHTS.values()), 0.008)

    def test_what_is_barely_beside_one_is_met_where_looking_ends(self):
        """By powers of π, e, roots and logarithms, whose difference from 1 begins about a thousand places behind the last one asked for."""
        powers, near, sides = set(), 0, collections.Counter()
        for i in range(4000):
            _, tree, never = entries.entry(random.Random(f"barely:{i}"), 20, "barely beside one")
            powers |= {abs(int(n[1])) for t in walk(tree) if t[0] == "pow" and (n := t[2][1] if t[2][0] == "neg" else t[2])[0] == "num" and not n[2]}
            if i < 1500 and tree[0] != "rel" and (apart := with_mpmath.answer(("sub", tree, num(1)), 5)).kind == "number":
                near += -1100 < apart.e < -900
            if i < 300 and never:
                outcome = with_mpmath.answer(tree, 20)
                sides[outcome.kind] += 1
                with self.subTest(entry=plain(tree)):
                    self.assertNotIn(outcome.kind, never)
        self.assertGreater(len(powers & set(range(2, 201))), 150)
        self.assertGreater(near, 100)
        self.assertGreater(min(sides["true"], sides["false"]), 20, sides)


class TheOtherSide(unittest.TestCase):
    """A round number is shown, and the value is known to lie on its other side: where the document allows that, each such entry is named all the same."""

    ROUND, NOTHING = "round number shown, truth on the other side", "zeros shown, truth has a first digit"
    SAID = [  # an entry, what is said to it with 20 digits, and the list it belongs in
        ("√(1 ÷ (1 + (10^32 × π)^(−32)))", shown_as("1", "0" * 20), ROUND),
        ("√(1 ÷ (1 + (10^32 × π)^(−32)))", shown_as("0", "9" * 20), ""),
        ("cos(10^(−600))", shown_as("1", "0" * 20), ROUND),
        ("−3 × cos(10^(−600))", shown_as("3", "0" * 20, sign="−"), ROUND),
        ("cosh(10^(−600))", shown_as("1", "0" * 20), ""),  # it is above 1, so these are its digits
        ("10^(−3000) × cos(10^(−600))", shown_as("1", "0" * 20, e=-3000), ROUND),
        ("sin(1)^2 + cos(1)^2 − 1 + 10^(−2000)", shown_as("0", "0" * 20), NOTHING),
        ("1 − ((3^30000000 − 3) ÷ (3^30000000 + 7))^40", shown_as("0", "0" * 20), NOTHING),
    ]

    def referee(self, entry, said):
        class Fake:
            budget, command, took = None, [], [0]

            def is_late(self, seconds):
                return False

        referee = Trouble.whole_tool(self).Referee(Fake(), 0)
        self.addCleanup(referee.pari.close)
        referee.one(Case("a:0:7", "hair", read_plain(entry), entry, "en", 20), {"entry": entry, "link": entry, **said}, 0)
        return referee

    def test_each_is_right_and_named(self):
        for entry, said, sort in self.SAID:
            with self.subTest(entry=entry, said=str(said)):
                tally = self.referee(entry, said).tally
                named = [json.loads(what) for (key, what) in tally if key == "other side"]
                self.assertEqual((tally["ok", "hair"], [n["sort"] for n in named]), (1, [sort] if sort else []), tally)
                if sort:
                    self.assertEqual((named[0]["name"], named[0]["entry"], named[0]["digits"]), ("a:0:7", plain(read_plain(entry)), 20))

    def test_how_far_it_is_away_is_told(self):
        for entry, sign, e in (("√(1 ÷ (1 + (10^32 × π)^(−32)))", "−", -1041), ("cos(10^(−600))", "−", -1201)):
            (what,) = [what for (key, what) in self.referee(entry, shown_as("1", "0" * 20)).tally if key == "other side"]
            apart = json.loads(what)["apart"]
            with self.subTest(entry=entry):
                self.assertEqual((apart["sign"], apart["e"]), (sign, e))

    def test_the_run_ends_with_their_number_and_stays_green(self):
        tool = Trouble.whole_tool(self)
        names = [json.dumps({"sort": self.ROUND, "entry": f"cos({i})", "name": f"{i}", "digits": 5, "apart": {}, "why": ""}) for i in range(300)]
        tally = collections.Counter({("asked", "hair"): 1000, ("ok", "hair"): 1000, ("present", "PARI"): 1, **{("other side", n): 1 for n in names}})
        with tempfile.NamedTemporaryFile("r", suffix=".json") as out, contextlib.redirect_stdout(io.StringIO()) as said:
            given = argparse.Namespace(list=None, seed="", family=None, unaided=False, tries=0, shrugs=50, json=out.name)
            self.assertEqual(tool.report(given, tally, [], [], 1), 0)
            found = json.load(out)
        self.assertEqual(len(found["other side"]), 300)
        self.assertFalse([key for key, *_ in found["tally"] if key == "other side"])
        self.assertIn(f"300 times: {self.ROUND}", said.getvalue()[-600:])


class EverySize(unittest.TestCase):
    """A number that no entry ever has is a number that is never tried: exponents from 21 to 99 once hid a false digit."""

    def test_every_number_and_every_length_is_drawn(self):
        rng = random.Random("sizes")
        drawn = collections.Counter(entries.size(rng, 1, 200) for _ in range(40_000))
        self.assertEqual((min(drawn), max(drawn)), (1, 200))
        self.assertEqual([n for n in range(1, 201) if drawn[n] < 5], [])
        lengths = collections.Counter(entries.size(rng, 1, 2**26).bit_length() for _ in range(40_000))
        self.assertGreater(min(lengths[n] for n in range(1, 27)), 800, lengths)

    def test_the_limits_of_calculators_are_drawn_more_often(self):
        rng = random.Random("limits")
        drawn = collections.Counter(entries.size(rng, 1, 2**26) for _ in range(40_000))
        for n in (31, 32, 63, 64, *(2**k + d for k in (21, 22, 24, 25) for d in (-1, 0, 1))):
            with self.subTest(number=n):
                self.assertGreater(drawn[n], 50)

    def test_any_number_of_digits_is_asked_for(self):
        tool, rng = Trouble.whole_tool(self), random.Random("digits")
        asked = collections.Counter(tool.digits_asked(rng, None) for _ in range(40_000))
        self.assertEqual([n for n in range(101) if not asked[n]], [])
        self.assertGreater(len(asked), 600)
        self.assertGreater(min(asked[n] for n in (31, 32, 63, 64)), 200)
        self.assertGreater(len({tool.batch_of("digits", i, True)[0][0].digits for i in range(60)}), 25)  # and so they are in a run

    def drawn(self, family, count):
        """By what a number is: its binary digits, and those up to 200 themselves."""
        lengths, small = collections.defaultdict(collections.Counter), collections.defaultdict(set)
        for i in range(count):
            _, tree, _ = entries.entry(random.Random(f"every size:{i}"), 20, family)
            for t in set(walk(tree)):
                role = {"pow": "ten" if t[1:2] == (num(10),) else "exponent", "fact": "factorial"}.get(
                    t[0], "root" if t[:2] == ("call", "root") else None
                )
                n = t[1] if role == "factorial" else t[2] if role else None
                n = n[1] if n and n[0] == "neg" else n
                for part in n[1:] if n and n[0] == "div" else (n,):
                    if part and part[0] == "num" and not part[2]:
                        lengths[role][abs(int(part[1])).bit_length()] += 1
                        small[role].add(abs(int(part[1])))
        return lengths, small

    def test_the_family_puts_them_everywhere(self):
        lengths, small = self.drawn("any size", 12_000)
        for role in ("exponent", "ten", "root", "factorial"):
            with self.subTest(role=role):
                self.assertGreater(min(lengths[role][n] for n in range(2, 26)), 5, lengths[role])
                self.assertGreater(len(small[role] & set(range(2, 201))), 150)

    def test_the_mixture_has_every_exponent_up_to_200(self):
        lengths, small = self.drawn(None, 30_000)
        self.assertLess(len(set(range(2, 201)) - small["exponent"]), 20)  # by chance some 10 of them, and some 30 without the sizes


class AllThatIsPromised(unittest.TestCase):
    """A calculator that says less than the document promises is as wrong as one that says something else."""

    FIFTY = "4142135623730950488016887242096980785696718753769480"[:50]
    DIGITS = [
        ("√2", 50, shown_as("1", FIFTY, exact="√2"), ""),
        ("√2", 50, shown_as("1", "4", exact="√2"), "form: 1 digits"),
        ("π", 50, shown_as("3", "", exact="π"), "form: 0 digits"),
        ("sin(π ÷ 6)", 20, shown_as("0", "5", False), ""),
        ("sin(π ÷ 6)", 20, shown_as("0", "5"), "form: 1 digits"),
        ("sin(π ÷ 6)", 20, shown_as("0", "5" + "0" * 19), "more: it ends there"),
        ("√8 × √2", 5, shown_as("4", "00000"), "more: it ends there"),
        ("ln(e^2)", 5, shown_as("2", "00000"), "more: it ends there"),
        ("9^9^9^9 − 9^9^9^9 + 5", 5, shown_as("5", "00000"), "more: it ends there"),
        ("sin(1)^2 + cos(1)^2", 5, shown_as("1", "00000"), ""),  # no table and no rule of fractions and roots says that this is 1
        ("10^(−20) × (1 − sin(1) × 10^(−1500))", 5, shown_as("1", "00000", e=-20), ""),  # its places are counted from its first digit
        ("10^(−20) × (1 − sin(1) × 10^(−900))", 5, shown_as("1", "00000", e=-20), "digits: "),
    ]
    FORMS = [  # an entry, an exact form that is right, and those that are its value and will not do
        ("2 ÷ 6", "1/3", ["2/6", "2 ÷ 6", None]),
        ("0.7 ÷ 3", "7/30", ["0.7 ÷ 3", "14/60"]),
        ("√8", "2 √2", ["√8", "√2 × 2", "4 √2 ÷ 2", None]),
        ("∛24", "2 ∛3", ["∛24"]),
        ("∜4", "√2", ["∜4", "4^(1 ÷ 4)"]),
        ("√2 × √3", "√6", ["√2 √3", None]),
        ("√3 ÷ 3 + 1", "(3 + √3) ÷ 3", ["1 ÷ √3 + 1", "(6 + 2 √3) ÷ 6", "1 + √3 ÷ 3 + √3 − √3"]),
        ("1 ÷ (1 + √2)", "√2 − 1", ["1 ÷ (1 + √2)", None]),
        ("1 ÷ (1 + √2 + √3)", "(2 + √2 − √6) ÷ 4", ["1 ÷ (1 + √2 + √3)", None]),
        ("√(3 + 2 × √2)", "1 + √2", ["√(3 + 2 √2)", None]),
        ("π ÷ 3 + π ÷ 6", "π ÷ 2", ["π ÷ 3 + π ÷ 6", "2 π ÷ 4", None]),
        ("1 ÷ π", "1 ÷ π", [None]),
        ("exp(1 ÷ 2)", "e^(1 ÷ 2)", ["exp(1 ÷ 2)", None]),
        ("sin(π ÷ 4)", "√2 ÷ 2", ["sin(π ÷ 4)", "1 ÷ √2", "cos(π ÷ 4)", None]),
        ("atan(2 − √3)", "π ÷ 12", ["atan(2 − √3)", None]),
        ("tan(π ÷ 8)", "√2 − 1", ["√(2 − √2) ÷ √(2 + √2)", "sin(π ÷ 8) ÷ cos(π ÷ 8)", None]),
        ("cos(π ÷ 8)", "√(2 + √2) ÷ 2", ["sin(3 π ÷ 8)", None]),
        ("tan(π ÷ 10)", "√(25 − 10 √5) ÷ 5", ["(√5 sin(2 π ÷ 5)^(−1) − sin(2 π ÷ 5)^(−1)) ÷ 4", None]),
        ("tan(atan(2 ÷ 3) + π)", "2/3", ["tan(atan(2 ÷ 3) + π)"]),
        ("tan(π ÷ 8)", "√2 − 1", ["√(2 − √2) ÷ √(2 + √2)", "√2", "1 − √2", None]),
        ("1 ÷ (1 + √2)", "√2 − 1", ["1 ÷ (1 + √2)", "1 + √2", None]),
        ("1 ÷ (1 + √2 + √3)", "(2 + √2 − √6) ÷ 4", ["1 ÷ (1 + √2 + √3)", None]),
        ("√(2 − √2) ÷ √(2 + √2)", "√2 − 1", [None]),
        ("1 ÷ √(2 + √2)", "√(4 − 2 √2) ÷ 2", ["1 ÷ √(2 + √2)"]),
        ("√(3 + 2 × √2)", "1 + √2", ["√(3 + 2 √2)", None]),
        ("√8 ÷ 3", "2 √2 ÷ 3", ["√8 ÷ 3", None]),
        ("sin(atan(239) + atan(239))", "239/28561", ["√57121 ÷ 28561"]),
        ("1 ÷ √π", "1 ÷ √π", []),
        ("√(8209^2 × 7411)", "8209 √7411", ["√499410103891"]),  # below 5 × 10^11
        ("√(8209^2 × 8219)", "8209 √8219", []),
        ("√(8209^2 × 8219)", "√553859350139", ["√2215437400556 ÷ 2"]),
        ("√553859350139 × π", "√553859350139 π", []),
        ("√(4 × 8209 × 8219 × 10007)", "2 √675169998397", ["√2700679993588"]),
        ("cos(π ÷ 7) − cos(2 × π ÷ 7) + cos(3 × π ÷ 7) + 1 ÷ 3", "(1 + 3 cos(π ÷ 7) − 3 cos(2 π ÷ 7) + 3 cos(3 π ÷ 7)) ÷ 3", []),
        ("sin(0.5)", "sin(1 ÷ 2)", ["sin(0.5)", "sin(2 ÷ 4)"]),
        ("√3 + 1 ÷ √2", "(√2 + 2 √3) ÷ 2", ["√3 + 1 ÷ √2", "√3 + 2 √2 ÷ 4", None]),
        ("√5 + √2 ÷ √3", "(3 √5 + √6) ÷ 3", ["√5 + √2 ÷ √3", None]),
        ("1 + 3 × π ÷ 6", "(2 + π) ÷ 2", ["1 + 3 × π ÷ 6", "1 + 3 π ÷ 6", None]),
        ("√2 − 2 × √3 ÷ 4", "(2 √2 − √3) ÷ 2", ["√2 − 2 √3 ÷ 4", None]),
        ("acos(√(2 + √2) ÷ 2)", "π ÷ 8", ["acos(√(2 + √2) ÷ 2)", None]),
        ("atan(−√(5 + 2 × √5))", "−2 π ÷ 5", ["−atan(√(5 + 2 √5))", None]),
        ("asin(√(10 − 2 × √5) ÷ 4)", "π ÷ 5", [None]),
        # a root below the line that is a factor of the sum of square roots there
        ("1 ÷ (∛3 ÷ (1 + √2))", "(√2 ∛9 + ∛9) ÷ 3", [None]),
        ("1 ÷ (∛3 × (1 + √2))", "(√2 ∛9 − ∛9) ÷ 3", [None]),
        ("1 ÷ (∛2 ÷ (1 + √2))", "(∛4 + 2 × 2^(1 ÷ 6)) ÷ 2", [None]),
        ("√5 ÷ (∛3 ÷ (1 + √2))", "(√10 ∛9 + √5 ∛9) ÷ 3", [None]),
        ("(∛3 ÷ (1 + √2))^(−2)", "(2 √2 ∛3 + 3 ∛3) ÷ 3", [None]),
        ("1 ÷ 10^1100 + 1 ÷ 3", None, []),  # its whole numbers are shorter than the limit, and here it is left out
    ]

    ROUND = {"kind": "number", "sign": "", "int": "0", "frac": "0" * 20, "more": True}
    HALF = ROUND | {"frac": "5" + "0" * 19}
    EXCUSED = [
        ("√(8209^2 × 8219) × π + 8209 × √8219 × π", {"exact": "8209 √8219 π + √553859350139 π"}, True),
        ("√(8209 × 8219) × √8209 × π − 8209 × √8219 × π", ROUND | {"exact": "0"}, False),
        ("√(8209 × 8219) × √8209 × π − 8209 × √8219 × π", ROUND, False),
        ("√(8209 × 8219) × √8209 × π − 8209 × √8219 × π + 1 ÷ 2", HALF | {"exact": "1/2"}, False),
        ("√(8209 × 8219) × √8209 × π = 8209 × √8219 × π", {"kind": "cant"}, False),
        ("√(8209 × 8219) × √8209 × π − 8209 × √8219 × π", ROUND | {"more": False, "frac": "01"}, False),
        ("√(8209 × 8219) × √8209 × π = 8209 × √8219 × π", {"kind": "false"}, False),
        ("√(√(8209 × 8219) × √8209 × π − 8209 × √8219 × π + 1 ÷ 2)", {}, True),
        ("√(√(8191 × 8179) × √8191 × π − 8191 × √8179 × π + 1 ÷ 2)", {}, False),
        ("(root(3; 8209^2 × 8219) × root(3; 8209) × π − 8209 × root(3; 8219) × π)^2", ROUND, True),
        ("(root(3; 8209^2 × 8219) × root(3; 8209) × π − 8209 × root(3; 8219) × π)^2 + 1 ÷ 2", HALF, True),
        ("(root(3; 8209^2 × 8219) × root(3; 8209) × π − 8209 × root(3; 8219) × π)^2 + 1 ÷ 2", HALF | {"exact": "1/3"}, False),
        ("(root(3; 8209^2 × 8219) × root(3; 8209) × π − 8209 × root(3; 8219) × π)^2 + 1 ÷ 2", HALF | {"exact": "π"}, False),
        ("(root(3; 8209^2 × 8219) × root(3; 8209) × π − 8209 × root(3; 8219) × π)^2 + 1 ÷ 2", HALF | {"exact": "1/2"}, False),
        ("(root(3; 8209^2 × 8219) × root(3; 8209) × π − 8209 × root(3; 8219) × π)^2", ROUND | {"more": False, "frac": "01"}, False),
        ("root(3; 8209^2 × 8219) × root(3; 8209) × π − 8209 × root(3; 8219) × π + 1%", ROUND, True),
        ("(√(8209^2 × 8219) + 8209 × √8219) × (√(8221^2 × 8231) × e − 8221 × √8231 × e)", ROUND, True),
        ("√2 + (root(3; 8209^2 × 8219) × root(3; 8209) × π − 8209 × root(3; 8219) × π)%", {}, True),
        ("(1 + √3) × (root(3; 8209^2 × 8219) × root(3; 8209) × π − 8209 × root(3; 8219) × π + 5 ÷ 8)", {}, True),
        ("√(8209^2 × 8219) × e − 8209 × √8219 × e = √(8221^2 × 8231) × π − 8221 × √8231 × π", {"kind": "cant"}, True),
        ("√(8209^2 × 8219) × e − 8209 × √8219 × e = √(8221^2 × 8231) × π − 8221 × √8231 × π", {"kind": "false"}, False),
        ("√(8209 × 8219) + √8209 + 1 ÷ 0", {"kind": "cant"}, False),
        ("sin(√(8209 × 8219) + √8209 + 1 ÷ 0)", {"kind": "cant"}, False),
        ("√(√(8209 × 8219) + √8209) > 5", {"kind": "cant"}, False),
        ("√(√(8209 × 8219) + √8209) + 1 ÷ (√2 × √3 − √6)", {"kind": "cant"}, False),
        ("√3 + 1 ÷ (√(8209^2 × 8219) × e − 8209 × √8219 × e)^2", {"kind": "cant"}, True),
        ("√(8191 × 8179) × √8191 × π − 8191 × √8179 × π", ROUND | {"exact": "0"}, False),
        ("√(8191 × 8179) × √8191 × π = 8191 × √8179 × π", {"kind": "cant"}, False),
        ("√(8191^2 × 8179)", {"exact": "√548756479379"}, False),
        ("√(8209 × 8219)", {}, False),
        ("√(8209^2 × 7411)", {"exact": "√499410103891"}, False),
        ("root(3; 8209^2 × 8219) × root(3; 8209) × π", {"exact": "√8209 π"}, False),
        ("58.0899 + 0.670310181 − 0.670310181 + 1 ÷ 3", {}, False),
        ("61.343 ÷ 9 + 61.343", {}, False),
        ("√63.397 × √63.397 + 1 ÷ 3", {}, False),
        ("(√8209 + √8219) × 8209 × 8219", {}, False),
        ("sin(1) − sin(1) + 1 ÷ 2", HALF | {"exact": "1/2"}, False),
        # two roots share a large prime, and the clumsy part of the form is another one
        ("1 ÷ 3 + 0 × √8209 × √(2 × 8209)", {"exact": "2/6"}, False),
        ("√8 + √8209 × √(2 × 8209) × 0", {"exact": "√8"}, False),
        ("√8 + √8209 × √(2 × 8209) × 0", {"exact": "4 ÷ √2"}, False),
        ("√2 + √8209 + √16418 + √3 − √3", {"exact": "√2 + √8209 + √16418 + √3 − √3"}, False),
        ("√(8209^2 × 8219) × π + 8209 × √8219 × π", {"exact": "(16418 √8219 π + 2 √553859350139 π) ÷ 2"}, False),
    ]

    def test_a_part_without_a_form_is_tried_once(self):
        """An arc tangent looks at its inside in two ways. Where each of many inside each other does, that never ends."""
        tree, seen, real = read_plain("atan(" * 40 + "3" + " + 1)" * 40), [], closed.called

        def counted(*said):
            seen.append(1)
            if len(seen) > 1000:
                self.fail("the same parts again and again")
            return real(*said)

        with mock.patch.object(closed, "called", counted):
            self.assertIsNone(closed.closed(tree))

    def setUp(self):
        self.pari = Pari()
        self.addCleanup(self.pari.close)

    def test_an_excuse_covers_what_it_was_made_for(self):
        for text, said, excuse in self.EXCUSED:
            with self.subTest(entry=text, said=said):
                right = {} if "kind" in said else reply(truth(read_plain(text), 20, self.pari).outcome, 20)
                verdict = verdict_on(self.pari, text, 20, right | said)
                self.assertEqual((verdict.status, verdict.what if excuse else ""), ("known", LARGE) if excuse else ("wrong", ""), verdict.what)

    def test_both_halves_of_a_reply_say_the_same(self):
        for form, status in (({"exact": "1/2"}, "wrong"), ({}, "ok")):
            with self.subTest(form=form):
                verdict = verdict_on(self.pari, "sin(1)^2 + cos(1)^2 − 1 ÷ 2", 20, self.HALF | form)
                self.assertEqual(verdict.status, status, verdict.what)

    def test_all_digits_and_no_more(self):
        for text, digits, said, wrong in self.DIGITS:
            with self.subTest(entry=text, said=said["frac"], more=said["more"]):
                verdict = verdict_on(self.pari, text, digits, said)
                self.assertTrue(verdict.what.startswith(wrong) if wrong else verdict.status == "ok", (verdict.status, verdict.what))

    def test_an_exact_form_is_there_and_as_simple_as_it_can_be(self):
        for text, right, others in self.FORMS:
            said = reply(truth(read_plain(text), 20, self.pari).outcome, 20)
            for form in [right, *others]:
                with self.subTest(entry=text, form=form):
                    verdict = verdict_on(self.pari, text, 20, said | ({"exact": form} if form else {}))
                    self.assertIn(verdict.status, ["ok"] if form == right and right else ["wrong"], verdict.what)

    def test_none_is_due_where_more_than_square_roots_is_added_below_a_line(self):
        for text, right, other in (
            ("(π^2 − 1) ÷ (π + 1)", "π − 1", "π − 2"),
            ("(π × √2 + e × √2) ÷ (π + e)", "√2", "√3"),
            ("1 ÷ (1 ÷ (1 − e) − 1)", "e^(−1) − 1", "e^(−1) − 2"),
            ("1 ÷ (0.174402 ÷ (1 − e^(−122)) − 0.174402)", "(500000 e^122 − 500000) ÷ 87201", "(500000 e^122 − 1) ÷ 87201"),
            ("3 ÷ (1 + root(3; 2))", None, "1"),
            ("1 ÷ (∛3 + ∛3 × √2)", "(√2 ∛9 − ∛9) ÷ 3", "(√2 ∛9 + ∛9) ÷ 3"),
        ):
            said = reply(truth(read_plain(text), 20, self.pari).outcome, 20)
            for form, status in ((None, "ok"), (right, "ok"), (other, "wrong")):
                with self.subTest(entry=text, form=form):
                    self.assertEqual(verdict_on(self.pari, text, 20, said | ({"exact": form} if form else {})).status, status)

    def test_no_form_beside_digits_that_are_all_of_it(self):
        self.assertEqual(verdict_on(self.pari, "1 ÷ 2", 20, shown_as("0", "5", False, exact="1/2")).status, "wrong")

    def test_the_entry_again_is_no_form(self):
        for entry, form in (
            ("cos(895) + 0", "cos(895)"),
            ("0 − ln(7)", "−ln(7)"),
            ("cos(895) × 1", "cos(895)"),
            ("cos(6 ÷ 4)", "cos(3/2)"),
            ("cos(2 + 3)", "cos(5)"),
            ("cos(895) × cos(895)", "cos(895)^2"),
            ("π^5 ÷ π^6", "1 ÷ π"),
            ("ln(7)^2 × ln(7)", "ln(7)^3"),
        ):
            with self.subTest(entry=entry):
                self.assertEqual(closed.unsimplified(read_plain(form), read_plain(entry)), "")
                self.assertNotEqual(closed.unsimplified(read_plain(entry), read_plain(entry)), "")

    def test_every_term_has_a_line_as_simple_as_the_whole(self):
        for form, simple in (
            ("ln(3) + √2 ÷ 2", True),
            ("ln(3) + 1 ÷ (2 sin(1))", True),
            ("√2 ÷ 2 + √3", True),
            ("ln(3) + √6 ÷ √2", False),
            ("ln(3) + 1 ÷ √(2 + √2)", False),
            ("ln(3) + 2 ÷ 4", False),
            ("ln(3) + 2 √2 ÷ 4", False),
            ("ln(3) ÷ √2 + 1", False),
            ("(ln(3) + 1 ÷ 2) ÷ 3", False),
            ("1 + sin(1) ÷ 1", False),
            ("sin(1) ÷ 1", False),
            ("ln(3) + cos(π ÷ 3)", False),
            ("sin(1) + sin(π ÷ 5)", False),
            ("sin(1) + sin(π ÷ 7)", True),
            ("ln(3) + (√2 + 1)^2", False),
            ("3 + 2 √2 + ln(3)", True),
            ("ln(2) + √(1 ÷ 2)", False),
            ("(√2 + 2 ln(2)) ÷ 2", True),
            ("ln(3) × (√2 + 1)^2", False),
            ("sin(1) × √(1 ÷ 2)", False),
            ("sin(1) + √(2 + √2)", True),
            ("sin(1) + 32^(1 ÷ 6)", True),
            ("sin(π ÷ 8)^(1 ÷ 2)", True),
            ("3 sin(π ÷ 8)^(1 ÷ 2) ln(2)", True),
            ("cos(π ÷ 8)^(1 ÷ 2) ÷ sin(π ÷ 8)^(1 ÷ 2)", True),
            ("sin(11 + 7^(−3628800))", True),  # a power too long to be worked out excuses only what it stands in
            ("2 × sin(11 + 7^(−3628800)) ÷ 2", False),
            ("sin(11 + 7^(−3628800)) + ln(3) + √6 ÷ √2", False),
            ("2 × 7^(3628800 ÷ 11)", True),
            ("sin(1) × sin(π ÷ 8)", False),
            ("sin(1) × sin(π ÷ 8)^2", False),
            ("ln(3) ÷ (√2 + 1)^2", False),
            ("cos(2) ÷ ((2^(1 ÷ 6) ÷ (1 + √6))^(−1))", False),
            ("ln(3) ÷ (2 π)^2", False),
            ("ln(3) ÷ π^(−2)", False),
            ("√3 ln(3) ÷ (2 √3)^3", False),
            ("e^((67 ÷ √67) π)", False),
            ("ln(3) e^(√8 π)", False),
            ("sin(1)^(2 ÷ 4)", False),
            ("ln(3) ÷ (4 π^2)", True),
            ("ln(3) ÷ (2 π e^3)", True),
            ("√3 ln(3) ÷ (2 π (sin(1) + 1)^2)", True),
            ("ln(3) ÷ (√2 + π)^2", True),
            ("ln(3) ÷ (e^(√2 π) ln(2))", True),
            ("e^(√67 π)", True),
            ("ln(3) e^(−(2 √2 π) ÷ 3)", True),
        ):
            with self.subTest(form=form):
                self.assertEqual(closed.unsimplified(read_plain(form), read_plain(f"0 + {form}")) == "", simple)

    def test_a_form_has_its_limits(self):
        for text, why in (
            ("1 ÷ (2^4096 − 1)", ""),
            ("1 ÷ (2^4096 + 1)", "a whole number in it is too long"),
            ("√2 + √3 + √5 + √7", ""),
            ("√2 + √3 + √5 + √7 + √11", "more than four terms"),
            ("exp(1 ÷ 2^4096)", "a whole number in it is too long"),
            ("3^(1 ÷ 2^4096)", "a whole number in it is too long"),
            ("1 ÷ (√(π + π) + √5)", "none that the referee knows"),
            ("ln(8)", "none that the referee knows"),
        ):
            with self.subTest(entry=text):
                self.assertEqual(closed.due(read_plain(text))[1], why)

    def test_closed_forms_are_the_values(self):
        tables = [f"{name}({n} × π ÷ {d})" for name in ("sin", "cos", "tan", "cot", "sec", "csc") for d in (5, 8, 10, 12) for n in (-1, 3, 7, 11, 23)]
        rng, known = random.Random("closed"), 0
        for tree in [read_plain(text.replace("(-1", "(−1")) for text in tables] + [entries.entry(rng, 20)[1] for _ in range(1500)]:
            if tree[0] != "rel" and (form := closed.due(tree)[0]):
                known += 1
                with self.subTest(entry=plain(tree)):
                    self.assertIsNot(with_mpmath.are_equal(tree, form), False)
                    self.assertEqual(closed.unsimplified(form, tree), "")
        self.assertGreater(known, 600)


UNTOLD = "that the references cannot tell either"


class WhereBothReferencesAreSilent(unittest.TestCase):
    """What a first look at the size of a number tells, and what its writing tells, needs no reference."""

    LONG = "√(94^9621 + 3)"  # 5.389391628… × 10^9491
    SAID = [  # an entry, digits, what is said to it, and what is wrong with that; "" where nobody can know
        ("1 ÷ √(10^2000000 + 1)", 20, shown_as("0", "0" * 20), "digits"),
        ("1 ÷ √(10^2000000 + 1)", 20, shown_as("9", "9" * 20, e=-1000001), ""),
        ("1 ÷ √(10^2000000 + 1)", 20, shown_as("1", "0" * 20, e=-1000000), ""),
        ("1 ÷ √(10^2000000 + 1)", 20, shown_as("1", "0" * 20, e=-1000001), "digits"),
        ("1 ÷ √(10^2000000 + 1)", 20, shown_as("9", "9" * 20, e=-1000001, sign="−"), "digits"),
        ("1 ÷ √(10^2000000 + 1)", 20, {"kind": "much"}, "refused"),
        ("1 ÷ √(10^2000000 + 1)", 20, {"kind": "cant"}, "refused"),
        ("1 ÷ √(10^2000000 + 1)", 20, {"kind": "no"}, "kind"),
        ("1 ÷ √(10^2000000 + 1)", 20, {"kind": "notyet"}, "kind"),
        ("asinh(10^(−20000))", 20, shown_as("0", "0" * 20), "digits"),
        ("atanh(10^(−20000))", 0, shown_as("0", ""), "digits"),
        ("tanh(10^(−100000000))", 20, shown_as("0", "0" * 20), "digits"),
        ("π ÷ (π × 10^50000)", 20, shown_as("0", "0" * 20), "digits"),
        ("1 − ((10^5000000 − 3) ÷ (10^5000000 + 7))^40", 20, shown_as("0", "0" * 20), ""),  # too long for a proof, and something cancels in it
        ("1 − ((10^5000000 − 3) ÷ (10^5000000 + 7))^40", 20, shown_as("4", "0" * 20, e=-4999997), "digits"),
        ("π ÷ (π × 10^50000) × 10^49994", 5, shown_as("0", "0" * 5), ""),  # there is room for five places, and it needs six
        ("π ÷ (π × 10^50000) × 10^49994", 5, shown_as("9", "9" * 5, e=-7), "form"),
        ("(sin(1)^2 + cos(1)^2 − 1 + 10^(−20000)) ÷ π", 20, shown_as("0", "0" * 20), ""),  # something cancels in it
        ("1 ÷ 2^9", 20, shown_as("0", "001953125", more=False), ""),  # no digit of it is lost
        ("1 ÷ (√2 × 10^13)", 20, shown_as("0", "0" * 13 + "7071067"), "form"),
        ("√8", 20, shown_as("2", "82842712474619009760"), "exact"),
        ("exp((e + √π)^8)", 20, {"kind": "cant"}, "refused"),
        (LONG, 0, shown_as("5" + "3" * 9491, ""), "digits"),
        (LONG, 5, {"kind": "true"}, "kind"),
        ("9^9^9", 5, shown_huge(count="369693100", first="42812477317574704803"), ""),
        ("9^9^9", 5, shown_huge(count="369693101", first="42812477317574704803"), "huge"),
        ("9^9^9", 5, shown_huge(count="369693100", first="42812477317574704804"), "huge"),
        ("9^9^9", 5, shown_huge(count="369693101"), "huge"),
        ("−9^9^9", 5, shown_huge(), "digits"),
        ("10^2000000 − 7", 5, shown_huge(count="2000000", first="9" * 20), ""),
        ("10^2000000 − 7", 5, shown_huge(count="2000001", first="1" + "0" * 19), ""),  # a first look cannot tell it from the round number
        ("1 ÷ (√2 + 10^2000000)", 5, shown_huge(count="2000000", first="9" * 20), "digits"),
        ("sin(9^9^9) × 10^(−30)", 5, shown_as("7", "00000", e=-31), ""),
        ("sin(10^40000 × e)", 8, {"kind": "much"}, "refused"),  # no number in it is too long
    ]

    def test_what_is_plain_to_see_is_still_wrong(self):
        pari = Pari()
        self.addCleanup(pari.close)
        for text, digits, said, wrong in self.SAID:
            case = Case("", "", read_plain(text), text, "en", digits)
            silent = Truth(Outcome("unsure"), alone="not asked")
            with self.subTest(entry=text, said=str(said)[:80]):
                verdict = judge(case, {"entry": text, "link": text, **said}, silent)
                self.assertTrue(verdict.what.startswith(wrong) and verdict.status == "wrong" if wrong else verdict.status == "unsure", verdict)


class ARefusalNeedsAReason(unittest.TestCase):
    MANY = [f"√({n} + √{n})" for n in (2, 3, 5, 7, 11, 13, 17)]
    REFUSED = [  # an entry, what is said to it, and the reason; "" where there is none and an answer is due
        ("2 + 2", "much", ""),
        ("7", "cant", ""),
        ("1 ÷ 0", "cant", ""),
        ("√(−1)", "cant", ""),
        ("x + 1", "much", ""),
        ("√2 × √3 = √6", "cant", ""),
        ("√(5 + 2 × √6) = √2 + √3", "cant", ""),
        (" × ".join(MANY[:3]) + " = √((2 + √2) × (3 + √3) × (5 + √5))", "cant", ""),
        (" × ".join(MANY) + " × (1 + 10^(−2000)) = " + " × ".join(MANY), "cant", "two sides that agree as far as is looked"),
        ("π ÷ 3 + π ÷ 6 = π ÷ 2", "cant", ""),
        ("cosh(10^(−600)) = 1", "cant", "two sides that agree as far as is looked"),
        ("cosh(10^(−400)) = 1", "cant", ""),
        ("cosh(10^(−600)) = 1", "much", ""),
        ("sin(1)^2 + cos(1)^2 = 1", "cant", "two sides that agree as far as is looked"),
        ("1 ÷ (sin(1)^2 + cos(1)^2 − 1)", "cant", "a divisor next to 0"),
        ("1 ÷ (sin(1)^2 + cos(1)^2 − 1) + 1 ÷ 0", "cant", ""),
        ("√(1 − cosh(10^(−600)))", "cant", "the root of something next to 0"),
        ("√(1 − cosh(10^(−400)))", "cant", ""),
        ("√(1 − cosh(10^(−600))) + √(−1)", "cant", ""),
        ("ln(1 + 10^(−1164)) mod 1", "cant", "a quotient next to a whole number"),
        ("7 mod (7 + sin(10^(−1164)))", "cant", "a quotient next to a whole number"),
        ("ln(1 + 10^(−900)) mod 1", "cant", ""),
        ("π mod 1", "cant", ""),
        ("(1 + 10^(−1164)) mod 1", "cant", ""),
        ("acos(cosh(10^(−600)))", "cant", "a function at the end of its range"),
        ("tan(asin(1) + sin(10^(−1100)))", "cant", "an angle next to one where the function has no value"),
        ("√(log(1 + 10^(−34); (1 + 10^(−34))^34) − 34)", "cant", "the root of something next to 0"),
        ("√(log(1024) ÷ log(2) − 10)", "cant", "the root of something next to 0"),
        ("√(log(2; 1024) − 10)", "cant", ""),
        ("(−8)^(1 ÷ 3)", "cant", ""),
        ("(−8)^(√2 × √2 ÷ 6)", "cant", ""),
        ("(−2)^log(5)", "cant", "a negative number to a power that may be a fraction"),
        # of e ÷ π, e + π and e × π nobody knows whether they are fractions
        ("(−8)^(e ÷ π)", "cant", "a negative number to a power that may be a fraction"),
        ("(−8)^(√(e^2) + π)", "cant", "a negative number to a power that may be a fraction"),
        ("(−8)^(π^2)", "cant", ""),
        ("(−8)^(√2 × e)", "cant", ""),
        ("(−8)^(√2 + π)", "cant", ""),
        ("1 ÷ 1000000! = 1 ÷ (1000000 × 999999! − 2)", "cant", "more than five million digits"),
        ("1 ÷ 250000! = 1 ÷ (250000 × 249999! − 2)", "cant", ""),
        ("1 ÷ 1000000! = 1 ÷ (1000000! − 2)", "cant", ""),
        ("1000000 × 999999! − 2 = 1000000!", "cant", ""),
        ("tanh(π × 10^(−1200)) = 0", "cant", "two sides that agree as far as is looked"),
        ("tanh(π × 10^(−1200))", "cant", ""),  # shown as 0.000…
        ("cot(8 × π)", "cant", ""),
        ("acos(tan(450°))", "cant", ""),
        ("root(sin(π); π)", "cant", ""),
        ("5 mod (sin(π) mod π)", "cant", ""),
        ("(cos(π ÷ 3) − 1 ÷ 2)^(−e)", "cant", ""),
        ("(cos(π ÷ 3) − 1 ÷ 2)^(−e) + 1 ÷ (sin(1)^2 + cos(1)^2 − 1)", "cant", ""),
        ("root(π; −27)", "cant", ""),
        ("root(log(5); −27)", "cant", "a negative number to a power that may be a fraction"),
        ("√13 ÷ (√6 − √2 × √3)", "cant", ""),
        ("√13 ÷ (sin(1)^2 + cos(1)^2 − 1)", "cant", "a divisor next to 0"),
        ("log(sin(1)^2 + cos(1)^2; 5)", "cant", "the logarithm of something next to 0"),
        ("ln(tanh(2410) − 1)", "cant", "the logarithm of something next to 0"),
        ("e ÷ (e + √(e − e)) = e^2 ÷ (e + 10^(−3004))^2", "cant", "two sides that agree as far as is looked"),
        ("e ÷ (e + √(e − e)) = e^2 ÷ (e + 10^(−300))^2", "cant", ""),
        ("root(ln(13) − ln(13) − 10^(−73); 5)", "much", "a power of ten that cannot be said"),
        ("√(−1) + sin(9^9^9)", "much", ""),
        ("√(−1) + 1 ÷ exp(10^13)", "much", ""),
        ("√(−1 ÷ exp(10^13))", "much", "a number longer than is followed"),
        ("√(−exp(10^13))", "much", "a number longer than is followed"),
        ("√(−exp(10^13)) + √(−1)", "much", ""),  # that the second part has no value is plain
        ("sin(9^9^9)", "much", "a number longer than is followed"),
        ("tanh(1.5 + 1 ÷ exp(10^13))", "much", "a number longer than is followed"),
        ("tanh(1 ÷ exp(10^13))", "much", "a number longer than is followed"),
        ("(1 ÷ (1 + 9^9^9))^(−1)", "much", "a number that nothing shows to be whole"),
        ("(1 ÷ (10^3000000 − 1))^(−2)", "much", "a number that nothing shows to be whole"),
        ("(1 ÷ 9^9^9)^(−1)", "cant", ""),
        ("(319976! + √2) ÷ (319976 × 319975! + √2) ≠ 1", "cant", "more than five million digits"),
        ("(205024! + √2) ÷ (205024 × 205023!) ≤ (205024! + √2) ÷ 205024!", "cant", "more than five million digits"),
        ("(3000! + √2) ÷ (3000 × 2999! + √2) ≠ 1", "cant", ""),
        ("tanh(exp(10^13) − exp(10^13))", "much", "a number longer than is followed"),
        ("(10^3000000 ÷ (10^3000000 + 1))^20 < 1", "cant", ""),
        ("((10^5000000 − 1) ÷ (10^5000000 + 8))^40 < 1", "cant", ""),
        ("−1 < −((10^5000000 − 1) ÷ (10^5000000 + 8))^40", "cant", ""),
        ("1 ÷ ((√(1 + 13 ÷ 2^400000))^57 × ((10^121182 + 6) ÷ (10^121182 + 5))^(−3)) = 1", "cant", "two sides that agree as far as is looked"),
        ("1 ÷ ((1 + 8 ÷ 2^160146)^(−44) × √((10^30665 − 1) ÷ (10^30665 − 8))) > 1", "cant", "two sides that agree as far as is looked"),
        ("1 ÷ ((1 + 8 ÷ 2^1601)^(−44) × √((10^306 − 1) ÷ (10^306 − 8))) > 1", "cant", ""),
        ("1 ÷ (1 − ((3^30000000 − 3) ÷ (3^30000000 + 7))^40)", "cant", ""),
        ("((10^5000000 − 1) ÷ (10^5000000 + 8))^40 × (1 + 1 ÷ 10^800000) < 1", "cant", "two sides that agree as far as is looked"),
        # the proof for a product or a sum is as long as all its numbers together, also where the referee can work it out
        ("((1 − 1 ÷ 71728!)^7)^4 ÷ ((12^119168 + 9) ÷ (12^119168 + 1))^(−4) = 1", "cant", "more than five million digits"),
        ("((1 − 1 ÷ 7172!)^7)^4 ÷ ((12^11916 + 9) ÷ (12^11916 + 1))^(−4) = 1", "cant", ""),
        ("((7^25086 − 9) ÷ (7^25086 − 8))^63 × ((10^500000 − 9) ÷ (10^500000 + 8))^(−15) − 1 = 0", "cant", "more than five million digits"),
        ("1 ÷ (((43157! + 2) ÷ (43157! − 6))^(−19) × (1 − 2 ÷ 10^70000)^30 − 1)", "cant", "more than five million digits"),
        ("1 ÷ (((4315! + 2) ÷ (4315! − 6))^(−19) × (1 − 2 ÷ 10^7000)^30 − 1)", "cant", ""),
        ("1 ÷ (((7^38213 − 3) ÷ 7^38213)^(−161) ÷ (1 − 1 ÷ 12^46196)^127) ≤ 1 ÷ 1", "cant", "more than five million digits"),
        ("1 ÷ (1 − 10^400000 ÷ (10^400000 + 1) × 10^300000 ÷ (10^300000 + 1))", "cant", ""),
        ("((1 − 1 ÷ 71728!)^7)^4 ÷ ((12^119168 + 9) ÷ (12^119168 + 1))^(−4) = 1.1", "cant", ""),  # to look is enough
        ("1 ÷ (1 − 5 ÷ 86014!)^(128 ÷ 3) > 1", "cant", "two sides that agree as far as is looked"),
        ("1 ÷ (1 − 5 ÷ 860!)^(128 ÷ 3) > 1", "cant", ""),
        ("(1 − 5 ÷ 86014!)^(1 ÷ 3) < 1", "cant", ""),
        ("−1 ÷ (1 + 9 ÷ 10^8000000)^2", "much", ""),  # a power of a quotient like any other, on its side at any length
        ("sin(9^9^9)", "cant", ""),
        ("exp(1000^1000)", "much", "a number longer than is followed"),
        ("1 ÷ 7^10^15", "much", ""),
        ("2 × 7^(−10^15) ÷ 9", "much", ""),
        ("1 ÷ 7^10^17", "much", "a power of ten that cannot be said"),
        # 199.8 and 204.1 thousand million digits
        ("1 ÷ exp(4.6 × 10^11)", "much", ""),
        ("1 ÷ exp(4.7 × 10^11)", "much", "a number longer than is followed"),
        ("1 ÷ exp(4.7 × 10^11)", "cant", ""),
        ("exp(4.6 × 10^11) > 5", "much", ""),
        ("exp(4.7 × 10^11) > 5", "much", ""),  # that is seen without its digits
        ("exp(4.7 × 10^11) > 5 × 1 ÷ π^(9 × 10^11)", "much", "a number longer than is followed"),
        ("8 ÷ ((10^10^25 + √2) × (10^10^25 − π)) ≤ 0", "much", "a number longer than is followed"),
        ("√2^10^16 − 1.5^8547556456757273 × π ≠ 0", "much", "a number longer than is followed"),
        ("√2^10^16 + 5 ≠ 0", "much", ""),
        ("10^(1.9 × 10^11) ÷ (1 ÷ 3 − 10^(1.9 × 10^11))", "much", ""),
        ("10^(2.1 × 10^11) ÷ (1 ÷ 3 − 10^(2.1 × 10^11))", "much", "a number longer than is followed"),
        ("√(1 ÷ π^(3 × 10^11))", "much", ""),
        ("√(1 ÷ π^(5 × 10^11))", "much", "a number longer than is followed"),
        ("(10^249990 ÷ (10^249990 + 2))^2 − 1", "much", ""),
        ("(10^250010 ÷ (10^250010 + 2))^2 − 1", "much", "what a power of a quotient lacks to 1"),
        ("(10^250010 ÷ (10^250010 + 2))^2", "much", ""),
        ("√(1 − 1 ÷ (10^1500000 − 9)) < 1", "cant", "two sides that agree as far as is looked"),
        ("√(1 − 1 ÷ (10^1200000 − 9)) < 1", "cant", ""),
        ("√(10^1500000 − 9) < 10^750000", "cant", ""),
        ("2 × (10^250010 ÷ (10^250010 + 2))^2 − 2", "much", "what a power of a quotient lacks to 1"),
        ("(10^250010 ÷ (10^250010 + 2))^2 + 5", "much", ""),
        ("(6 ÷ 3)^1100000 + 1", "much", ""),
        ("(1 ÷ 3)^2000000 + 5", "much", ""),
        ("√2 + (1 ÷ 3)^2000000", "much", ""),
        ("2 + 2 + 0 × (1 ÷ 3)^2000000", "much", ""),
        ("1 ÷ (1 − 9^9^9 ÷ (9^9^9 + 1))", "much", "a number that nothing shows to be whole"),
        ("1 ÷ (205023! ÷ (205023! + 1) − (1 − 1 ÷ (205023! + 1) + 1 ÷ 205023!))", "much", "a number that nothing shows to be whole"),
    ]
    PROMISED = [  # a long number is on the way to all of these, and none may be refused
        "9^9^9",
        "9^9^9 + 1",
        "−9^9^9",
        "9^9^9 ÷ 3",
        "√(9^9^9)",
        "9^9^9^9",
        "10^10^22 + 1",
        "1000000!",
        "2^1700001 + 1",
        "10^900000 + 1",
        "2^2000000 ÷ 2^1999999",
        "(2^1700001 + 1) mod 7",
        "205023! ÷ 205022!",
        "√2 × 9^9^9 ÷ 9^9^9",
        "1 − 9^9^9 ÷ (9^9^9 + 1)",
        "9^9^9 > 1",
        "exp(10^13) > 5",
        "sin(1) ≤ −π^(10^14)",
        "9^9^9 mod 7",
        "atan(9^9^9)",
        "tanh(9^9^9)",
        "tanh(10^10^12)",
        "−tanh(10^10^12 + 1)",
        "tanh(exp(10^13))",
        "1 ÷ tanh(−3^10^13)",
        "1 ÷ 9^9^9",
        "ln(1.5^(10^7) + 1)",
        "1 ÷ 0 + 9^9^9",
        "1 ÷ (9^9^9 − 9^9^9)",
        "1 ÷ (9^9^9 + 1 − 9^9^9 − 1)",
    ]

    def test_only_with_a_reason(self):
        pari = Pari()
        self.addCleanup(pari.close)
        for text, kind, why in self.REFUSED:
            with self.subTest(entry=text, kind=kind):
                verdict = verdict_on(pari, text, 20, {"kind": kind})
                if why:
                    self.assertEqual((verdict.status, verdict.what), ("shrug", f"{kind}: {why}"))
                else:
                    self.assertEqual((verdict.status, verdict.what[:7]), ("wrong", "refused"), verdict.what)
        for text, kind in itertools.product(self.PROMISED, ("much", "cant")):
            with self.subTest(entry=text, kind=kind):
                verdict = verdict_on(pari, text, 20, {"kind": kind})
                self.assertEqual((verdict.status, verdict.what[:7]), ("wrong", "refused"), verdict.what)

    def test_a_giant_takes_the_whole_budget(self):
        """That there is a long number in it is no reason to say `over` at once."""
        tool = Trouble.whole_tool(self)
        referee = tool.Referee(Engine([sys.executable, str(HERE / "one_answer.py"), "over"], None), 0)
        self.addCleanup(lambda: referee.pari.close())
        referee.batch([Case("giant", "listed", read_plain("9^9^9 + 1"), "9^9^9 + 1", "en", 5)])
        self.assertEqual([(f["name"], f["what"][:24]) for f in referee.failures], [("giant", "refused: 'over' after 0.")])

    def test_an_over_is_asked_again(self):
        """A calculator that knows small sums and gives up on 7 with any budget, on 6 with a small one, and on 5 with a small one though it is quick.

        For 6 it works for a time and not at a task, which would take a slow or busy machine so long that it is late.
        """
        fake = (
            "import json, sys, time\nfor n in sys.stdin:\n n, small, start = n.strip(), len(sys.argv) > 3, time.process_time()\n said = {'entry': n, 'link': n, 'kind': 'number',"
            " 'sign': '', 'int': n[0], 'frac': '', 'more': False}\n while n[0] == '6' and time.process_time() < start + 1.5: pass\n over = n[0] == '7' or n[0] in '65' and small\n"
            " print(json.dumps({'entry': n, 'link': n, 'kind': 'over'} if over else said), flush=True)"
        )
        tool = Trouble.whole_tool(self)
        referee = tool.Referee(Engine([sys.executable, "-c", fake], 3 * 10**9), 0)
        self.addCleanup(lambda: referee.pari.close())
        long = " + sin(0)" * 30  # no small sum any more
        cases = [Case(f"line {n}", "listed", read_plain(n + long), n + long, "en", 5) for n in "4567"]
        referee.batch([*cases, Case("8", "listed", read_plain("8"), "8", "en", 5)])
        self.assertEqual(
            [(f["name"], f["what"][:25]) for f in referee.failures],
            [("line 5", "refused: 'over' for a bud"), ("line 7", "refused: 'over' with the ")],
        )
        self.assertEqual(referee.tally["shrugs", "over: a larger budget answers"], 1)


class SpentBudgets(unittest.TestCase):
    """A calculator that uses up the whole budget between numbers it has an answer for shall be seen, and not only be slow."""

    ENTRY = "1 ÷ (1 − 300000! ÷ (300000! + 1))"
    SPENDING = [  # what is said to an engine that uses up its budget over it: the same as to one that says `much`
        ("9^9^9", "wrong"),
        ("10^2000000 + 1", "wrong"),
        ("tanh(9^9^9)", "wrong"),
        ("(9^9^9 ÷ (9^9^9 + 1))^2", "wrong"),
        ("1 ÷ 10^1000001", "wrong"),
        ("2 + 2 + 0 × 10^1000001", "wrong"),
        ("9^9^9 > 1", "wrong"),
        ("exp(10^13) > 5", "wrong"),
        ("9^9^9 mod 7", "wrong"),
        ("1 ÷ 0 + 9^9^9", "wrong"),
        ("sin(9^9^9)", "shrug"),
        ("exp(10^7)", "shrug"),
        ("1 ÷ exp(10^13)", "shrug"),
        ("ln(300000! ÷ (300000! + 1))", "shrug"),
        (ENTRY, "shrug"),
    ]

    def told(self, first, later, neighbours, entry=ENTRY):
        tool = Trouble.whole_tool(self)

        class Fake:
            budget, command, took = None, [], [20]

            def __init__(self, command, budget=None, grace=0, patience=30):
                self.patience = patience

            def ask(self, texts, locale, digits):
                kinds = [(first if self.patience == 30 else later) if text == entry else neighbours for text in texts]
                return [kind if ":" in kind else {"kind": kind, "entry": text, "link": text} for kind, text in zip(kinds, texts)]

            def is_late(self, seconds):
                return False

        with mock.patch.object(tool, "Engine", Fake):
            referee = tool.Referee(Fake([]), 0)
            self.addCleanup(referee.pari.close)
            referee.one(Case("a", "listed", read_plain(entry), entry, "en", 5), *Fake([]).ask([entry], "en", 5), 20)
        return referee

    def test_they_are_counted_on_a_line_of_their_own(self):
        hang = "hang: no reply within 30 seconds"
        for first, later, neighbours, status, spent in (
            ("over", "over", "number", "shrug", 1),
            ("over", "over", "over", "shrug", 1),
            ("over", "over", "cant", "shrug", 1),  # to say that it does not know costs a calculator little
            (hang, "over", "much", "shrug", 1),
            (hang, "over", "number", "shrug", 1),
            (hang, "over", "over", "wrong", 0),  # an engine that never has a reply in time
            (hang, hang, "number", "wrong", 0),
        ):
            with self.subTest(first=first, later=later, neighbours=neighbours):
                tally = self.told(first, later, neighbours).tally
                self.assertEqual((tally[status, "listed"], sum(n for (key, _), n in tally.items() if key == "which are spent")), (1, spent))
                self.assertEqual(tally["hang", "listed"], int(status == "wrong"))

    def test_a_budget_used_up_is_no_better_excuse_than_a_number_too_long(self):
        for (entry, status), first in itertools.product(self.SPENDING, ("over", "hang: no reply within 30 seconds")):
            with self.subTest(entry=entry, first=first):
                tally = self.told(first, "over", "number", entry).tally
                self.assertEqual(tally[status, "listed"], 1)
                self.assertEqual(sum(n for (key, _), n in tally.items() if key == "which are spent"), int(status == "shrug"))

    def test_more_than_a_few_make_the_run_red(self):
        """Ten may be spent, and in a long run one in a thousand."""
        tool = Trouble.whole_tool(self)
        given = argparse.Namespace(list=None, seed="", family=None, unaided=False, tries=0, shrugs=50, json=None)
        for asked, spent, red in ((1000, 10, False), (1000, 11, True), (40_000, 40, False), (40_000, 41, True)):
            tally = collections.Counter(
                {("asked", "towers"): asked, ("ok", "towers"): asked - spent, ("shrug", "towers"): spent, ("present", "PARI"): 1}
            )
            tally.update({("which are spent", f"{i}"): 1 for i in range(spent)})
            with self.subTest(asked=asked, spent=spent), contextlib.redirect_stdout(io.StringIO()) as said:
                self.assertEqual(tool.report(given, tally, [], [], 1), int(red))
                self.assertEqual("use up the whole budget" in said.getvalue().rpartition("oracle:")[2], red)

    def test_short_numbers_are_no_reason_on_either_side_of_the_time_limit(self):
        """How busy the computer is decides whether an engine is stopped before it says `over`."""
        for first in ("over", "hang: no reply within 30 seconds"):
            with self.subTest(first=first):
                tally = self.told(first, "over", "number", "(4 × 2^992076 × 5^17)^π").tally
                self.assertEqual(tally["wrong", "listed"], 1)

    def test_the_neighbours_are_the_same_entry_with_other_lengths(self):
        for text, *others in (
            ("ln(300000! ÷ (300000! + 1))", "ln(75000! ÷ (75000! + 1))", "ln(1200000! ÷ (1200000! + 1))", "ln(300! ÷ (300! + 1))"),
            ("cosh(10^7) + exp(−8000)", "cosh(2500000) + exp(−2000)", "cosh(40000000) + exp(−32000)", "cosh(10000) + exp(−100)"),
            ("(1 − 3 ÷ 10^1000000)^5", "(1 − 3 ÷ 10^250000)^5", "(1 − 3 ÷ 10^4000000)^5", "(1 − 3 ÷ 10^1000)^5"),
            ("ln(1 + 2^(10^14))", "ln(1 + 2^25000000000000)", "ln(1 + 2^400000000000000)", "ln(1 + 2^10000)"),  # one is always short
            ("3 × 7^(−2000) + 1200000", "3 × 7^(−500) + 1200000", "3 × 7^(−8000) + 1200000", "3 × 7^(−100) + 1200000"),
        ):
            with self.subTest(entry=text):
                self.assertEqual([plain(t) for t in rewrite.resized(read_plain(text))], [plain(read_plain(t)) for t in others])
        self.assertEqual(rewrite.resized(read_plain("sin(1)^5 + 7!")), [])


class TheLaterReply(unittest.TestCase):
    """What a calculator says in the end is judged and shown, also where it said nothing or `over` at first: a false digit must not stand there as a slow one."""

    HANG = "hang: no reply within 30 seconds"
    POWER = "((10^50000 − 1) ÷ (10^50000 + 8))^40"
    NINES, ROUND = shown_as("0", "99999"), shown_as("1", "00000")

    def engine(self, first, later, took=20):
        """The class of an engine that says one thing with a small budget or little time, and another with the largest and more."""

        class Fake:
            def __init__(self, command, budget=None, grace=0, patience=30):
                self.command, self.budget, self.took = command, budget, [took]
                self.short = budget is not None or first == TheLaterReply.HANG and patience == 30

            def ask(self, texts, locale, digits):
                said = first if self.short else later
                return [said if isinstance(said, str) else {"entry": text, "link": text, **said} for text in texts]

            def is_late(self, seconds):
                return False

        return Fake

    def told(self, entry, first, later, budget, took=20, clock=True, name="a:0:7"):
        tool, Fake = Trouble.whole_tool(self), self.engine(first, later, took)
        with mock.patch.object(tool, "Engine", Fake), mock.patch.object(tool, "shrink", lambda case, fails: case):
            referee = tool.Referee(Fake([], budget), 0, clock)
            self.addCleanup(referee.pari.close)
            case = Case(name, "next to one", read_plain(entry), entry, "en", 5)
            referee.one(case, first if first == self.HANG else {"entry": entry, "link": entry, **first}, 0 if budget else took)
        return referee

    def test_the_reply_that_is_wrong_is_the_one_shown(self):
        over = {"kind": "over"}
        for first, budget, later, took, what in (
            (over, 10**8, self.ROUND, 20, "digits: should be"),
            (over, 10**8, self.ROUND, 0, "digits: should be"),  # that it was quick to find as well is the smaller fault
            (self.HANG, None, self.ROUND, 20, f"{self.HANG}, and then digits: should be"),
        ):
            with self.subTest(first=str(first), took=took):
                (found,) = self.told(self.POWER, first, later, budget, took).failures
                self.assertEqual((found["status"], found["what"][: len(what)]), ("wrong", what))
                self.assertEqual((found["reply"]["int"], found["budget"]), ("1", None))
                self.assertIn("999", found["true"])

    def test_one_that_is_right_is_late_all_the_same(self):
        (found,) = self.told(self.POWER, self.HANG, self.NINES, None).failures
        self.assertEqual((found["what"], found["reply"]["int"]), (self.HANG, "0"))
        self.assertEqual(self.told(self.POWER, {"kind": "over"}, self.NINES, 10**8).failures, [])

    def test_without_the_clock_it_is_only_late(self):
        """The same work takes half as long again on a computer that is full of others' work, and a verdict must not hang on that."""
        for later, status, late, notes in ((self.NINES, "ok", 1, 1), ({"kind": "much"}, "wrong", 0, 0), (self.HANG, "wrong", 0, 0)):
            tally = self.told(self.POWER, self.HANG, later, None, clock=False).tally
            with self.subTest(later=str(later)):
                self.assertEqual((tally[status, "next to one"], tally["late", "next to one"]), (1, late), tally)
                self.assertEqual(sum(n for (key, what), n in tally.items() if key == "notes" and "no fault here" in what), notes)

    def test_what_is_known_to_be_slow_may_say_over(self):
        tower = "9^9^5^9 mod 723180441199338269205581"
        for name, status in (("slow.tsv line 5", "shrug"), ("a:0:7", "wrong")):
            with self.subTest(name=name):
                self.assertEqual(self.told(tower, {"kind": "over"}, {"kind": "over"}, None, name=name).tally[status, "next to one"], 1)

    def test_one_entry_asked_again_by_hand_ends_as_it_did_in_the_run(self):
        tool, given = Trouble.whole_tool(self), argparse.Namespace(
            again=None, entry=self.POWER, locale="en", digits=5, engine=[], budget=10**8, no_clock=True
        )
        for first, later, code, verdict in (
            ({"kind": "over"}, self.ROUND, 1, "wrong digits: should be"),
            ({"kind": "over"}, self.NINES, 0, "shrug over: a larger budget answers"),
        ):
            with mock.patch.object(tool, "Engine", self.engine(first, later)), contextlib.redirect_stdout(io.StringIO()) as said:
                self.assertEqual(tool.single(given), code)
            with self.subTest(verdict=verdict):
                self.assertRegex(said.getvalue(), rf"verdict +{verdict}")
                self.assertIn(later["frac"], said.getvalue())

    def test_a_round_number_of_a_larger_budget_is_named(self):
        tally = self.told("cos(10^(−600))", {"kind": "over"}, self.ROUND, 10**8).tally
        (named,) = [json.loads(what) for (key, what) in tally if key == "other side"]
        self.assertEqual((named["said"]["int"], named["budget"], tally["shrug", "next to one"]), ("1", None, 1))


class ExponentsWorkedOutFirst(unittest.TestCase):
    def test_no_round_number_stands_in_for_one_beside_it(self):
        """A power that is small, or a hair, is that however its exponent is written."""
        near, unknown = 0, 0
        for i in range(250):
            _, tree, never = entries.entry(random.Random(f"exponents:{i}"), 20, "exponents")
            outcome, text = with_mpmath.answer(tree, 20), plain(tree)
            unknown += outcome.kind == "unsure"
            if outcome.kind != "number" or outcome.ends:
                continue
            said = reply(outcome, 20)
            if "e" in said:
                said |= {"int": "0", "frac": "0" * 20, "sign": ""}
                del said["e"]
            elif said["frac"].endswith("9" * 15):
                up = str(int(said["int"] + said["frac"]) + 1).zfill(21)
                said |= {"int": up[:-20], "frac": up[-20:]}
            else:
                continue
            near += 1
            with self.subTest(entry=text):
                verdict = judge(Case("", "", tree, text, "en", 20, never), {"entry": text, "link": text, **said}, Truth(outcome))
                self.assertEqual(verdict.status, "wrong", verdict.notes)
        self.assertGreater(near, 60)
        self.assertLess(unknown, 5)


class LongNumbers(unittest.TestCase):
    def test_the_tangent_of_a_giant_takes_no_memory(self):
        """mpmath takes as much as the number is large, also where it stands in a sum."""
        for text in ("2 × tanh(10^(10^12))", "tanh(−3^(10^13)) + 5", "ln(2 + tanh(10^(10^12)))"):
            with self.subTest(entry=text):
                self.assertIn(with_mpmath.answer(read_plain(text), 20).kind, ("number", "unsure"))

    def test_nothing_that_is_as_large_as_noise_takes_memory(self):
        """Where two giants cancel, all that is known of the rest is that it is smaller than they are. In a process of its own, as a library may end it."""
        noise = "(exp(10^13) − exp(10^13))"
        entries = [f"{name}{noise}" for name in ("tanh", "sinh", "cosh", "atan", "asinh", "sin", "tan", "exp", "ln", "abs", "√", "2^")]
        entries += [f"{noise}{rest}" for rest in ("!", "^3", " mod 7", " + tanh(1)", " > 3")]
        asks = "import resource, sys, with_mpmath\nfrom trees import read_plain\nresource.setrlimit(resource.RLIMIT_AS, (4 << 30, 4 << 30))\n"
        asks += "for t in map(read_plain, sys.argv[1:]): with_mpmath.first_look(t), print(with_mpmath.answer(t, 20).kind)"
        said = subprocess.run([sys.executable, "-c", asks, *entries], cwd=HERE, capture_output=True, text=True)
        self.assertEqual(said.stdout.split("\n")[:-1], ["unsure"] * len(entries), said.stderr[-300:])

    def test_the_digits_of_a_long_number_that_does_not_end_are_known(self):
        """All of them, before the mark and behind it."""
        cos, root = 1 - gmpy2.mpq("0.41614683654714238699756822950076"), gmpy2.mpq("1.41421356237309504880168872420969")
        for text, whole, rest in (
            ("2^96270 + cos(2)", 2**96270 - 1, cos),
            ("√2 + 10^300000", 10**300000 + 1, root - 1),
            ("exp(100000) − exp(100000) + 2^96270 + cos(2)", 2**96270 - 1, cos),
        ):
            with self.subTest(entry=text):
                outcome = with_mpmath.answer(read_plain(text), 25)
                self.assertEqual((outcome.kind, outcome.cut), ("number", whole * 10**25 + int(rest * 10**25)), outcome.why)
        for text in ("exp(100000)", "π^90000", "exp((e + √π)^8)", "sin(10^200000 + 1 ÷ 3)"):
            with self.subTest(entry=text):  # with more digits it is the same number
                few, many = (with_mpmath.answer(read_plain(text), digits) for digits in (20, 90))
                self.assertEqual((few.kind, few.cut), ("number", many.cut // 10**70), few.why)

    def test_what_has_almost_a_million_digits_is_not_too_long(self):
        for text, digits, length in (
            ("10^999998 ÷ (10^31 − 1)", 0, 999_968),
            ("10^999998 ÷ (10^31 − 1)", 5, 999_968),
            ("10^999998 ÷ (10^310 − 1) − 1", 0, 999_689),
            ("10^1000000 − 1", 0, 1_000_000),
        ):
            with self.subTest(entry=text, digits=digits):
                outcome = with_mpmath.answer(read_plain(text), digits)
                self.assertEqual((outcome.kind, len(str(outcome.cut)) - (0 if outcome.ends else digits)), ("number", length), outcome.why)
        for text in ("10^1000000", "10^1000050 ÷ (10^31 − 1)", "10^(10^30) ÷ 7"):
            with self.subTest(entry=text):
                self.assertIn(with_mpmath.answer(read_plain(text), 0).kind, ("huge", "long"))

    def test_a_number_of_a_million_digits_is_compared_whole(self):
        pari = Pari()
        self.addCleanup(pari.close)
        case = Case("", "", read_plain("9^(10^6)"), "9^(10^6)", "en", 5)
        true = truth(case.tree, 5, pari)
        self.assertIsNone(true.quarrel)
        right = right_reply(case, true)
        self.assertEqual(right["int"], str(9**10**6))
        self.assertEqual(judge(case, right, true).status, "ok")
        middle = len(right["int"]) // 2
        other = "1" if right["int"][middle] != "1" else "2"
        wrong = right | {"int": right["int"][:middle] + other + right["int"][middle + 1 :]}
        self.assertEqual(judge(case, wrong, true).status, "wrong")


class Writing(unittest.TestCase):
    def test_what_is_written_cleanly_reads_back(self):
        rng = random.Random("writing")
        for i in range(3000):
            _, tree, _ = entries.entry(rng, 12)
            if any("later" in str(t) for t in (tree,)):
                continue
            for mark in ".,":
                text = plain(tree, mark)
                self.assertEqual(read_plain(text, mark), tree, text[:300])

    def test_a_number_straight_after_a_factor(self):
        for text in ("π 2", "√2 3", "(1 + 2)3", "|2| 5"):
            with self.subTest(text=text):
                self.assertEqual(read_plain(text)[0], "mul")

    def test_the_typed_text_of_a_deep_entry_is_not_read_back(self):
        clean, typed = "abs(" * 100 + "2^3" + ")" * 100, "3 x 7^[ " + "abs[" * 100 + "2^3" + "]" * 100 + " ]"
        case = Case("", "", read_plain(clean), typed, "en", 5)
        for kind in ("unsure", "no"):
            said = {"kind": "much", "entry": typed, "link": typed}
            self.assertEqual(judge(case, said, Truth(Outcome(kind))).status, "shrug")

    def test_where_a_refusal_is_the_answer(self):
        case = Case("", "listed", read_plain("sin(9^(9^9))"), "sin(9^9^9)", "en", 5, only="much")
        said = [judge(case, {"kind": k, "entry": "sin(9^9^9)", "link": "sin(9^9^9)"}, Truth(Outcome("unsure"))) for k in ("much", "over", "cant")]
        self.assertEqual([v.status for v in said], ["ok", "wrong", "wrong"])

    def test_a_long_number_known_by_its_digits_may_be_whole(self):
        pari = Pari()
        self.addCleanup(pari.close)
        for text in ("√2^(10^7 + 1)", "π^(10^7)", "1 ÷ (√2 ÷ 10^2)^(10^6)"):
            tree = read_plain(text)
            for said in (with_mpmath.answer(tree, 5), pari.answer(tree, 5)):
                self.assertEqual((said.kind, said.why), ("long", MAYBE_WHOLE), text)

    def test_whole_for_one_and_not_whole_for_the_other_is_a_contradiction(self):
        whole = Outcome("huge", 1, last="1" * 20)
        self.assertIsNone(same(whole, Outcome("long"), 5))
        self.assertIs(same(Outcome("long", why=MAYBE_WHOLE), whole, 5), whole)

    def test_who_does_not_know_whether_it_is_whole_accuses_nobody(self):
        text = "π^(10^7)"
        case, whole = Case("", "", read_plain(text), text, "en", 5), {"last": "12345678901234567890"}
        said = {"kind": "number", "entry": text, "link": text, "sign": "", "huge": whole}
        self.assertEqual([judge(case, said, Truth(Outcome("long", why=why))).status for why in (MAYBE_WHOLE, None)], ["unsure", "wrong"])
        self.assertEqual(judge(case, {"kind": "much", "entry": text, "link": text}, Truth(Outcome("long", why=MAYBE_WHOLE))).status, "ok")

    def test_brackets_that_matter(self):
        for text in (
            "3 ÷ (2 × 0) − 8",
            "7 + (−2) mod 3",
            "−7 mod 3",
            "(−2)^2",
            "−2^2",
            "2^(3^2)",
            "(2^3)^2",
            "1 − (2 − 3)",
            "−(1 + 2)",
            "(5%)!",
            "2 × (−3)",
        ):
            self.assertEqual(plain(read_plain(text)), text)
        self.assertNotEqual(read_plain("6 ÷ 2 × 3"), read_plain("6 ÷ (2 × 3)"))
        self.assertEqual(read_plain("9^8^7"), read_plain("9^(8^7)"))
        self.assertNotEqual(read_plain("9^8^7"), read_plain("(9^8)^7"))

    def test_the_same_seed_gives_the_same_entries(self):
        def some(seed):
            rng = random.Random(seed)
            return [spelling.spell(entries.entry(rng, 30)[1], rng, "hu", 1) for _ in range(200)]

        self.assertEqual(some("a"), some("a"))
        self.assertNotEqual(some("a"), some("b"))


def dies_at_two(given, part):
    if any("two" in line for _, line in part):
        os._exit(1)
    return collections.Counter({("asked", ""): len(part)}), [], []


class Trouble(unittest.TestCase):
    def test_a_calculator_that_dies_or_talks_nonsense(self):
        dies = [sys.executable, "-c", "import sys\nfor line in sys.stdin:\n    if 'x' in line: sys.exit(3)\n    print('{}', flush=True)", "ignored"]
        replies = Engine(dies).ask(["1", "x", "2"], "en", 5)
        self.assertEqual(replies[0], {})
        self.assertIn("code 3", replies[1])
        self.assertEqual(replies[2], {})
        babbles = [sys.executable, "-c", "import sys\nfor line in sys.stdin: print('[1', flush=True)"]
        self.assertIn("not JSON", Engine(babbles).ask(["1"], "en", 5)[0])

    def test_a_calculator_says_as_much_as_it_was_asked_and_ends_well(self):
        for end, what in (
            ("", ""),
            ("sys.exit(7)", "code 7"),
            ("print('{}')", "one line more"),
            ("print('{}\\n' * 9 + '{')", "10 lines more"),
            ("os.abort()", "code -6"),
        ):
            says = f"import os, sys\nfor line in sys.stdin: print('{{}}', flush=True)\n{end}"
            for texts in (["1"], ["1", "2", "3"]):
                with self.subTest(end=end, texts=len(texts)):
                    *others, last = Engine([sys.executable, "-c", says]).ask(texts, "en", 5)
                    self.assertEqual(others, [{}] * (len(texts) - 1))
                    self.assertIn(what, str(last)) if what else self.assertEqual(last, {})

    def test_who_works_slowly_is_not_asleep(self):
        """On a busy machine a reply may need minutes by the clock. Only who does nothing in all that time is given up."""
        slow = [sys.executable, "-c", "import sys, time\nfor line in sys.stdin:\n time.sleep(4)\n print('{}', flush=True)"]
        for step, said in ((0.01, {}), (0, "hang: no reply within 30 seconds")):
            work = itertools.count(1, step)
            with self.subTest(step=step), mock.patch.multiple(engine, SLEEP=1, work_of=lambda pid: next(work)):
                self.assertEqual(Engine(slow).ask(["1"], "en", 5), [said])

    def test_a_calculator_that_takes_all_the_memory(self):
        greedy = "import sys\nfor line in sys.stdin:\n    if 'x' in line: kept = bytearray(7 << 30)\n    print('{}', flush=True)"
        self.assertIn("MemoryError", Engine([sys.executable, "-c", greedy, "ignored"]).ask(["1", "x"], "en", 5)[1])

    def test_the_build_the_page_has_is_asked_as_the_page_asks(self):
        with tempfile.TemporaryDirectory() as place, mock.patch.dict(os.environ, ENGINE=f"{place}/calc.wasm"):
            with self.assertRaises(SystemExit) as nothing:
                self.whole_tool().built("shipped")
            self.assertIn("tools/build.sh", str(nothing.exception))
            Path(place, "calc.wasm").write_bytes(a_page_engine())
            engine = Engine(self.whole_tool().built("shipped"), 1000)
            self.assertEqual(engine.ask(["1", "2\u20283", ""], "hu", 5), [{"said": "yes"}] * 3)
            self.assertEqual(engine.ask(["1"], "en", 5), [{"said": "no!"}])
            self.assertEqual(engine.ask(["1"], "hu", 6), [{"said": "no!"}])
            self.assertEqual(Engine(engine.command, 1001).ask(["1"], "hu", 5), [{"said": "no!"}])
            self.assertIn("unreachable", engine.ask(["1"], "hu", 7)[0])

    def test_late_is_dearer_than_the_budget_and_than_ordinary_work(self):
        for grace, unit, ordinary, late in (
            (2, 2.0, 0.8, True),
            (2, 2.0, 1.4, False),
            (2, 1.5, 0.5, False),
            (5, 2.0, 0.8, False),
            (5, 4.5, 1.4, True),
        ):

            def ask(engine, texts, *_):
                engine.took = [(ordinary if texts == [YARDSTICK[0]] else unit) * 1e-9 * engine.budget]

            with self.subTest(grace=grace, unit=unit, ordinary=ordinary), mock.patch.object(Engine, "ask", ask):
                self.assertEqual(Engine([], 2 * 10**9, grace).overrun("", "en", 5) is not None, late)

    def whole_tool(self):
        place = importlib.util.spec_from_file_location("whole_tool", Path(__file__).parent.with_suffix(".py"))
        tool = importlib.util.module_from_spec(place)
        place.loader.exec_module(tool)
        return tool

    def test_a_process_that_dies_is_reported(self):
        tally, (lost,), _ = self.whole_tool().alone(os.abort)
        self.assertEqual((tally["quarrel", ""], lost["status"]), (1, "quarrel"))
        self.assertIn("died", lost["what"])

    def test_a_process_that_dies_takes_nothing_else_with_it(self):
        tool = self.whole_tool()
        tool.listed = dies_at_two
        with tempfile.NamedTemporaryFile("w", suffix=".tsv") as lines:
            lines.write("one\ntwo\nthree\n")
            lines.flush()
            tally, (lost,), *_ = tool.run(argparse.Namespace(list=lines.name, jobs=3, first=0, count=0, seconds=0))
        self.assertEqual((tally["asked", ""], tally["quarrel", ""]), (3, 1))
        self.assertIn("died", lost["what"])

    def test_the_root_of_a_long_number_is_found_at_once(self):
        long = gmpy2.mpz(2) ** 1247907  # the power is three times a prime, and trying every number up to it takes minutes
        before = time.process_time()
        for n, root in (
            (long, (2, 1247907)),
            (long**3, (2, 3743721)),
            ((long - 1) ** 3, (long - 1, 3)),
            (long - 1, (long - 1, 1)),
            (gmpy2.mpz(1031) ** 77, (1031, 77)),
            (gmpy2.mpz(12) ** 6, (12, 6)),
            (gmpy2.mpz(72), (72, 1)),
            (gmpy2.mpz(1), (1, 1)),
        ):
            self.assertEqual(with_mpmath.root_of(n), root)
        self.assertLess(time.process_time() - before, 10)

    def test_numbers_too_small_to_be_written_are_not(self):
        for text in ("(sin(9 × π) − 10^(−714))^(10^26)", "cos((sin(π) + 10^(−2598))^(10^6))"):  # written out they would end the process
            with self.subTest(entry=text):
                self.assertEqual(with_mpmath.answer(read_plain(text), 20).kind, "unsure")

    def test_the_calculator_that_answers_with_their_digits_is_right(self):
        """Where it refuses or errs, the tests of whole runs would name what is not spoiled."""
        for text in ("205022!", "205023!", "−205023!", "exp(100000)", "2^96270 + cos(2)", "10^300000 + √2"):
            with self.subTest(entry=text):
                case = Case("", "", read_plain(text), text, "en", 5)
                (said,) = Engine(STAND_IN).ask([text], "en", 5)
                self.assertEqual(judge(case, said, Truth(with_mpmath.answer(case.tree, 5))).status, "ok")

    def test_where_the_references_take_too_long_the_rest_is_still_asked(self):
        """What a first look tells needs none of them."""
        tool = self.whole_tool()
        replies = {"1 ÷ 7^30000": shown_as("0", "0" * 5), "1 ÷ 7^40000": {"kind": "much"}, "sin(1)": shown_as("0", "84147")}
        engine = Engine(["not started"])
        referee = tool.Referee(engine, 0)
        self.addCleanup(lambda: referee.pari.close())

        def slow(tree, digits, pari):
            raise tool.Late

        with mock.patch.object(tool, "truth", slow):
            for text, said in replies.items():
                referee.one(Case(text, "listed", read_plain(text), text, "en", 5), {"entry": text, "link": text, **said}, 0)
        self.assertEqual([(f["text"], f["status"]) for f in referee.failures], [(text, "wrong") for text in list(replies)[:2]])
        self.assertEqual(referee.tally["unsures", "the references took too long"], 1)

    def test_a_referee_that_breaks_down_loses_one_entry(self):
        tool = self.whole_tool()
        referee = tool.Referee(Engine([sys.executable, "-c", "import sys\nfor line in sys.stdin: print('{}', flush=True)", "ignored"]), 0)
        self.addCleanup(lambda: referee.pari.close())
        sound = referee.verdict
        referee.verdict = lambda case, reply, true: 1 // 0 if case.text == "2" else sound(case, reply, true)
        referee.batch([Case(text, "listed", read_plain(text), text, "en", 5) for text in "123"])
        self.assertEqual([(f["text"], f["status"]) for f in referee.failures], [("1", "wrong"), ("2", "quarrel"), ("3", "wrong")])
        self.assertIn("broke down", referee.failures[1]["what"])


def a_page_engine():
    """A module with the page's way in. It says yes to Hungarian, five digits and a budget of 1000, breaks down at seven digits and says no to the rest."""

    def sized(data):
        return bytes([len(data)]) + data

    def section(number, *items):
        return bytes([number]) + sized(bytes([len(items)]) + b"".join(items))

    i32, f64, get, const, end = b"\x7f", b"\x7c", b"\x20", b"\x41", b"\x0b"
    kinds = [([i32], [i32]), ([i32, i32, i32, i32, f64], [i32]), ([], [i32]), ([], [])]
    is_five, is_seven = (get + b"\x03" + const + bytes([n]) + b"\x46" for n in (5, 7))
    is_thousand = get + b"\x04" + b"\x44" + struct.pack("<d", 1000) + b"\x61"
    evaluate = is_seven + b"\x04\x40\x00" + end + const + b"\x00" + const + b"\x20" + get + b"\x02" + is_five + b"\x71" + is_thousand + b"\x71\x1b"
    names = [b"alloc", b"eval", b"out_len", b"reset"]
    return b"".join(
        (
            b"\0asm\1\0\0\0",
            section(1, *(b"\x60" + b"".join(bytes([len(side)]) + b"".join(side) for side in kind) for kind in kinds)),
            section(3, *(bytes([n]) for n in range(4))),
            section(5, b"\x00\x01"),
            section(7, sized(b"memory") + b"\x02\x00", *(sized(name) + bytes([0, n]) for n, name in enumerate(names))),
            section(10, *(sized(b"\x00" + body + end) for body in (const + b"\xc0\x00", evaluate, const + b"\x0e", b""))),
            section(11, *(b"\x00" + const + at + end + sized(text) for at, text in ((b"\x00", b'{"said":"yes"}'), (b"\x20", b'{"said":"no!"}')))),
        )
    )


def run_copy(change, options, engine=" ".join(STAND_IN)):
    """The whole tool, started as a person starts it, from a copy in which one thing is changed: (file, old, new)."""
    file, old, new = change
    with tempfile.TemporaryDirectory() as place:
        shutil.copy(HERE.with_suffix(".py"), place)
        shutil.copytree(HERE, Path(place) / "oracle", ignore=shutil.ignore_patterns("__pycache__"))
        changed = Path(place) / "oracle" / file
        text = changed.read_text()
        assert old in text, old
        changed.write_text(text.replace(old, new, 1))
        return subprocess.run([sys.executable, f"{place}/oracle.py", "--engine", engine, *options.split()], capture_output=True, text=True)


class ASilentReference(unittest.TestCase):
    """What a reference does not say accuses nobody, so one that says nothing must be noticed by itself. Tried on copies of the whole tool."""

    SAYS = {"PARI says": "silent: PARI", "PARI's": "silent: PARI", "PARI knows": "that one reference alone", "mpmath says": "silent: mpmath"}
    WAYS = {
        "PARI says nothing": ("with_pari.py", 'if said and said[-1].startswith("1|"):', "if False:"),
        "PARI's file cannot be read": ("pari.gp", "low(x) = ", "low(x = "),
        "PARI knows nothing long": (
            "with_pari.py",
            'if said and said[-1].startswith("1|"):',
            'if said[-1].startswith("1|") and len(source(tree)) < 45:',
        ),
        "mpmath says nothing": ("with_mpmath.py", "    return evaluated(work, digits)\n", '    return Outcome("unsure", why="nothing")\n'),
        "nothing is wrong": ("with_pari.py", "", ""),
        "the making tells nothing": ("entries.py", "if maker.known[0] is tree else", "if False else"),
        "nothing is wrong with the making": ("entries.py", "", ""),
    }

    def test_the_run_is_red(self):
        def run(way):
            making = " --family twins --unaided" if way[0] == "entries.py" else ""
            return run_copy(way, "--clean --seed quietly --count 200 --jobs 2 --shrugs 100" + making)

        with concurrent.futures.ThreadPoolExecutor(2) as pool:
            for name, done in zip(self.WAYS, pool.map(run, self.WAYS.values())):
                with self.subTest(name):
                    self.assertEqual(done.returncode, int(not name.startswith("nothing is wrong")), done.stdout[-600:] + done.stderr[-600:])
                    for start, words in self.SAYS.items():  # each of the two checks by itself, as one may stand in for the other
                        self.assertTrue(not name.startswith(start) or words in done.stdout, done.stdout[-600:])


class OneAnswerToEverything(unittest.TestCase):
    """Two replies that are the same never contradict each other, and what the making of an entry rules out is seldom said: these steps need more."""

    KINDS = ["cant", "much", "no", "none", "notyet", "number", "offline", "open", "over", "pardon", "true", "false", "unfinished"]
    STEPS = ["--family twins --unaided --budget 100000000 --shrugs 30", "--twice", "--budgets 100000,1000000", "--small-limits --usual stand-in"]

    def test_the_run_is_red(self):
        def run(asked):
            engine = f"{sys.executable} {HERE / 'one_answer.py'} {asked[0]}"
            tool = [sys.executable, str(HERE.with_suffix(".py")), "--engine", engine, "--clean", "--no-clock", "--jobs", "1"]
            return subprocess.run([*tool, "--seed", "one", "--count", "100", *asked[1].split()], capture_output=True, text=True)

        asked = [(kind, step) for kind in self.KINDS for step in self.STEPS]
        with concurrent.futures.ThreadPoolExecutor(4) as pool:
            for (kind, step), done in zip(asked, pool.map(run, asked)):
                with self.subTest(kind=kind, step=step):
                    self.assertEqual((done.returncode, "oracle: " in done.stdout), (1, True), done.stdout[-600:] + done.stderr[-600:])


class SmallLimits(unittest.TestCase):
    def test_it_says_what_is_wrong(self):
        """A calculator beside itself knows nothing less, and one that is wrong now and then contradicts the other."""
        spoiled = " ".join([sys.executable, str(HERE / "spoiler.py"), "4", *STAND_IN])
        for command, said, never in (("stand-in", "they are hardly met", "pairs apart"), (spoiled, "pairs apart", "every pair agrees")):
            with self.subTest(command=command):
                asked = "--small-limits --usual stand-in --family roots --clean --seed small --count 100 --jobs 1".split()
                done = subprocess.run([sys.executable, str(HERE.with_suffix(".py")), "--engine", command, *asked], capture_output=True, text=True)
                self.assertEqual(
                    (done.returncode, said in done.stdout, never in done.stdout), (1, True, False), done.stdout[-600:] + done.stderr[-600:]
                )


class OneReplyInAThousand(unittest.TestCase):
    """The whole tool, started as a person starts it, on a calculator that is right but for one reply in so many: it names these and no others."""

    def spoiled_run(self, every, count):
        spoiler = [sys.executable, str(HERE / "spoiler.py"), str(every), *STAND_IN]
        asked = f"--clean --no-clock --seed spoiled --count {count} --jobs 4 --tries 0 --shrugs 100 --budget 20000000000".split()
        with tempfile.NamedTemporaryFile("r", suffix=".json") as result:
            done = subprocess.run(
                [sys.executable, str(HERE.with_suffix(".py")), "--engine", " ".join(spoiler), *asked, "--json", result.name],
                capture_output=True,
                text=True,
            )
            found = json.load(result)["failures"]
        batch_of, changed = Trouble.whole_tool(self).batch_of, []
        for cases in (batch_of("spoiled", i, True)[0] for i in range(count // 100)):
            if picked := [c for c in cases if chosen(c.text, every)]:
                texts, asked = [c.text for c in picked], (picked[0].locale, picked[0].digits)
                honest, given = Engine(STAND_IN).ask(texts, *asked), Engine(spoiler).ask(texts, *asked)
                changed += [c.name for c, right, wrong in zip(picked, honest, given) if right != wrong]
        return done, found, sorted(changed)

    def test_it_is_found(self):
        """Beside these it names only what this calculator itself refuses for no other reason than that neither reference has an answer."""
        done, failures, changed = self.spoiled_run(1000, 3000)
        found = sorted(f["name"] for f in failures if f["name"] in changed)
        self.assertEqual((done.returncode, found), (1, changed), done.stdout[-1500:] + done.stderr[-600:])
        others = [f for f in failures if f["name"] not in changed]
        self.assertEqual([f for f in others if f["reply"]["kind"] not in ("cant", "much") or not f["what"].startswith("refused: ")], [])
        self.assertLess(len(others), 6)
        self.assertIn(len(changed), range(2, 7))  # about three in three thousand


class TooManyExcuses(unittest.TestCase):
    def test_the_run_is_red(self):
        """Every wrong digit is excused here, and then only their number can tell."""
        spoiled = " ".join([sys.executable, str(HERE / "spoiler.py"), "{}", *STAND_IN])
        line = '    if verdict.status == "wrong" and ('
        excuse = '    if verdict.status == "wrong" and verdict.what.startswith("digits: "):\n        return Verdict("known", LARGE)\n'
        change = ("judge.py", line, excuse + line)
        for every, code in ((4, 1), (100, 0)):
            with self.subTest(every=every):
                done = run_copy(change, "--clean --seed lenient --count 200 --jobs 2 --shrugs 100 --tries 0", spoiled.format(every))
                self.assertEqual(done.returncode, code, done.stdout[-600:] + done.stderr[-600:])
                self.assertEqual("faults that are known" in done.stdout, bool(code))


class AtTheLimitsOfForms(unittest.TestCase):
    MOST_TERMS, MOST_PIECES = 256, 16  # the usual limits of the calculator

    def terms(self, tree):
        """How many terms there are when a sum is multiplied out; a root or a function around it changes nothing."""
        match tree:
            case ("add" | "sub", a, b):
                return self.terms(a) + self.terms(b)
            case ("mul" | "div", a, b):
                return self.terms(a) * self.terms(b)
            case ("rel", _, a, _) | ("pow", a, _) | ("neg", a):
                return self.terms(a)
            case ("call", "sin" | "cos" | "tan", _) | ("call", "sqrt", ("num", *_)):
                return 1
            case ("call", _, a):
                return inside if (inside := self.terms(a)) > 2 else 1  # two terms are a root in a root, one piece
        return 1

    def test_a_good_part_goes_past_each_limit(self):
        many, exactly, pieces, primes = 0, 0, 0, 0
        for i in range(600):
            _, tree, _ = entries.entry(random.Random(f"limits:{i}"), 30, "limits")
            terms, calls = self.terms(tree), {t for t in walk(tree) if t[0] == "call"}
            many += terms > self.MOST_TERMS
            exactly += terms == self.MOST_TERMS
            pieces += (
                sum(t[1] in ("sin", "cos", "tan") or t[1] == "sqrt" and t[2][0] in ("add", "sub") and self.terms(t[2]) == 2 for t in calls)
                > self.MOST_PIECES
            )
            under = [int(t[2][1]) for t in calls if t[1] == "sqrt" and t[2][0] == "num"]
            primes += len({p for p in range(2, 150) if any(n % p == 0 for n in under) and gmpy2.is_prime(p)}) > self.MOST_PIECES
        for what, count, least in (
            ("terms", many, 90),
            ("just as many terms", exactly, 60),
            ("roots with a root in them", pieces, 60),
            ("primes under the roots", primes, 30),
        ):
            with self.subTest(what=what):
                self.assertGreater(count, least)


class WhatNoControlMayBe(unittest.TestCase):
    def test_a_form_the_document_allows(self):
        """The square of a prime above 8192 may stay under a long root, so nobody has to notice that; under a short one it may not."""
        for form, under, made in (
            ("9764159 √536879389", "√51185437216675226161309", False),
            ("8209 √7411", "√499410103891", True),
            ("2 √536879389", "√2147517556", True),
        ):
            entry, rng = read_plain(under), random.Random(form)
            said = shown_as("1", "0" * 20, exact=form)
            forms = {controls.not_simple(rng, Case("", "", entry, under, "en", 20), said, None)["exact"] for _ in range(40)}
            with self.subTest(form=form):
                self.assertEqual(under in forms, made)

    def test_a_round_number_the_document_allows(self):
        """Who rounds up shows 1.000… for 0.999…, and where the document asks for no proof of the side nobody has to notice that."""
        for entry, made in (
            ("((2^10000 − 5) ÷ (2^10000 + 5))^32 ÷ ((10^5000000 + 8) ÷ (10^5000000 − 1))^6", True),
            ("cos(10^(−600))", False),
            ("((2^10000 − 5) ÷ (2^10000 + 5))^32", True),
            ("√(1 − 10^(−3000))", True),
            ("tanh(10^30)", True),
        ):
            case = Case("", "", read_plain(entry), entry, "en", 5)
            said = {"entry": entry, "link": entry, **shown_as("0", "99999")}
            with self.subTest(entry=entry):
                rounded = controls.rounded(random.Random(1), case, said, None)
                self.assertEqual(bool(rounded), made)
                if made:
                    self.assertEqual(judge(case, rounded, Truth(with_mpmath.answer(case.tree, 5))).status, "wrong")

    def test_a_form_that_cannot_be_told_is_not_right(self):
        case = Case("", "", read_plain("sin(1) + 1 ÷ 3"), "sin(1) + 1 ÷ 3", "en", 20)
        said = {"entry": case.text, "link": case.text, **reply(with_mpmath.answer(case.tree, 20), 20), "exact": "(1 + 3 sin(1)) ÷ 3"}
        true = Truth(with_mpmath.answer(case.tree, 20))
        for equal, near, status in ((True, None, "ok"), (None, True, "ok"), (None, False, "wrong"), (None, None, "unsure"), (False, True, "wrong")):
            with self.subTest(equal=equal, near=near):
                with mock.patch.multiple(with_mpmath, are_equal=lambda a, b: equal, differ_by_less=lambda a, b, digits: near):
                    self.assertEqual(judge(case, said, true).status, status)
                    clumsy = judge(case, {**said, "exact": "(2 + 6 sin(1)) ÷ 6"}, true)
                    self.assertEqual(clumsy.status, "wrong", clumsy.what)

    def test_a_form_known_by_its_digits_is_the_value_beyond_those_shown(self):
        case = Case("", "", read_plain("sin(1) + 1 ÷ 3"), "sin(1) + 1 ÷ 3", "en", 20)
        said = {"entry": case.text, "link": case.text, **reply(with_mpmath.answer(case.tree, 20), 20)}
        true = Truth(with_mpmath.answer(case.tree, 20))
        with mock.patch.object(with_mpmath, "are_equal", lambda a, b: None):
            for form, status in (
                ("(1 + 3 sin(1)) ÷ 3", "ok"),
                ("(1 + 3 sin(1) + 10^(−25)) ÷ 3", "wrong"),
                ("(1 + 3 sin(1) + 10^(−29)) ÷ 3", "wrong"),
            ):
                with self.subTest(form=form):
                    verdict = judge(case, {**said, "exact": form}, true)
                    self.assertEqual((verdict.status, "another number" in verdict.what), (status, status == "wrong"), verdict.what)


class TheFormIsLookedAtFirst(unittest.TestCase):
    ENTRY = read_plain("sin(1) + 1 ÷ 3")
    RIGHT, FALSE = "(1 + 3 sin(1)) ÷ 3", "(1 + 3 sin(2)) ÷ 3"

    def verdict(self, true, **other):
        case = Case("", "", self.ENTRY, plain(self.ENTRY), "en", 20)
        return judge(case, {"entry": case.text, "link": case.text, **reply(with_mpmath.answer(self.ENTRY, 20), 20), **other}, true)

    def test_a_false_form_is_wrong_where_the_references_cannot_tell_the_value(self):
        silent = Truth(Outcome("unsure"), "not settled")
        for form, status in ((self.RIGHT, "ok"), (self.FALSE, "wrong"), ("1/3", "wrong"), ("1 ÷", "wrong")):
            with self.subTest(form=form):
                self.assertEqual(self.verdict(silent, exact=form).status, status)
        # what the form is worth, the entry is worth
        self.assertIn("digits: should be", self.verdict(silent, exact=self.RIGHT, frac="17480431814122983988").what)
        with mock.patch.multiple(with_mpmath, are_equal=lambda a, b: None):
            self.assertEqual(self.verdict(silent, exact=self.RIGHT).status, "unsure")

    def test_whatever_is_excused_no_false_form_is(self):
        """Every fault of the digits is taken for one that is known here."""
        with mock.patch("judge.OF_LARGE", "digits: "), mock.patch.object(closed, "large_shared", lambda tree: True):
            for form, status in ((self.RIGHT, "known"), (self.FALSE, "wrong")):
                with self.subTest(form=form):
                    self.assertEqual(self.verdict(Truth(with_mpmath.answer(self.ENTRY, 20)), frac="0" * 20, exact=form).status, status)

    def test_a_form_that_cannot_be_compared_hides_no_wrong_digit(self):
        with mock.patch.multiple(with_mpmath, are_equal=lambda a, b: None, differ_by_less=lambda a, b, digits: None):
            true = Truth(with_mpmath.answer(self.ENTRY, 20))
            self.assertEqual(self.verdict(true, exact=self.RIGHT).status, "unsure")
            self.assertEqual(self.verdict(true, exact=self.RIGHT, frac="0" * 20).status, "wrong")


class MadeWrongOnPurpose(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        """Side by side: each part is one process at work."""
        cls.pool = concurrent.futures.ProcessPoolExecutor(4)
        cls.addClassCleanup(cls.pool.shutdown)
        cls.controls = [cls.pool.submit(controls_caught, i) for i in range(4)]

    def test_every_way_to_be_wrong(self):
        total = collections.Counter()
        for part in self.controls:
            tally, slipped = part.result()
            self.assertEqual(slipped, [])
            total += tally
        print("made wrong on purpose:", ", ".join(f"{name} {total[name]}" for name in controls.CONTROLS))
        for name in controls.CONTROLS:
            self.assertGreaterEqual(total[name], 3, name)


def main():
    signal.signal(signal.SIGALRM, signal.SIG_IGN)
    result = unittest.main(module=__name__, argv=["oracle"], exit=False).result
    return 0 if result.wasSuccessful() and result.testsRun >= 8 else 1


if __name__ == "__main__":
    sys.exit(main())
