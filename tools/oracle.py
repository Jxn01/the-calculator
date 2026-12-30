#!/usr/bin/env python3
"""The referee: puts random entries to the calculator, to mpmath and to PARI, and compares every digit and every kind of answer.

    tools/oracle.py                             a sample of about 40 seconds with a new seed, which is printed
    tools/oracle.py --seed 7 --count 250000     so many entries; the same seed gives the same ones
    tools/oracle.py --again 7:12:34             one entry of an earlier run, with everything there is to know about it
    tools/oracle.py --entry "1 ÷ 3" --digits 9  one entry typed here, in the clean notation of docs/reply.md
    tools/oracle.py --list found                the entries that once found something; also `waiting` and `slow`, for faults not mended yet
    tools/oracle.py --twice --count 5000        every entry beside the same value written in another way: do the replies agree, and the costs?
    tools/oracle.py --budgets --count 5000      every entry with small and large budgets: a larger one may only end an `over`
    tools/oracle.py --small-limits --family roots
                                                every entry also put to a calculator whose forms may only be short: it may know less, and say nothing else
    tools/oracle.py --family twins --unaided    one number written twice, or two that nearly are one: which it is, the making tells, so it needs no reference
    tools/oracle.py --self-test                 the referee on trial: known values, and replies made wrong on purpose

Ends with 0 only when no reply was wrong, the references did not contradict each other, and every reply made wrong on purpose was caught.
"""

import argparse
import collections
import concurrent.futures.process
import json
import os
import random
import re
import shlex
import signal
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE / "oracle"))
import controls
import entries
import pulse
import reasons
import rewrite
import spelling
import typed
import with_mpmath
from agree import ALIKE, ANSWERS, APART, ONE_ONLY, VALUES, agree, grown
from engine import GRACE, LARGEST, PATIENCE, STRICT, UNIT, Engine
from judge import NOTHING, ROUND, Case, Truth, Wrong, check_kind, deep, judge, judge_by_making, shown, truth, value_tree
from outcome import Outcome, reply as as_reply
from shrink import shrink
from trees import plain, read_plain, shape, size, walk
from with_pari import Pari

BATCH = 100
TYPED = 0.05  # of all entries
BUDGETS = [None, None, 10**9, 10**8]  # none is the calculator's own largest
DIGITS_OF = {"vanishing": [20, 20, 50, 50, 300, 1000, 2000, 5000], "sides": [5, 20, 50, 300, 1000, 2000]}  # when it is asked by itself
DIGITS = [0, 3, 5, 8, 12, 12, 15, 20, 20, 30, 30, 30, 50, 50, 80, 120, 300, 1000]
RISING = f"100000,1000000,10000000,{LARGEST}"
LONGEST = 15  # seconds for one entry
LIMIT = 10  # per cent of shrugs that are too many
VALUED = 60  # per cent of pairs that need a value for their agreement to mean anything
UNCONFIRMED = 3  # per cent that one reference alone or none could tell and are too many, in a run of all families
OF_ONE_FAMILY = 10  # the same where only one is asked
MOST_SPENT = 0.1  # per cent of replies that used up the largest budget and are too many
KNOWN = 0.5  # per cent of known faults that are too many: an excuse for more than what it was made for hides something new
HARD = {"next to one": 90, "beyond digits": 95, "beside giants": 80, "giants": 60, "towers": 40, "long parts": 40, "together": 30, "exponents": 30}
FEW = 10  # entries: so many of a sort are never too many
MADE = {
    "twins": 45,
    "powers of e": 45,
    "beside giants": 15,
    "next to one": 20,
    "beyond digits": 95,
}  # per cent of a family of which the making tells something, at least
SHOWN = 12  # failures printed in full
SMALL = {  # the limits of forms for --small-limits: so small that a fault behind one of them shows
    "CALC_MOST_TERMS": 6,
    "CALC_MOST_PIECES": 4,
    "CALC_MOST_TERMS_OF_PRODUCT": 4,
    "CALC_PAIRS_A_TERM": 4,
    "CALC_LONGEST_FACTOR": 64,
}
MET = 5  # per cent of entries of which that calculator has to know less; else the limits are not tried
STAND_IN = [sys.executable, str(HERE / "oracle" / "stand_in.py")]
SHIPPED = ["node", str(HERE / "oracle" / "shipped.mjs")]
sys.set_int_max_str_digits(0)


DEAR = 0.05  # seconds: what costs less than this is never dear
UNLIKE = 20  # times


class Late(Exception):
    pass


SPENT = "over: the whole budget used"
TOO_LONG = "the references took too long"


def late(*_):
    raise Late


def in_time(ask, *args):
    """What it returns, or `Late` when that takes too long."""
    signal.setitimer(signal.ITIMER_REAL, LONGEST)
    try:
        return ask(*args)
    finally:
        signal.setitimer(signal.ITIMER_REAL, 0)


def some_text(rng, locale):
    """An entry of any family as a person might write it."""
    while True:
        _, tree, _ = entries.entry(rng, 12)
        if not any(t[0] == "later" for t in walk(tree)):
            return spelling.spell(tree, rng, locale, 1)


def digits_asked(rng, only):
    """One of the usual numbers of digits, or any other."""
    if only in DIGITS_OF or rng.random() < 0.5:
        return rng.choice(DIGITS_OF.get(only, DIGITS))
    return entries.size(rng, 1, 1000)


def batch_of(seed, index, clean=False, only=None):
    """The entries of one batch: one language, one number of digits, one start of the calculator."""
    rng = random.Random(f"{seed}:{index}")
    only, all_typed = (None, True) if only == "typed" else (only, False)
    locale, digits = rng.choice(["en", "hu"]), digits_asked(rng, only)
    budget = rng.choice(BUDGETS)
    cases = []
    for i in range(BATCH):
        name = f"{seed}:{index}:{i}"
        if not clean and (rng := random.Random(f"typed {name}")).random() < (1 if all_typed else TYPED if only is None else 0):
            text, tree, right = typed.entry(rng, locale, lambda: some_text(rng, locale))
            cases.append(Case(name, "typed", tree, text, locale, digits, only=right))
            continue
        rng = random.Random(name)
        family, tree, never = entries.entry(rng, digits, only)
        while known_slow(tree):
            family, tree, never = entries.entry(rng, digits, only)
        text = (
            plain(tree, "," if locale == "hu" else ".")
            if clean or rng.random() < 0.15
            else spelling.spell(tree, rng, locale, rng.choice([0, 0.5, 1, 1]))
        )
        cases.append(Case(name, family, tree, text, locale, digits, never))
    return cases, budget


