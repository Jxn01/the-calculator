#!/usr/bin/env python3
"""Cuts the sounds of the calculator out of the recordings that web/sound/SOURCES.txt names, and writes them as mp3 files.

    tools/sounds.py FOLDER     the folder holds the recording, named after its number: 841322.wav, or .ogg

Each file begins with a click of one sample, because no two browsers agree on where an mp3 begins, and says in its comment where in it
everything is: in samples from that click. Needs ffmpeg, numpy and scipy."""
import json
import subprocess
import sys
from pathlib import Path

import numpy as np
from scipy import signal

FEED = 174200  # milliseconds
RATE, OUT = 48000, Path(__file__).resolve().parent.parent / "web" / "sound"
ms = lambda v: int(round(v * RATE / 1000))


def load(folder, number):
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", str(next(Path(folder).glob(f"{number}.*"))), "-ac", "1", "-ar", str(RATE), "-f", "f32le", "-"], capture_output=True, check=True).stdout
    return signal.sosfiltfilt(signal.butter(2, 45, "hp", fs=RATE, output="sos"), np.frombuffer(raw, np.float32).astype(float))


def level(x, low, width):
    """The level above a frequency, in decibels."""
    high = signal.sosfiltfilt(signal.butter(3, low, "hp", fs=RATE, output="sos"), x)
    return 10 * np.log10(np.convolve(high * high, np.ones(ms(width)) / ms(width), "same") + 1e-14), high


