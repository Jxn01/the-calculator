"""The calculator under test: a command that reads one entry a line and writes one reply a line."""

import json
import os
import resource
import select
import subprocess
import tempfile
import time

PATIENCE = 30  # seconds of work without a reply before it counts as hanging
SLEEP = 300  # seconds by the clock in which it did no work at all
UNIT = 0.8e-9  # seconds of work a unit of the budget is worth, by docs/reply.md
LARGEST = 20_000_000_000  # the calculator's own budget
GRACE = 5  # times that price is still on time
STRICT = 2  # the same for the entries whose time is the question
SLACK = 0.05  # seconds for the start of the program
YARDSTICK = ("sin(1)", 1_000_000, 10**8)  # ordinary work that uses up its budget: what a unit costs here and now
MEMORY = 6 << 30  # bytes


def limits():
    """What is written to counts, and not what is only reserved: node reserves far more than this for a module and never uses it."""
    resource.setrlimit(resource.RLIMIT_DATA, (MEMORY, MEMORY))


def one_run(command, texts, patience=PATIENCE):
    """The lines that came, each with the seconds the processor worked on it, and what went wrong if there were too few or too many, or at the end."""
    with tempfile.TemporaryFile() as source, tempfile.TemporaryFile() as complaints:
        source.write("".join(text + "\n" for text in texts).encode())
        source.seek(0)
        process = subprocess.Popen(command, stdin=source, stdout=subprocess.PIPE, stderr=complaints, preexec_fn=limits)
        lines, left = [], b""
        before, worked, seen = time.monotonic(), 0, 0
        trouble = None
        while True:
            if not select.select([process.stdout], [], [], 0.5)[0]:
                now = work_of(process.pid) or worked
                if now > seen:  # a busy machine may let it wait for long
                    before, seen = time.monotonic(), now
                if now - worked > patience or time.monotonic() - before > SLEEP:
                    trouble = f"hang: no reply within {patience} seconds"
                    process.kill()
                    break
                continue
            data = os.read(process.stdout.fileno(), 1 << 20)
            if not data:
                break
            *new, left = (left + data).split(b"\n")
            if new:
                before = time.monotonic()
                now = work_of(process.pid) or worked
                lines += [(line, now - worked) for line in new]  # those that came together share the time
                worked = now
        code = process.wait()
        process.stdout.close()
        more = len(lines) + bool(left) - len(texts)
        if trouble is None and more > 0:
            trouble = "form: " + (f"{more} lines more than entries" if more > 1 else "one line more than entries")
        elif trouble is None and (more < 0 or code):
            complaints.seek(0)
            trouble = f"crash: ended with code {code}. {complaints.read().decode(errors='replace')[-300:]}"
        return lines, trouble


def work_of(pid):
    """Seconds a running process has had of a processor, which a busy machine changes less than the clock."""
    try:
        with open(f"/proc/{pid}/schedstat") as file:
            return int(file.read().split()[0]) / 1e9
    except (OSError, IndexError):  # it has just ended
        return None


class Engine:
    """`command` is a list; the language, the digits and, if there is one, the budget are added to it."""

    def __init__(self, command, budget=None, grace=GRACE, patience=PATIENCE):
        self.command, self.budget, self.grace, self.patience = command, budget, grace, patience
        self.took = []  # seconds for each of the last replies

    def is_late(self, seconds):
        """Whether a reply took longer than its budget is worth."""
        return self.budget is not None and seconds > self.grace * UNIT * self.budget + SLACK

    def overrun(self, text, locale, digits):
        """The least of three times, if it is late each time and a unit also costs twice as much as in ordinary work done now.

        A busy machine is no fault of the calculator.
        """
        least = PATIENCE
        for _ in range(3):
            self.ask([text], locale, digits)
            least = min(least, self.took[0])
            if not self.is_late(least):
                return None
        entry, places, budget = YARDSTICK
        measure = Engine(self.command, budget)
        measure.ask([entry], "en", places)
        return least if least / self.budget > 2 * measure.took[0] / budget else None

    def ask(self, texts, locale, digits):
        """A reply for every text: a dictionary, or a string that says what went wrong instead."""
        command = [*self.command, locale, str(digits), *([str(self.budget)] if self.budget else [])]
        replies, self.took = [], []
        while len(replies) < len(texts):
            lines, trouble = one_run(command, texts[len(replies) :], self.patience)
            for line, seconds in lines[: len(texts) - len(replies)]:
                self.took.append(seconds)
                try:
                    reply = json.loads(line)
                    replies.append(reply if isinstance(reply, dict) else f"form: not an object: {line[:200]!r}")
                except ValueError:
                    replies.append(f"form: not JSON: {line[:200]!r}")
            if trouble and len(replies) < len(texts):
                replies.append(trouble)
                self.took.append(self.patience)
            elif trouble:  # all came, but which of them can be trusted?
                replies[-1] = trouble
        return replies