def known_slow(tree):
    """Entries that use up any budget and would hold up a long run. Some stand in slow.tsv, to be asked by themselves."""
    for t in walk(tree):
        if t[0] == "call" and t[1] in ("ln", "log") and any(stories(below) > 3 for below in walk(t)):
            return True
        if t[0] == "fact" and (t[1][0] == "fact" or t[1][0] == "num" and int(t[1][1]) > 5 * 10**7) and tree[0] != "fact":
            return True
    return False


def stories(tree):
    """How high a tower of powers is."""
    return 1 + stories(tree[2]) if tree[0] == "pow" else stories(tree[1]) if tree[0] == "neg" else 1


class Referee:
    shortened = 0  # failures made shorter by this process: one costs up to a quarter of a minute

    def __init__(self, engine, tries, clock=True):
        self.engine, self.tries, self.clock, self.pari = engine, tries, clock, Pari()
        self.tally = collections.Counter()
        self.fresh = self.unaided = False
        self.failures = []
        self.wishes = []  # what went unanswered although the references know it

    def verdict(self, case, reply, true=None):
        if isinstance(reply, str):
            return None, ("wrong", reply, [])
        if self.unaided:
            v = judge_by_making(case, reply)
            return None, (v.status, v.what, v.notes)
        true = true or truth(case.tree, case.digits, self.pari)
        v = judge(case, reply, true)
        return true, (v.status, v.what, v.notes)

    def verdict_in_time(self, case, reply, true=None):
        """Where the references take too long, what needs none of them is still asked."""
        nothing = Truth(Outcome("unsure"), alone=TOO_LONG)
        for known in (true, nothing):
            try:
                return in_time(self.verdict, case, reply, known)
            except Late:
                self.pari.close()
        return nothing, ("unsure", TOO_LONG, [])

    def fails(self, status, what, engine):
        """For the shrinker: does it still fail in the same way?"""
        sort = what.partition(":")[0]

        def of(cases):
            out = []
            for case in cases:  # one digit count may have changed, so one start each time it does
                (reply,) = engine.ask([case.text], case.locale, case.digits)
                _, (now, why, _) = self.verdict(case, reply)
                out.append(now == status and why.partition(":")[0] == sort)
            return out

        def quick(cases):
            replies = engine.ask([c.text for c in cases], cases[0].locale, cases[0].digits)
            out = []
            for case, reply in zip(cases, replies):
                _, (now, why, _) = self.verdict(case, reply)
                out.append(now == status and why.partition(":")[0] == sort)
            return out

        return quick if status != "quarrel" else of

    def references_answer(self):
        """A reference that is silent accuses nobody, so it is asked for what is known."""
        for name, answer in (("mpmath", with_mpmath.answer), ("PARI", self.pari.answer)):
            try:
                missing = in_time(pulse.missing, answer)
            except Late:
                self.pari.close()
                missing = ["no answer in time"]
            self.tally["silent" if missing else "present", name] += 1
            if missing:
                self.tally["does not know", f"{name}: {missing[0]}"] += 1

    def batch(self, cases):
        if not self.unaided:
            self.references_answer()
        self.replies(cases)
        if not self.unaided:
            self.references_answer()

    def replies(self, cases):
        if self.fresh:
            for case in cases:
                (reply,) = self.engine.ask([case.text], case.locale, case.digits)
                self.one(case, reply, self.engine.took[0])
            return
        replies = self.engine.ask([c.text for c in cases], cases[0].locale, cases[0].digits)
        for case, reply, seconds in zip(cases, replies, self.engine.took):
            self.one(case, reply, seconds)

    def one(self, case, reply, seconds):
        started = time.monotonic()
        true = None
        try:
            true, (status, what, notes) = self.verdict_in_time(case, reply)
            if status == "ok" and true and not true.alone and case.only != typed.NOT_PARDON:
                in_time(self.spoil, case, reply, true)
        except Late:
            self.pari.close()
            status, what, notes = "unsure", TOO_LONG, []
        except Exception as why:  # one entry is lost and reported, not all the others with it
            self.pari.close()
            status, what, notes = "quarrel", f"the referee broke down: {why!r}"[:300], []
        first = reply
        true, (status, what, notes), reply = self.to_the_end(case, true, (status, what, notes), reply, seconds)
        engine = self.engine if reply is first else Engine(self.engine.command, None)
        if what == SPENT:
            self.tally["which are spent", f"{case.name}  {case.digits}  {plain(case.tree)[:300]}"] += 1
        self.tally["asked", case.family] += 1
        self.tally[status, case.family] += 1
        if case.family == "listed" and (
            status == "ok" or status == "shrug" and case.name.startswith("slow")
        ):  # there an honest refusal in time is enough
            self.tally["holds", f"{case.name}  {case.text}"] += 1
        if status in ("shrug", "unsure", "known"):
            self.tally[status + "s", what] += 1
        if status == "known":  # all of them, so that each can be looked at
            self.tally["which are known", f"{case.name}  {case.digits}  {plain(case.tree)[:300]}"] += 1
        if status == "unsure" and not self.unaided:  # nobody has said that these are right
            self.tally["which are unsure", f"{case.name}  {case.digits}  {plain(case.tree)[:300]}"] += 1
        if status == "shrug" and true and true.outcome.kind not in ("unsure", "long") and not true.quarrel:
            self.wishes.append(
                [
                    what,
                    case.family,
                    plain(shape(case.tree))[:200],
                    plain(case.tree)[:400],
                    case.digits,
                    self.engine.budget,
                    shown(true.outcome, case.digits)[:200],
                ]
            )
        if (
            status in ("ok", "shrug", "unsure")
            and self.engine.is_late(seconds)
            and (least := self.engine.overrun(case.text, case.locale, case.digits))
        ):
            self.tally["late", case.family] += 1
            if self.clock:
                status, what = "wrong", f"late: {least:.2f} s for a budget of {self.engine.budget}"
            else:
                notes = [*notes, "late, which is no fault here"]
        if status == "wrong" and what.startswith("hang"):
            self.tally["hang", case.family] += 1
        self.tally["made", case.family] += bool(case.never)
        if true and true.alone and status != "unsure":
            self.tally["alone", case.family] += 1
        for note in notes:
            self.tally["notes", note] += 1
            if note.startswith((ROUND, NOTHING)):
                self.tally["other side", json.dumps(self.other_side(case, reply, true, note, engine.budget), ensure_ascii=False)] += 1
        if time.monotonic() - started > 5:
            self.tally["slow", f"{case.name}  {case.text[:100]}"] += 1
        if status in ("wrong", "quarrel") or status == "known" and case.family == "listed":
            self.failures.append(self.failure(case, reply, true, status, what, engine))

    def other_side(self, case, reply, true, note, budget):
        """What is shown as a round number and is known to be none, and what it lacks to that."""
        try:
            apart = in_time(with_mpmath.answer, ("sub", case.tree, value_tree(reply)), 5)
        except Late:
            apart = Outcome("unsure")
        sort, _, why = note.partition(": ")
        said = {k: v for k, v in reply.items() if k not in ("entry", "link", "kind")}
        asked = {"name": case.name, "family": case.family, "locale": case.locale, "digits": case.digits, "budget": budget}
        return {
            "sort": sort,
            "entry": plain(case.tree),
            **asked,
            "said": said,
            "true": shown(true.outcome, case.digits),
            "apart": as_reply(apart, 5),
            "why": why,
        }

    def to_the_end(self, case, true, verdict, reply, seconds):
        """The verdict on what is said in the end, and that reply: an `over` and a hang are asked again before they count."""
        status, what, _ = verdict
        if status == "shrug" and reply["kind"] == "over":
            return self.asked_again(case, true, reply, seconds)
        if status == "wrong" and what.startswith("hang") and self.engine.budget is None:
            return self.hung(case, true, reply)
        return true, verdict, reply

    def asked_again(self, case, true, reply, seconds):
        """An `over` is right where the largest budget answers and takes about as long as the small one is worth, or where a giant uses up any."""
        budget = self.engine.budget
        if budget is not None:
            largest = Engine(self.engine.command, None)
            (later,) = largest.ask([case.text], case.locale, case.digits)
            seconds = largest.took[0]
            if isinstance(later, str):
                return self.hung(case, true, later)
            if later["kind"] != "over":
                true, (status, what, notes) = self.verdict_in_time(case, later, true)
                if status in ("wrong", "known"):
                    return true, (status, what, notes), later
                if seconds < budget * UNIT / 5:
                    return true, ("wrong", f"refused: 'over' for a budget of {budget}, and the answer takes {seconds:.3f} s", []), reply
                return true, ("shrug", "over: a larger budget answers", notes), later
            reply = later
        if reasons.longest(case.tree) > 1_000_000 and seconds < LARGEST * UNIT / 5:
            return true, ("wrong", f"refused: 'over' after {seconds:.3f} s of the largest budget", []), reply
        return self.spent(case, true, reply)

    def spent(self, case, true, reply):
        """An `over` with the largest budget excuses no more than the reply that a number is too long, which takes none."""
        if case.name.startswith("slow"):  # what is in that list is known to use up any budget
            return true, ("shrug", "over: known to be slow", []), reply
        if reasons.longest(case.tree) <= 1_000_000:
            return true, ("wrong", "refused: 'over' with the largest budget, without a reason", []), reply
        true, (status, what, _) = self.verdict_in_time(case, reply | {"kind": "much"}, true)
        return true, (("wrong", what.replace("'much'", "'over'"), []) if status in ("wrong", "known") else ("shrug", SPENT, [])), reply

    def hung(self, case, true, hang):
        """What counts as hanging is given more time. An `over` is no more to blame then than one in time, and a wrong reply is wrong before it is slow."""
        if not hang.startswith("hang"):
            return true, ("wrong", hang, []), hang
        (later,) = Engine(self.engine.command, None, patience=4 * PATIENCE).ask([case.text], case.locale, case.digits)
        if isinstance(later, str):
            return true, ("wrong", hang, []), hang
        if later["kind"] != "over":
            true, (status, what, notes) = self.verdict_in_time(case, later, true)
            if status == "wrong" or self.clock:
                return true, ("wrong", f"{hang}, and then {what}" if status == "wrong" else hang, notes), later
            self.tally["late", case.family] += 1
            return true, (status, what, [*notes, f"{hang}, but one after that, which is no fault here"]), later
        if reasons.longest(case.tree) <= 1_000_000 or not self.neighbours_answered(case):
            return true, ("wrong", hang, []), later
        return self.spent(case, true, later)

    def neighbours_answered(self, case):
        """Whether the same entry with shorter or with longer numbers gets a reply for less, if only that it is not known."""
        largest = Engine(self.engine.command, None)
        found = (largest.ask([plain(tree)], "en", case.digits)[0] for tree in rewrite.resized(case.tree))
        return any(isinstance(reply, dict) and reply["kind"] != "over" for reply in found)

    def spoil(self, case, reply, true):
        """The same reply made wrong must not pass."""
        rng = random.Random(case.name)
        for name in rng.sample(list(controls.CONTROLS), self.tries):
            bad = controls.CONTROLS[name](rng, case, reply, true.outcome)
            if bad is not None:
                caught = judge(case, bad, true).status in ("wrong", "known")
                self.tally["caught" if caught else "missed", name] += 1
                if not caught:
                    self.failures.append(self.failure(case, bad, true, "missed", f"control: {name}", self.engine))

    def failure(self, case, reply, true, status, what, engine):
        out = {
            "name": case.name,
            "family": case.family,
            "status": status,
            "what": what,
            "locale": case.locale,
            "digits": case.digits,
            "budget": engine.budget,
            "text": case.text,
            "reply": reply,
            "true": shown(true.outcome, case.digits) if true else None,
        }
        worth = (
            status != "missed" and case.family != "listed" and not what.startswith(("hang", "late"))
        )  # those take too long to be asked again and again
        if worth and Referee.shortened < 8:
            Referee.shortened += 1
            try:
                short = shrink(case, self.fails(status, what, engine))
                (again,) = engine.ask([short.text], short.locale, short.digits)
                now, _ = self.verdict(short, again)
                out["short"] = {
                    "text": short.text,
                    "digits": short.digits,
                    "reply": again,
                    "true": now.quarrel or shown(now.outcome, short.digits) if now else None,
                }
            except Exception as why:  # a failure is reported even when it cannot be made shorter
                out["short"] = {"text": f"(not made shorter: {why!r})"}
        return out