def contacts(x, least=-52):
    """Whatever touches whatever, as start, loudest moment, end and level; what comes within 26 ms is one."""
    db, high = level(x, 700, 1)
    k = ms(3)
    rise = np.zeros(len(x))
    rise[k:] = db[k:] - np.minimum(db[:-k], db[k // 2:-(k - k // 2)])
    found = []
    for i in np.where((rise > 9) & (db > least))[0]:
        if found and i - found[-1][1] < ms(26):
            found[-1][1] = i
        else:
            found.append([i, i])
    out = []
    for a, b in found:
        a0 = max(0, a - ms(4))
        out.append((a, a0 + int(np.argmax(np.abs(high[a0:b + ms(12)]))), b, db[a0:b + ms(12)].max()))
    return out


def presses(x, busy=()):
    """Pairs of a key that lands and one that comes back, with room around both."""
    c = [v for v in contacts(x) if not any(s - ms(20) < v[1] < e + ms(50) for s, e in busy)]
    limits = sorted([v[0] for v in c] + [s for s, _ in busy])
    pairs, i = [], 0
    while i + 1 < len(c):
        a, b = c[i], c[i + 1]
        free = a[0] - (c[i - 1][2] if i else -RATE)
        after = min([t for t in limits if t > b[1]], default=len(x)) - b[1]
        if ms(35) < b[0] - a[0] < ms(120) and free > 0.6 * (b[0] - a[0]):
            if free > ms(45) and after > ms(55) and b[1] - a[1] < ms(112):
                pairs.append((a, b, b[0] - a[1], after))
            i += 2
        else:
            i += 1
    return pairs


def clip(x, contact, room, longest):
    """One contact from just before it begins until the next one, or until it is gone."""
    start = max(contact[0] - ms(3), contact[1] - ms(16))
    end = contact[1] + min(ms(longest), room - ms(4))
    y = x[start:end].copy()
    fade = min(ms(16), len(y) // 3)
    y[:ms(2)] *= np.linspace(0, 1, ms(2))
    y[-fade:] *= np.cos(np.linspace(0, np.pi / 2, fade)) ** 2
    return y, contact[1] - start


def loud(y, at):
    """How loud a click is to an ear: its energy from 700 hertz on, in decibels."""
    high = level(y, 700, 1)[1][max(0, at - ms(8)):at + ms(12)]
    return 10 * np.log10((high * high).sum() + 1e-12)


def bright(y, at):
    p = np.abs(np.fft.rfft(y[max(0, at - ms(8)):at + ms(12)], 4096)) ** 2
    f = np.fft.rfftfreq(4096, 1 / RATE)
    on = (f > 200) & (f < 14000)
    return float(np.exp((p[on] * np.log(f[on])).sum() / p[on].sum()))


class Tape:
    """Pieces one after the other, with a little silence between them."""

    def __init__(self):
        # The click stands alone in the first 110 ms, wherever a browser begins.
        self.parts = [np.zeros(ms(100))]
        self.parts[0][:3] = 0.45, 0.9, 0.45
        self.length = len(self.parts[0]) - 1

    def add(self, y):
        at = self.length
        self.parts += [y, np.zeros(ms(6))]
        self.length += len(y) + ms(6)
        return at

    def write(self, name, about, quality):
        data = np.concatenate([np.zeros(ms(30)), *self.parts, np.zeros(ms(40))])
        assert np.abs(data).max() < 1
        OUT.mkdir(exist_ok=True)
        path = OUT / f"{name}.mp3"
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(RATE), "-ac", "1", "-i", "-", "-c:a", "libmp3lame", "-q:a", str(quality), "-compression_level", "0", "-map_metadata", "-1",
                        "-metadata", "comment=" + json.dumps(about, separators=(",", ":"), default=int), "-id3v2_version", "3", "-write_id3v1", "0", str(path)], input=data.astype(np.float32).tobytes(), check=True)
        print(f"{path.name}: {len(data) / RATE:.2f} s, {path.stat().st_size} bytes")
        return data


def keys(x, name, busy, quieter, most, tails, quality):
    """tails: how long it may last after its loudest moment, down and up. quieter: a key that comes back may be so many decibels quieter than it was when it landed, from and to."""
    pairs = presses(x, busy)
    made = []
    for a, b, room, after in pairs:
        down, at = clip(x, a, room, tails[0])
        up, top = clip(x, b, after, tails[1])
        made.append((down, at, up, top, loud(down, at), loud(up, top), bright(down, at)))
    # Half-hearted ones and those hit with a nail are not what a calculator sounds like.
    usual = np.median([m[4] for m in made])
    made = sorted((m for m in made if abs(m[4] - usual) < 9), key=lambda m: m[6])
    if len(made) > most:
        made = made[len(made) // 12:-(len(made) // 12) or None]
        made = [made[int(round(i * (len(made) - 1) / (most - 1)))] for i in range(most)]
    tape, table = Tape(), []
    level_of = [10 ** (-(m[4] - 0.25 * (m[4] - usual)) / 20) for m in made]
    peak = max(np.abs(m[0]).max() * g for m, g in zip(made, level_of))
    for (down, at, up, top, one, two, _), gain in zip(made, level_of):
        gain *= 0.9 / peak
        back = gain * 10 ** ((np.clip(two - one, *quieter) - (two - one)) / 20)
        back = min(back, 0.9 / np.abs(up).max())
        p, q = tape.add(down * gain), tape.add(up * back)
        table.append([p, p + at, p + len(down), q, q + top, q + len(up)])
    loudness = 20 * np.log10(0.9 / peak)
    print(name, len(pairs), "pairs,", len(made), "taken, from", round(made[0][6]), "to", round(made[-1][6]), "Hz; peak against loudness",
          round(20 * np.log10(float(np.median([np.abs(m[0]).max() * g for m, g in zip(made, level_of)]))), 1), "dB; in the recording a key has", round(usual, 1), "dB")
    return tape.write(name, {"loud": round(float(loudness), 1), "keys": table}, quality)


def printing(x):
    """Where the motor runs, from and to."""
    db, _ = level(x, 300, 24)
    edge = np.diff(np.r_[0, (db > -46).astype(int), 0])
    found = []
    for a, b in zip(np.where(edge == 1)[0], np.where(edge == -1)[0]):
        if found and a - found[-1][1] < ms(30):
            found[-1][1] = b
        else:
            found.append([a, b])
    return [(a, b) for a, b in found if b - a > ms(450)]


def blows(x, start, end):
    """The loudest moments of the blows of a line, the last of them the carriage that flies back."""
    db, _ = level(x[start:end], 4000, 2)
    return signal.find_peaks(db, distance=ms(36), prominence=9, height=-38)[0] + start


def quiet(x, a, b):
    """The quietest moment between two."""
    return a + int(np.argmin(level(x[a - ms(20):b + ms(20)], 300, 3)[0][ms(20):-ms(20)]))


def printer(x, runs, name, quality, lines=6, starts=4, ends=3):
    """A line begins with the motor, 200 ms; then each letter is a blow; 90 ms after the last the carriage flies back and the paper moves."""
    whole = []
    for a, b in runs:
        p = blows(x, a, b)
        if len(p) > 3 and p[0] - a < ms(60) and p[1] - a > ms(185):
            p = p[1:]  # the key that began it
        gaps = np.diff(p) / ms(1)
        if ms(185) < p[0] - a < ms(215) and 85 < gaps[-1] < 97 and gaps[:-1].max() < 90 and ms(85) < b - p[-1] < ms(125):
            whole.append((a, p))
    tape, about = Tape(), {}
    peak = max(np.abs(x[a:p[-1] + ms(20)]).max() for a, p in whole)
    gain = 0.9 / peak
    print(name, len(whole), "whole lines; a letter every", np.round(np.percentile(np.concatenate([np.diff(p)[:-1] for _, p in whole]) / ms(1), [5, 50, 95])), "ms; carriage after",
          round(float(np.median([np.diff(p)[-1] for _, p in whole])) / ms(1)), "ms")
    # The motor alone, where no key came up while it began to run: from 50 ms after the key.
    still = sorted(whole, key=lambda w: level(x[w[0] + ms(55):w[0] + ms(165)], 300, 2)[0].max())[:starts]
    about["starts"] = []
    for a, p in still:
        end = quiet(x, p[0] - ms(45), p[0] - ms(8))
        y = x[a + ms(50):end] * gain
        at = tape.add(y)
        about["starts"].append([at, at + len(y)])
    # Lines from all over the recording, their blows still in one piece: from one quiet moment to the next.
    about["lines"] = []
    for a, p in [whole[int(round(i * (len(whole) - 1) / (lines - 1)))] for i in range(lines)]:
        cuts = [quiet(x, p[0] - ms(45), p[0] - ms(8))] + [quiet(x, q + ms(10), r - ms(6)) for q, r in zip(p, p[1:])]
        at = tape.add(x[cuts[0]:cuts[-1]] * gain) - cuts[0]
        row = []
        for c, q in zip(cuts, p):
            row += [at + c, at + q]
        about["lines"].append(row[:-1])
    # The carriage flies back, the paper moves, and the motor runs down.
    about["ends"] = []
    for a, p in [whole[int(round((i + 0.5) * len(whole) / ends))] for i in range(ends)]:
        cut = quiet(x, p[-2] + ms(10), p[-1] - ms(6))
        y = x[cut:p[-1] + ms(230)] * gain
        y[-ms(90):] *= np.cos(np.linspace(0, np.pi / 2, ms(90))) ** 2
        at = tape.add(y)
        about["ends"].append([at, at + p[-1] - cut, at + len(y)])
    # The paper alone, a line every 162 ms: once somebody held the key for it.
    p = []
    for q in blows(x, *next(r for r in runs if r[0] < ms(FEED) < r[1])):
        if q > ms(FEED) and (not p or q - p[-1] > ms(60)):  # each step is two blows, and the first is the louder one
            p.append(q)
    last, p = p[-1], p[:4]
    print("steps of the paper after", np.diff(p) // ms(1), "ms")
    cuts = [quiet(x, q - ms(60), q - ms(12)) for q in p]
    at = tape.add(x[cuts[0]:cuts[-1]] * gain) - cuts[0]
    about["feeds"] = [[at + c, at + q, at + e] for c, q, e in zip(cuts, p, cuts[1:])]
    # After the last step the motor runs down, longer than under the carriage: from where the next step would have begun.
    after = quiet(x, last + ms(100), last + ms(126))
    y = x[after:last + ms(270)] * gain
    y[-ms(90):] *= np.cos(np.linspace(0, np.pi / 2, ms(90))) ** 2
    at = tape.add(y)
    about["stops"] = [[at, at + len(y)]]
    usual = float(np.median([loud(x[q - ms(30):q + ms(30)], ms(30)) for _, p in whole for q in p[:-1]]))
    print("in the recording a letter has", round(usual, 1), "dB, the carriage", round(float(np.median([loud(x[p[-1] - ms(30):p[-1] + ms(30)], ms(30)) for _, p in whole])), 1))
    about["loud"] = round(usual + 20 * np.log10(gain), 1)
    tape.write(name, about, quality)


if __name__ == "__main__":
    folder = sys.argv[1]
    recording = load(folder, 841322)
    runs = printing(recording)
    keys(recording, "keys-b", runs, (-6, 0), 28, (50, 52), 5)
    printer(recording, runs, "printer", 4)