def work_twice(seed, index, given):
    """Entries beside the same values written in other ways: the replies must agree, and cost about the same."""
    signal.signal(signal.SIGALRM, late)
    cases, budget = batch_of(seed, index, True, given.family)
    budget = given.budget or budget
    pairs = []
    for case in cases[: BATCH // 2]:
        rng = random.Random(f"{case.name}:again")
        ways, tree = rewrite.rewritten(rng, case.tree)
        if tree != case.tree and not known_slow(tree) and not deep(plain(tree), tree):
            mark = "," if case.locale == "hu" else "."
            pairs.append((" and ".join(ways), case, Case(case.name, case.family, tree, plain(tree, mark), case.locale, case.digits)))
    referee = Referee(Engine(given.engine, budget), 0)
    engine, tally = referee.engine, referee.tally
    try:
        if not pairs:
            return tally, [], []
        replies = engine.ask([c.text for _, a, b in pairs for c in (a, b)], pairs[0][1].locale, pairs[0][1].digits)
        took = engine.took
        for i, (ways, a, b) in enumerate(pairs):
            one, two = replies[2 * i : 2 * i + 2]
            tally["asked", a.family] += 1
            sort, what = agree(one, two)
            for case, reply in ((a, one), (b, two)):
                try:
                    if sort != APART:
                        check_kind(case, reply)
                except Wrong as why:
                    sort, what = APART, str(why)
            tally[{ALIKE: "ok", APART: "wrong"}.get(sort, "shrug"), a.family] += 1
            tally["value", a.family] += sort == ALIKE and one["kind"] in VALUES
            if what:
                tally[{ALIKE: "notes", APART: "aparts"}.get(sort, "shrugs"), f"{sort}: {what}"] += 1
            if sort == APART:
                says = [judge_of(referee, c, r) for c, r in ((a, one), (b, two))]
                referee.failures.append(pair_of(a, b, one, two, ways, budget, "apart", what) | {"references": says})
            elif sort == ONE_ONLY:
                referee.wishes.append(pair_of(a, b, one, two, ways, budget, sort, what))
            costs = took[2 * i : 2 * i + 2]
            if max(costs) > DEAR and max(costs) > UNLIKE * min(costs):  # the least of three, as others use this machine too
                for c in range(2):
                    for _ in range(2):
                        engine.ask([(a, b)[c].text], a.locale, a.digits)
                        costs[c] = min(costs[c], engine.took[0])
                if max(costs) > DEAR and max(costs) > UNLIKE * max(min(costs), 0.001):
                    tally["unlike", a.family] += 1
                    referee.wishes.append(pair_of(a, b, one, two, ways, budget, "cost", "") | {"costs": costs})
    finally:
        referee.pari.close()
    return tally, referee.failures, referee.wishes


def on_budgets(given, cases):
    """The same entries with one budget after the other."""
    tally, failures = collections.Counter(), []
    engines = [Engine(given.engine, budget) for budget in given.budgets]
    said = [engine.ask([c.text for c in cases], cases[0].locale, cases[0].digits) for engine in engines]
    for case, *replies in zip(cases, *said):
        tally["asked", case.family] += 1
        steps = [(e, r) for e, r in zip(engines, replies) if not isinstance(r, str)]
        for engine, reply in zip(engines, replies):
            if isinstance(reply, str) and reply.startswith("hang"):  # that is for the clock to judge
                tally["notes", f"no reply in time with a budget of {engine.budget}"] += 1
            elif isinstance(reply, str):
                failures.append(pair_of(case, case, reply, None, f"{engine.budget}", engine.budget, "apart", reply[:80]))
        wrong = changes(steps)
        for n, (engine, reply) in enumerate(steps):  # a calculator that gives up too early, on purpose
            if reply["kind"] == "over" and any(r["kind"] not in ("over", "cant") for _, r in steps[n + 1 :]):
                spoiled = [*steps[:n], (engine, {**reply, "kind": "cant"}), *steps[n + 1 :]]
                tally["caught" if changes(spoiled) else "missed", "an `over` that says `cant`"] += 1
        for one, two, a, b, what in wrong:
            tally["aparts", f"{what} ({one.budget} and {two.budget} units)"] += 1
            f = pair_of(case, case, a, b, what, f"{one.budget} and {two.budget}", "apart", what)
            failures.append(f | (shorter_on_budgets(case, one, two, what) if two.budget <= 10**8 else {}))
        answered = [engine.budget for engine, reply in steps if reply["kind"] != "over"]
        tally["notes", f"answered from {answered[0]} units on" if answered else "over with every budget"] += 1
        tally["value", case.family] += bool(steps) and steps[-1][1]["kind"] in VALUES
        tally["wrong" if wrong else "ok" if answered else "shrug", case.family] += 1
    return tally, failures, []


def agree_but_for_the_end(knows, less):
    """As `agree`; where the first number ends, the second may have the same digits and not know that they are all."""
    if all(isinstance(r, dict) and "frac" in r for r in (knows, less)) and less["more"] and not knows["more"]:
        a, b = ([r["sign"], r["int"], r["frac"].rstrip("0"), r.get("e")] for r in (knows, less))
        if a == b:
            return ALIKE, "not known to end"
    return agree(knows, less)


def with_small_limits(given, cases, budget):
    """The same entries for the usual calculator and for the one with small limits, and what each exact form of that one means to the usual one."""
    tally, failures = collections.Counter(), []
    locale, digits = cases[0].locale, max(cases[0].digits, 30)
    usual, small = Engine(given.usual, budget), Engine(given.engine, budget)
    said = [engine.ask([c.text for c in cases], locale, digits) for engine in (usual, small)]
    forms = [r["exact"] if isinstance(r, dict) and "exact" in r else None for r in said[1]]
    read = iter(usual.ask([form for form in forms if form], locale, digits))
    for case, one, two, form in zip(cases, *said, forms):
        tally["asked", case.family] += 1
        sort, what = agree_but_for_the_end(one, two)
        if form and (meant := next(read)) and sort != APART and agree(two, meant)[0] != ALIKE:
            sort, what = APART, f"exact form: {form}"[:150]
        less = sort == ONE_ONLY and one["kind"] in ANSWERS or sort == ALIKE and "exact" in one and not form
        tally["less", case.family] += less
        tally["value", case.family] += sort == ALIKE and one["kind"] in VALUES
        tally[{ALIKE: "ok", APART: "wrong"}.get(sort, "shrug"), case.family] += 1
        if sort == ONE_ONLY and not less:
            tally["notes", f"only small limits have an answer: {what}"] += 1
        elif what:
            tally["aparts" if sort == APART else "notes", f"{sort}: {what}"] += 1
        if sort == APART:
            failures.append(pair_of(case, case, one, two, "usual and small limits", budget, "apart", what))
    return tally, failures, []


def changes(steps):
    """What changes from one budget to the next and may not."""
    return [(one, two, a, b, what) for (one, a), (two, b) in zip(steps, steps[1:]) if (what := grown(a, b))]


def shorter_on_budgets(case, one, two, what):
    if Referee.shortened >= 8:
        return {}
    Referee.shortened += 1

    def asked(cases):
        return zip(*(engine.ask([c.text for c in cases], cases[0].locale, cases[0].digits) for engine in (one, two)))

    short = shrink(case, lambda cases: [not isinstance(a, str) and not isinstance(b, str) and grown(a, b) == what for a, b in asked(cases)])
    return {"texts": [short.text] * 2, "replies": list(*asked([short])), "digits": short.digits, "full": case.text}


def judge_of(referee, case, reply):
    signal.setitimer(signal.ITIMER_REAL, LONGEST)
    try:
        true, (status, what, _) = referee.verdict(case, reply)
        return f"{status} {what}; {shown(true.outcome, case.digits)}" if true else what
    except Late:
        referee.pari.close()
        return "the references took too long"
    finally:
        signal.setitimer(signal.ITIMER_REAL, 0)


def pair_of(a, b, one, two, ways, budget, status, what):
    return {
        "name": a.name,
        "family": a.family,
        "status": status,
        "what": what,
        "ways": ways,
        "locale": a.locale,
        "digits": a.digits,
        "budget": budget,
        "texts": [a.text, b.text],
        "replies": [one, two],
    }


def report_pairs(given, tally, failures, wishes, seconds):
    def total(what):
        return sum(n for (key, _), n in tally.items() if key == what)

    how = "written in two ways"
    if given.budgets:
        how = f"with {' and '.join(str(b) for b in given.budgets)} units"
    elif given.small_limits:
        how = "with the usual and with small limits"
    print(f"{given.list or f'seed {given.seed}'}: {total('asked')} entries {how}, in {seconds:.0f} s")
    columns = {"asked": "asked", "ok": "alike", "shrug": "shrugs", "unlike": "unlike", "wrong": "apart"}
    print(f"{'family':18}" + "".join(f"{title:>8}" for title in columns.values()))
    for family in [*entries.FAMILIES, "typed", "listed"]:
        if tally["asked", family]:
            print(f"{family:18}" + "".join(f"{tally[status, family]:8}" for status in columns))
    print(f"{'all':18}" + "".join(f"{total(status):8}" for status in columns))
    for key in ("aparts", "notes", "shrugs"):
        for n, what in sorted(((n, what) for (k, what), n in tally.items() if k == key), reverse=True):
            print(f"{n:8}  {cut(what, 150)}")
    for title, found, most in (
        ("apart", failures, 20),
        ("one of the two was answered, by the way it was written", [w for w in wishes if w["status"] == ONE_ONLY], 25),
        ("costs unlike each other", [w for w in wishes if w["status"] == "cost"], 25),
    ):
        groups = collections.defaultdict(list)
        for f in found:
            groups[f["ways"] if title != "apart" or given.budgets else f["name"]].append(f)
        if groups:
            print(f"\n{title}: {len(found)}")
        for ways, those in sorted(groups.items(), key=lambda item: -len(item[1]))[:most]:
            f = min(those, key=lambda f: len(f["texts"][0]) + len(f["texts"][1]))
            print(f"{len(those):6}  {f['ways']}   ({f['name']}, {f['locale']}, {f['digits']} digits, budget {f['budget']}, {f['family']})")
            for i in range(2):
                r = f["replies"][i]
                r = {k: v for k, v in r.items() if k not in ("entry", "link")} if isinstance(r, dict) else r
                print(f"          {cut(f['texts'][i], 200)}\n             {f'{f['costs'][i]:.3f} s  ' if 'costs' in f else ''}{cut(r, 200)}")
                if "references" in f:
                    print(f"             by the references: {cut(f['references'][i], 240)}")
    if given.json:
        out = {"seed": given.seed, "seconds": seconds, "tally": [[*key, n] for key, n in tally.items()], "failures": failures, "wishes": wishes}
        Path(given.json).write_text(json.dumps(out, ensure_ascii=False))
    problems = [f"{len(failures)} pairs apart"] if failures else [] if total("asked") else ["nothing was asked"]
    share = 100 * total("value") / max(total("asked"), 1)
    print(f"{share:8.1f}  % of them have a value")
    if share < VALUED:
        problems.append(f"only {share:.0f} % of them have a value, less than {VALUED} %: who answers nothing contradicts nothing")
    if given.budgets:
        print(f"{total('caught'):8}  replies `over` turned into `cant` and caught")
        if total("missed") or not total("caught"):
            problems.append(f"{total('missed')} replies made wrong on purpose were not caught" if total("missed") else "no `over` became an answer")
    if given.small_limits:
        less = 100 * total("less") / max(total("asked"), 1)
        print(f"{less:8.1f}  % where small limits know less")
        if less < MET:
            problems.append(f"small limits know less in {less:.0f} % only, not in {MET} %: they are hardly met")
    print("\noracle: " + ("; ".join(problems) if problems else "every pair agrees"))
    return 1 if problems else 0


def work(seed, index, given):
    if given.twice:
        return work_twice(seed, index, given)
    signal.signal(signal.SIGALRM, late)
    cases, budget = batch_of(seed, index, given.clean, given.family)
    if given.budgets:
        return on_budgets(given, cases)
    if given.small_limits:
        return with_small_limits(given, cases, given.budget or budget)
    referee = Referee(Engine(given.engine, given.budget or budget), given.tries, not given.no_clock)
    referee.fresh, referee.unaided = given.fresh, given.unaided
    try:
        referee.batch(cases)
    finally:
        referee.pari.close()
    return referee.tally, referee.failures, referee.wishes


def list_file(name):
    """One of the lists here by its name alone, any other by its path."""
    return HERE / "oracle" / name if "/" not in name else Path(name)


def listed_case(name, line):
    locale, digits, budget, text, clean, *only = line.split("\t")
    text = re.sub(r"\\u([0-9a-f]{4})", lambda m: chr(int(m[1], 16)), text)  # a character nobody could see in the list
    only = "".join(only)
    tree = ("later", text) if clean == "?" else read_plain(clean)  # not all that is typed has a clean notation
    return Case(name, "listed", tree, text, locale, int(digits), only=only), int(budget) or None


def listed(given, lines):
    """The entries of a list, those with the same settings together."""
    signal.signal(signal.SIGALRM, late)
    tally, failures, wishes = collections.Counter(), [], []
    groups = collections.defaultdict(list)
    for name, line in lines:
        case, budget = listed_case(name, line)
        groups[case.locale, case.digits, budget].append(case)
    for (_, _, budget), cases in groups.items():
        if given.budgets:
            more, failed, _ = on_budgets(given, cases)
            tally += more
            failures += failed
            continue
        referee = Referee(Engine(given.engine, budget, STRICT if given.list == "slow" else GRACE), 0, not given.no_clock)
        try:
            referee.batch(cases)
        finally:
            referee.pari.close()
        tally += referee.tally
        failures += referee.failures
        wishes += referee.wishes
    return tally, failures, wishes


def run(given):
    """Batches side by side until the count or the time is reached, or a list to its end."""
    tally, failures, wishes = collections.Counter(), [], []
    started = time.monotonic()
    last = -(-given.count // BATCH) if given.count else None
    index = given.first
    parts = []
    if given.list:
        name = given.list if given.list.endswith(".tsv") else f"{given.list}.tsv"
        lines = list_file(name).read_text().split("\n")
        lines = [(f"{name} line {n}", line) for n, line in enumerate(lines, 1) if line and not line.startswith("#")]
        parts, last = [lines[i :: given.jobs] for i in range(given.jobs) if lines[i :: given.jobs]], 0

    def add(more, failed, wished):
        nonlocal tally, failures, wishes
        tally += more
        failures += failed
        wishes += wished

    going = True
    while going:
        waiting = {}
        try:
            with concurrent.futures.ProcessPoolExecutor(given.jobs) as pool:
                while True:
                    while parts:
                        part = parts.pop(0)
                        waiting[pool.submit(listed, given, part)] = listed, given, part
                    while len(waiting) < 2 * given.jobs and (
                        index - given.first < last if last is not None else time.monotonic() - started < given.seconds
                    ):
                        waiting[pool.submit(work, given.seed, index, given)] = work, given.seed, index, given
                        index += 1
                    if not waiting:
                        going = False
                        break
                    for future in concurrent.futures.wait(waiting, return_when=concurrent.futures.FIRST_COMPLETED)[0]:
                        add(*future.result())
                        del waiting[future]
        except concurrent.futures.process.BrokenProcessPool:  # a library ended the process: what was under way is asked again, one by one
            for job in waiting.values():
                add(*alone(*job))
    return tally, failures, wishes, time.monotonic() - started


def alone(job, *args):
    """One batch in a process of its own, for one may be the end of it."""
    try:
        with concurrent.futures.ProcessPoolExecutor(1) as pool:
            return pool.submit(job, *args).result()
    except concurrent.futures.process.BrokenProcessPool:
        what = f"the referee broke down: its process died in {'batch ' + str(args[1]) if job is work else 'a list'}"
        lost = {"name": f"{args[0]}:{args[1]}:0" if job is work else "", "family": "", "status": "quarrel", "what": what, "locale": "", "digits": 0}
        return (
            collections.Counter({("asked", ""): 1, ("quarrel", ""): 1}),
            [lost | {"budget": None, "text": "", "reply": None, "true": None, "texts": ["", ""], "replies": [None, None], "ways": what}],
            [],
        )


def cut(text, most=700):
    text = text if isinstance(text, str) else json.dumps(text, ensure_ascii=False)
    return text if len(text) <= most else f"{text[:most * 2 // 3]} … {text[-most // 3:]}"


def show(title, text):
    print(f"{title:11} {cut(text)}")


def report(given, tally, failures, wishes, seconds):
    def total(what):
        return sum(n for (key, _), n in tally.items() if key == what)

    asked = total("asked")
    print(f"{given.list or 'seed ' + given.seed}: {asked} entries in {seconds:.0f} s, {asked / max(seconds, 1):.0f} a second")
    columns = {
        "asked": "asked",
        "ok": "right",
        "shrug": "shrugs",
        "unsure": "unsure",
        "alone": "one ref.",
        "known": "known",
        "wrong": "wrong",
        "late": "late",
        "hang": "hang",
    }
    print(f"{'family':18}" + "".join(f"{title:>8}" for title in columns.values()))
    for family in [*entries.FAMILIES, "typed", "listed"]:
        row = [tally[status, family] for status in columns]
        if row[0]:
            print(f"{family:18}" + "".join(f"{n:8}" for n in row))
    print(f"{'all':18}" + "".join(f"{total(status):8}" for status in columns))
    for title, key in (
        ("known faults", "knowns"),
        ("the calculator shrugged", "shrugs"),
        ("the references could not say", "unsures"),
        ("a reference did not know what is known", "does not know"),
        ("notes", "notes"),
        ("slow", "slow"),
        ("made wrong on purpose and caught", "caught"),
    ):
        lines = sorted(((n, what) for (k, what), n in tally.items() if k == key), reverse=True)
        if lines:
            print(f"\n{title}:")
            for n, what in lines[:25]:
                print(f"{n:8}  {cut(what, 150)}")
    if spent := sorted(what for (key, what) in tally if key == "which are spent"):
        print(f"\nthe whole budget used: {len(spent)}")
        for what in spent[:SHOWN]:
            print(f"          {cut(what, 150)}")
    shapes = collections.defaultdict(list)
    for what, _, form, text, *_, known in wishes:
        shapes[what, form].append((len(text), text, known))
    if shapes:
        print("\nnot answered, although the references know it, by shape and with the shortest:")
        for (what, form), found in sorted(shapes.items(), key=lambda item: -len(item[1]))[:15]:
            print(f"{len(found):8}  {what:6} {cut(min(found)[1], 90)}")
    kinds = collections.Counter((f["status"], f["what"].partition(":")[0]) for f in failures)
    if failures:
        print("\nfailures: " + ", ".join(f"{status} ({what}) {n}" for (status, what), n in kinds.most_common()))
    seen = collections.Counter()
    printed = 0
    for f in sorted(failures, key=lambda f: ("short" not in f, len(f["text"]))):
        sort = f["status"], f["what"][:24]
        seen[sort] += 1
        if seen[sort] > 3 or printed >= SHOWN:
            continue
        printed += 1
        show("\n" + f["status"].upper(), f["what"])
        show("  entry", f["text"])
        show(
            "  asked in",
            f"{f['locale']}, {f['digits']} digits, {f['family']}; again: tools/oracle.py --again {shlex.quote(f['name'])}"
            + (f" --family '{given.family}'" if given.family else ""),
        )
        show("  reply", f["reply"])
        show("  should be", f["true"] or "")
        if "short" in f:
            show("  shortest", f"{f['short']['text']}   ({f['short'].get('digits')} digits)")
            show("  reply", f["short"].get("reply") or "")
            show("  should be", f["short"].get("true") or "")
    problems = []
    others = [json.loads(what) for (key, what), n in tally.items() if key == "other side" for _ in range(n)]
    wrong = sum(f["status"] in ("wrong", "known") for f in failures)
    if wrong:
        problems.append(f"{wrong} wrong replies")
    if total("quarrel"):
        problems.append(f"the references contradict each other {total('quarrel')} times")
    if total("missed"):
        problems.append(f"{total('missed')} replies made wrong on purpose were not caught")
    if given.unaided:
        told = {family: 100 * tally["made", family] / n for (key, family), n in tally.items() if key == "asked" and family in MADE and n >= 50}
        problems += [f"the making tells of {told[f]:.0f} % of the {f}, less than {MADE[f]} %" for f in told if told[f] < MADE[f]]
        if not told and not total("made"):
            problems.append("the making of these entries tells nothing")
    elif not total("present") or total("silent"):
        problems.append(
            "silent: " + (", ".join(f"{name} {n} times" for (key, name), n in tally.items() if key == "silent") or "nobody asked the references")
        )
    most = UNCONFIRMED if not (given.family or given.list) else HARD.get(given.family, OF_ONE_FAMILY) if given.family else 40
    if not given.unaided and given.list not in ("waiting", "slow") and (few := total("alone") + total("unsure")) > max(FEW, most * asked / 100):
        problems.append(f"{few} entries that one reference alone or none could tell, more than {most} %")
    if not given.list and total("known") > max(FEW, KNOWN * asked / 100):
        problems.append(f"{total('known')} faults that are known, more than {KNOWN} %")
    if total("which are spent") > max(FEW, MOST_SPENT * asked / 100):
        problems.append(f"{total('which are spent')} entries use up the whole budget, more than {FEW} and {MOST_SPENT} %")
    never = [name for name in controls.CONTROLS if name not in controls.RARE and not tally["caught", name]]
    if asked >= 5000 and never and given.tries and not given.family and not given.unaided:
        problems.append(f"never tried: {', '.join(never)}")
    if given.list == "found" and total("shrug"):
        problems.append(f"{total('shrug')} went unanswered that were answered once")
    if given.list in ("waiting", "slow") and (hold := total("holds")):
        print(f"\n{hold} of these hold now and belong in found.tsv: " + "; ".join(what for (key, what) in tally if key == "holds"))
    if asked and 100 * total("shrug") / asked > given.shrugs:
        problems.append(f"{100 * total('shrug') / asked:.1f} % shrugs, more than {given.shrugs}")
    if not asked:
        problems.append("nothing was asked")
    for sort in (ROUND, NOTHING):
        if those := sorted((other["entry"] for other in others if other["sort"] == sort), key=len):
            print(f"\n{len(those)} times: {sort}, as the document allows; such as {cut(those[0], 120)}")
    print("\noracle: " + ("; ".join(problems) if problems else "every reply holds"))
    if given.json:
        out = {"seed": given.seed, "seconds": seconds, "tally": [[*key, n] for key, n in tally.items() if key[0] != "other side"]}
        out |= {"failures": failures, "wishes": wishes, "other side": others}
        Path(given.json).write_text(json.dumps(out, ensure_ascii=False))
    return 1 if problems else 0


def single(given):
    """One entry, with everything there is to know about it."""
    signal.signal(signal.SIGALRM, late)
    if given.again and " line " in given.again:
        name, at = given.again.split(" line ")
        case, budget = listed_case(given.again, list_file(name).read_text().split("\n")[int(at) - 1])
        given.budget = given.budget or budget
    elif given.again:
        seed, index, at = given.again.rsplit(":", 2)
        cases, budget = batch_of(seed, int(index), given.clean, given.family)
        case, given.budget = cases[int(at)], given.budget or budget
    else:
        case = Case("typed", "typed", read_plain(given.entry, "," if given.locale == "hu" else "."), given.entry, given.locale, given.digits)
    referee = Referee(Engine(given.engine, given.budget), 0, not given.no_clock)
    (reply,) = referee.engine.ask([case.text], case.locale, case.digits)
    seconds = referee.engine.took[0]
    true, (status, what, notes), last = referee.to_the_end(case, *referee.verdict(case, reply), reply, seconds)
    show("entry", case.text)
    show("means", plain(case.tree))
    show("asked in", f"{case.locale}, {case.digits} digits, {case.family}, size {size(case.tree)}")
    show("reply", reply)
    if last is not reply:
        show("and later", last)
    if true:
        show("should be", shown(true.outcome, case.digits))
        if true.quarrel:
            show("QUARREL", true.quarrel)
        if true.alone:
            show("known to", f"one reference only; the other: {true.alone}")
    show("time", f"{seconds:.2f} s for a budget of {given.budget or 'the largest there is'}")
    show("verdict", f"{status} {what}")
    for note in notes:
        show("note", note)
    referee.pari.close()
    return 0 if status in ("ok", "shrug", "unsure") else 1


def built(command, limits=None):
    """The calculator's own command line, built if no other was named; with other limits it has a folder of its own."""
    if command == "stand-in":
        return STAND_IN
    if command == "shipped":
        site = Path(os.environ.get("CALC_SITE") or "no site")
        found = [Path(os.environ["ENGINE"])] if os.environ.get("ENGINE") else sorted(site.glob("calc.*.wasm"))
        if len(found) != 1 or not found[0].is_file():
            sys.exit(f"oracle: {found[0] if found else site / 'calc.*.wasm'} is not there once: source tools/env.sh, then tools/build.sh makes it")
        file = found[0]
        return [*SHIPPED, str(file)]
    if command:
        return command.split()
    target = Path(os.environ.get("CARGO_TARGET_DIR") or HERE.parent / "target")
    env = dict(os.environ)
    if limits:
        target /= "small-limits"
        env |= {"CARGO_TARGET_DIR": str(target)} | {name: str(limit) for name, limit in limits.items()}
    subprocess.run(["cargo", "build", "-q", "--release", "-p", "cli"], cwd=HERE.parent, env=env, check=True)
    return [str(target / "release" / "calc-cli")]


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--seed", default=None)
    parser.add_argument("--seconds", type=float, default=40)
    parser.add_argument("--count", type=int, help="entries, instead of a time")
    parser.add_argument("--first", type=int, default=0, help="the batch to start with, to run one seed in parts")
    parser.add_argument("--jobs", type=int, default=4)
    parser.add_argument("--engine", help="another command to put on trial, or `stand-in`, or `shipped` for the build the page has")
    parser.add_argument("--budget", type=int, help="work units for one entry")
    parser.add_argument("--clean", action="store_true", help="write every entry in clean notation")
    parser.add_argument("--tries", type=int, default=2, help="how many ways to spoil each right reply")
    parser.add_argument("--shrugs", type=float, default=LIMIT, help="per cent of entries that may go unanswered")
    parser.add_argument("--json", help="a file for the whole result")
    parser.add_argument("--no-clock", action="store_true", help="being late is counted and no fault, for a machine that is busy")
    parser.add_argument("--family", choices=[*entries.FAMILIES, "typed"], help="entries of one family only")
    parser.add_argument("--fresh", action="store_true", help="start the calculator anew for each entry, so that it knows nothing from the last one")
    parser.add_argument("--twice", action="store_true", help="each entry beside the same value written in another way, without the references")
    parser.add_argument(
        "--budgets",
        nargs="?",
        const=RISING,
        type=lambda text: [int(b) for b in text.split(",")],
        help=f"each entry with one budget after the other, without the references; if not named, {RISING}",
    )
    parser.add_argument("--small-limits", action="store_true", help="each entry also with small limits of forms, without the references")
    parser.add_argument("--usual", help="for --small-limits: another command for the calculator with the usual ones")
    parser.add_argument(
        "--unaided", action="store_true", help="without the references: only what the making of an entry tells, for the family `twins`"
    )
    parser.add_argument("--list", metavar="NAME", help="found, waiting or slow, or the path of a .tsv written like them")
    parser.add_argument("--again")
    parser.add_argument("--entry")
    parser.add_argument("--locale", default="en")
    parser.add_argument("--digits", type=int, default=50)
    parser.add_argument("--self-test", action="store_true")
    given = parser.parse_args()
    os.nice(19)  # this can take all the time there is, and somebody may be using the computer
    if given.self_test:
        import self_test

        return self_test.main()
    if given.small_limits:
        given.usual = built(given.usual)
    given.engine = built(given.engine, SMALL if given.small_limits else None)
    if given.engine == STAND_IN:
        given.clean = True
    if given.again or given.entry:
        return single(given)
    given.seed = given.seed or str(random.SystemRandom().randrange(10**9))
    return (report_pairs if given.twice or given.budgets or given.small_limits else report)(given, *run(given))


if __name__ == "__main__":
    sys.exit(main())
