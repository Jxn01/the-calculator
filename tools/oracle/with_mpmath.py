"""What an entry is worth, by mpmath: exact fractions as long as possible, then intervals that are certain to hold the value.

Nothing here is decided by a tolerance. A decision that an interval leaves open (is it zero? where is it cut?) asks for more precision. Only when
thousands of digits, and more than any size met on the way calls for, still leave it open are the two sides called equal.
"""

import functools
import math
import typing

import gmpy2
from gmpy2 import mpq, mpz
from mpmath import libmp as lib

from outcome import CERTAIN, MAYBE_WHOLE, NOT_COUNTED, Outcome, PLAIN, WRITTEN_OUT
from trees import CIRCULAR, num

ONE = num(1)
EXACT_BITS = 3_400_000  # a little over a million digits
GUARD = 24  # bits
MODULI = [mpz(2) ** 127 - 1, mpz(10) ** 40, mpz(2) ** 107 - 1]  # what is 0 by all of them is 0
WIDEST = 60_000  # bits; whether two sizes beyond this are equal is not settled
DEEPEST = 1_200_000  # bits; the digits of what is larger, and has some behind the mark, are not worked out
ENDLESS = 10**10  # bits, for what no precision shows


class NoValue(Exception):
    pass


class NotReal(Exception):
    """A complex value, or something this stage does not know."""


class Open(Exception):
    """This precision does not settle it."""


class Unsure(Exception):
    """No precision will settle it here."""


def bits(x):
    return max(x.numerator.bit_length(), x.denominator.bit_length())


class Interval:
    """`of` is what it is the quotient of, when both are known in full: beside a round number the two decide, and no digits have to."""

    __slots__ = ("lo", "hi", "of")

    def __init__(self, lo, hi, of=None):
        self.lo, self.hi, self.of = lo, hi, of


def linear(terms, rest=0):
    """A sum of fractions times powers, plus a fraction: itself a fraction when no power is left."""
    terms = {k: c for k, c in terms.items() if c}
    return Big(terms, mpq(rest)) if terms else mpq(rest)


class Factorial(typing.NamedTuple):
    n: int


@functools.lru_cache(4)
def number(base):
    return gmpy2.fac(int(base.n)) if isinstance(base, Factorial) else mpz(base)


class Big:
    """A number too long to write out: `rest` + the sum of c × (product of base^exponent). The exponent may itself be Big, and the base a factorial."""

    __slots__ = ("terms", "rest")

    def __init__(self, terms, rest):
        self.terms, self.rest = terms, rest

    def key(self):
        return frozenset((m, c) for m, c in self.terms.items()), self.rest


def frozen(exponent):
    return exponent if not isinstance(exponent, Big) else exponent.key()


def thawed(key):
    return linear(dict(key[0]), key[1]) if isinstance(key, tuple) else key


def monomial(powers):
    return frozenset((b, frozen(e)) for b, e in powers.items() if not (isinstance(e, mpq) and e == 0))


def add_big(a, b, sign=1):
    terms = dict(a.terms) if isinstance(a, Big) else {}
    rest = a.rest if isinstance(a, Big) else a
    for k, c in (b.terms if isinstance(b, Big) else {}).items():
        terms[k] = terms.get(k, 0) + sign * c
    total = linear(gathered(terms), rest + sign * (b.rest if isinstance(b, Big) else b))
    if isinstance(total, Big) and bits(total.rest) > EXACT_BITS // 8:  # both may be the same number, written out and not
        exact = in_full(total)
        if exact is not None and bits(exact) <= EXACT_BITS:
            return exact
    return total


def same_value(a, b):
    return isinstance(a, Big) == isinstance(b, Big) and (a.key() == b.key() if isinstance(a, Big) else a == b)


def largest(x):
    """The amount of an interval is less than 2 to this power."""
    return max(end[2] + end[3] if end[1] else -(10**30) for end in (x.lo, x.hi))


def told_from_nothing(x):
    """The sign of an interval, 0 when nothing may be in it."""
    return lib.mpf_sign(x.lo) if lib.mpf_sign(x.lo) == lib.mpf_sign(x.hi) else 0


def exact_of(x):
    return not isinstance(x, Interval) or x.of


NEAR = 200_000  # powers of one base with exponents closer than this are taken together


def gathered(terms):
    """The same sum with a B^N + b B^M as (a B^(N−M) + b) B^M where N − M is small: what cancels then does so in whole numbers."""
    if len(terms) < 2:
        return terms
    groups = []  # [the powers of the smallest, its coefficient]
    for k, c in terms.items():
        powers = {base: thawed(e) for base, e in k}
        for group in groups:
            apart = steps_between(powers, group[0])
            if apart is not None:
                least = {base: group[0][base] if n >= 0 else powers[base] for base, n in apart.items()}
                for base, n in apart.items():
                    if n > 0:
                        c *= mpz(base) ** n
                    elif n < 0:
                        group[1] *= mpz(base) ** -n
                group[0], group[1] = least, group[1] + c
                break
        else:
            groups.append([powers, c])
    out = {}
    for powers, c in groups:
        k = monomial(powers)
        out[k] = out.get(k, 0) + c
    return out


def steps_between(a, b):
    """By how much the exponents in `a` are above those in `b`, base by base, if all of that is whole and small."""
    if a.keys() != b.keys():
        return None
    out = {}
    for base in a:
        n = add_big(a[base], b[base], -1)
        if isinstance(n, Big) or n.denominator != 1 or abs(n) > (0 if isinstance(base, Factorial) else NEAR):
            return None
        out[base] = int(n)
    return out


def times_big(a, b):
    if not isinstance(a, Big):
        a, b = b, a
    if not isinstance(b, Big):
        return linear({k: c * b for k, c in a.terms.items()}, a.rest * b)
    total = add_big(times_big(a, b.rest), linear({k: c * a.rest for k, c in b.terms.items()}))
    for k, c in a.terms.items():
        for m, d in b.terms.items():
            powers = {base: thawed(e) for base, e in k}
            for base, e in m:
                powers[base] = add_big(powers[base], thawed(e)) if base in powers else thawed(e)
            total = add_big(total, linear({monomial(powers): c * d}))
    return total


def in_full(x):
    """A sum of powers as one fraction, if that is not too long even for this."""
    total = x.rest
    for powers, c in x.terms.items():
        for base, exponent in powers:
            if isinstance(exponent, tuple) or exponent.denominator != 1:
                return None
            length = base.n * base.n.bit_length() if isinstance(base, Factorial) else base.bit_length()
            if abs(exponent) * length > 10 * EXACT_BITS:
                return None
            c *= mpq(number(base)) ** int(exponent)
        total += c
    return total


def root_of(n):
    """The smallest whole number that n is a power of, and which power."""
    if n <= 3 or not gmpy2.is_power(n):
        return n, 1
    often = 0  # the power divides how often any prime is in it
    for p in SMALL:
        often = math.gcd(often, gmpy2.remove(n, p)[1])
    power = 1
    for k in primes_in(often) if often else primes_to(n.bit_length() // (SMALL[-1].bit_length() - 1)):
        while (root := gmpy2.iroot(n, k))[1]:
            n, power = root[0], power * k
        if not gmpy2.is_power(n):
            break
    return n, power


def primes_in(n):
    k = 2
    while n > 1:
        if k * k > n:
            k = n  # what is left is a prime
        if n % k == 0:
            yield k
            while n % k == 0:
                n //= k
        k += 1


def primes_to(n):
    k = 2
    while k <= n:
        yield k
        k = int(gmpy2.next_prime(k))


SMALL = tuple(primes_to(1021))


def root_of_fraction(x):
    """The same for a fraction above 0 that is not 1."""
    (n, i), (d, j) = root_of(x.numerator), root_of(x.denominator)
    power = i if d == 1 else j if n == 1 else gmpy2.gcd(i, j)
    return mpq(1 if n == 1 else n ** (i // power), 1 if d == 1 else d ** (j // power)), int(power)


def primes_of(m):
    found = {}
    p = mpz(2)
    while p * p <= m and p < 200_000:
        while m % p == 0:
            m, found[p] = m // p, found.get(p, 0) + 1
        p += 1 + (p > 2)
    if m > 1:
        if m.bit_length() > 20_000 or not gmpy2.is_prime(m, 40):
            raise Unsure("a modulus that cannot be factored")
        found[m] = found.get(m, 0) + 1
    return found


def power_modulo(base, exponent, m):
    """By Euler's theorem in the form that also holds for bases with factors in common."""
    if not isinstance(exponent, Big):
        return gmpy2.powmod(base, exponent.numerator, m)
    phi = mpz(1)
    for p, k in primes_of(m).items():
        phi *= p ** (k - 1) * (p - 1)
    return gmpy2.powmod(base, modulo(exponent, phi) + phi * m.bit_length(), m)


def factorial_modulo(n, m):
    result = mpz(1)
    for p, k in primes_of(m).items():
        left, times = n, 0
        while left and times < k:
            left //= p
            times += left
        if times < k:
            if n > 2_000_000:
                raise Unsure("the last digits of a long factorial")
            return gmpy2.fac(int(n)) % m
    return result * 0


def modulo(x, m):
    """The remainder of a whole number, or `None` when it is not whole."""
    m = mpz(m)
    if not isinstance(x, Big):
        return x.numerator % m if x.denominator == 1 else None
    d = x.rest.denominator
    for c in x.terms.values():
        d = gmpy2.lcm(d, c.denominator)
    total = (x.rest * d).numerator
    for k, c in x.terms.items():
        piece = (c * d).numerator
        for base, e in k:
            base = factorial_modulo(base.n, m * d) if isinstance(base, Factorial) else base
            piece = piece * power_modulo(base, thawed(e), m * d) % (m * d)
        total += piece
    total %= m * d
    return total // d if total % d == 0 else None


class Evaluator:
    estimates = True  # whether the difference from 1 is estimated where its digits are lost

    def __init__(self, prec, final):
        self.prec, self.final = prec, final
        self.snaps = False  # whether every exponent as close to a fraction as can be told is that fraction
        self.scale = 0  # the largest exponent met, in bits
        self.limit = CERTAIN
        self.last = final  # no more digits will come of asking again

    # Intervals

    def seen(self, x):
        """Remembers the size of a value. What may be zero has none: its ends are only noise."""
        side = lib.mpf_sign(x.lo)
        if side and side == lib.mpf_sign(x.hi):
            end = x.hi if side > 0 else x.lo
            self.scale = max(self.scale, abs(int(end[2] + end[3])))
        return x

    def wide(self, x):
        """Any value as an interval."""
        if isinstance(x, Interval):
            return x
        if isinstance(x, Big):
            return self.big_interval(x)
        n, d = int(x.numerator), int(x.denominator)
        if d == 1 and n.bit_length() < 4 * self.prec + 4096:
            exact = lib.from_int(n)
            return self.seen(Interval(exact, exact))
        return self.seen(Interval(lib.from_rational(n, d, self.prec, "f"), lib.from_rational(n, d, self.prec, "c")))

    def around(self, lo, hi):
        """An interval from ends worked out with `GUARD` more bits. mpmath's functions err by a few units in the last place, on either side."""
        if lib.fnan in (lo, hi) or lib.finf in (lo, hi) or lib.fninf in (lo, hi):
            raise Open

        def moved(end, sign):
            if not end[1]:
                return end
            unit = lib.from_man_exp(sign, int(end[2] + end[3]) - self.prec)
            return lib.mpf_add(end, unit, self.prec + GUARD, "f" if sign < 0 else "c")

        return self.seen(Interval(moved(lo, -1), moved(hi, 1)))

    def guarded(self, x):
        """The precision to call a function with. Above some 10,000 bits mpmath's exp, sin, sinh and tanh lose about as many bits as `x` is small."""
        small = -int(x[2] + x[3])
        return self.prec + GUARD + (small if self.prec > 8000 and 0 < small < self.prec else 0)

    def rising(self, function, x):
        return self.around(function(x.lo, self.guarded(x.lo), "n"), function(x.hi, self.guarded(x.hi), "n"))

    def basic(self, function, a, b):
        lo, hi = function((a.lo, a.hi), (b.lo, b.hi), self.prec)
        return self.seen(Interval(lo, hi))

    def negative(self, x):
        return Interval(lib.mpf_neg(x.hi), lib.mpf_neg(x.lo), x.of and (self.negated(x.of[0]), x.of[1]))

    # Decisions

    def sign(self, x):
        """-1, 0 or 1. Zero is only said of an interval when nothing met on the way is small enough to hide behind it."""
        if isinstance(x, Big):
            return self.big_sign(x)
        if not isinstance(x, Interval):
            return gmpy2.sign(x)
        if lib.mpf_sign(x.lo) > 0:
            return 1
        if lib.mpf_sign(x.hi) < 0:
            return -1
        if x.of:
            return self.sign(x.of[0]) * self.sign(x.of[1])
        if not self.final:
            raise Open
        width = max(end[2] + end[3] for end in (x.lo, x.hi) if end[1]) if x.lo[1] or x.hi[1] else -(10**9)
        if width > -self.limit:
            raise Open
        return 0

    def compare(self, a, b):
        return self.sign(self.minus(a, b))

    def fraction_near(self, x):
        """The simple fraction that an interval cannot be told from, or `None`."""
        if not isinstance(x, Interval):
            return x
        if not self.final and not self.snaps:
            raise Open
        if any(end[1] and abs(end[2]) > EXACT_BITS for end in (x.lo, x.hi)):  # not to be written out, and no simple fraction unless it is 0
            return (
                mpq(0)
                if lib.mpf_sign(x.lo) * lib.mpf_sign(x.hi) <= 0 and all(end[2] + end[3] < -self.limit for end in (x.lo, x.hi) if end[1])
                else None
            )
        lo, hi = (mpq(*lib.to_rational(end)) for end in (x.lo, x.hi))
        if hi - lo > mpq(1, mpz(2) ** self.limit):
            raise Open
        # the simplest fraction between the two ends
        lo_end, hi_end = lo, hi
        steps = []
        while True:
            n = lo.numerator // lo.denominator
            if n * hi.denominator >= hi.numerator or n == lo or n + 1 <= hi:
                best = mpq(n if n == lo else n + 1)
                break
            steps.append(n)
            lo, hi = 1 / (hi - n), 1 / (lo - n)
        for n in reversed(steps):
            best = n + 1 / best
        # a number that is no fraction lies between two ends 2^-n apart from fractions of n ÷ 2 bits on
        n = (width.denominator // width.numerator).bit_length() if (width := hi_end - lo_end) else 8 * bits(best)
        if 4 * bits(best) < n:
            return best
        if 5 * bits(best) < 2 * n:
            raise Unsure("a fraction, or a number very close to one")
        return None

    # Arithmetic

    def as_quotient(self, a, b, work):
        """`work` on two quotients (top, bottom, top, bottom), or `None` when one of the two is none, or has grown too long."""
        both = []
        for x in (a, b):
            of = x.of if isinstance(x, Interval) else (x, mpq(1))
            if of is None or any(isinstance(y, Big) and len(y.terms) > 6 for y in of):
                return None
            both += of
        return self.over(*work(*both))

    def plus(self, a, b):
        if self.snaps and isinstance(a, Big) != isinstance(b, Big):  # beside a long number, nothing and other whole numbers may stand in disguise
            a, b = (x if isinstance(x, Big) or (near := self.fraction_near(x)) is None else near for x in (a, b))
        if isinstance(a, Interval) or isinstance(b, Interval):
            t, m = self.times, self.plus
            exact = self.as_quotient(a, b, lambda p, q, r, s: (m(p, r), q) if same_value(q, s) else (m(t(p, s), t(r, q)), t(q, s)))
            if exact is not None:
                return exact
            return self.basic(lib.mpi_add, self.wide(a), self.wide(b))
        if isinstance(a, Big) or isinstance(b, Big):
            return add_big(a, b)
        return self.small(a + b)

    def minus(self, a, b):
        if isinstance(a, Interval) or isinstance(b, Interval):
            if exact_of(exact := self.plus(a, self.negated(b))):
                return exact
            return self.basic(lib.mpi_sub, self.wide(a), self.wide(b))
        if isinstance(a, Big) or isinstance(b, Big):
            return add_big(a, b, -1)
        return self.small(a - b)

    def times(self, a, b):
        for x, y in ((a, b), (b, a)):
            if not isinstance(x, (Interval, Big)) and x == 0:
                return x
        if isinstance(a, Interval) or isinstance(b, Interval):
            exact = self.as_quotient(a, b, lambda p, q, r, s: (self.times(p, r), self.times(q, s)))
            return exact if exact is not None else self.basic(lib.mpi_mul, self.wide(a), self.wide(b))
        if isinstance(a, Big) or isinstance(b, Big):
            return times_big(a, b)
        return self.small(a * b)

    def over(self, a, b):
        if self.sign(b) == 0:
            raise NoValue
        if isinstance(a, (Interval, Big)) or isinstance(b, (Interval, Big)):
            if isinstance(a, Big) and not isinstance(b, (Interval, Big)):
                return times_big(a, 1 / b)
            if isinstance(a, Big) and isinstance(b, Big):
                exact = self.big_quotient(a, b)
                if exact is not None:
                    return exact
            if not isinstance(a, (Interval, Big)) and a == 0:
                return a
            if isinstance(a, Interval) and isinstance(b, Big) and self.sign(a) == 0:
                return mpq(0)
            if isinstance(a, Interval) or isinstance(b, Interval):
                exact = self.as_quotient(a, b, lambda p, q, r, s: (self.times(p, s), self.times(q, r)))
                return exact if exact is not None else self.basic(lib.mpi_div, self.wide(a), self.wide(b))
            out = self.basic(lib.mpi_div, self.wide(a), self.wide(b))
            return Interval(out.lo, out.hi, (a, b))
        return self.small(a / b)

    def small(self, x):
        self.scale = max(self.scale, abs(x.numerator.bit_length() - x.denominator.bit_length()))
        if x.denominator != 1 and bits(x) > EXACT_BITS:
            near = self.wide(x)
            return Interval(near.lo, near.hi, (mpq(x.numerator), mpq(x.denominator)))
        return x

    def big_quotient(self, a, b):
        if a.key() == b.key():
            return mpq(1)
        if len(a.terms) == len(b.terms) == 1 and a.rest == b.rest == 0:
            (k, c), (m, d) = *a.terms.items(), *b.terms.items()
            powers = {base: thawed(e) for base, e in k}
            for base, e in m:
                powers[base] = add_big(powers.get(base, mpq(0)), thawed(e), -1)
            # a negative power is no whole number
            if all(self.sign(e) >= 0 for e in powers.values()):
                key = monomial(powers)
                if all(not isinstance(e, tuple) and not isinstance(base, Factorial) for base, e in key):
                    result = mpq(c / d)
                    for base, e in key:
                        result = self.times(result, self.power(mpq(base), e))
                    return result
                return linear({key: c / d})
        return None

    # Very large whole numbers

    def big_log(self, powers):
        """The natural logarithm of a product of powers."""
        total = mpq(0)
        for base, e in powers:
            if isinstance(base, Factorial):
                log = lib.mpf_loggamma(lib.from_int(int(base.n) + 1), self.prec + GUARD, "n")
                log = self.around(log, log)
            else:
                log = self.ln(mpq(base))
            total = self.plus(total, self.times(self.wide(thawed(e)), log))
        return total

    def big_interval(self, x):
        total = self.wide(x.rest)
        for k, c in x.terms.items():
            total = self.plus(total, self.times(c, self.exp(self.big_log(k))))
        return total

    def big_sign(self, x):
        """Against its largest power, all others are fractions."""
        signs = {gmpy2.sign(c) for c in x.terms.values()}
        if len(signs) == 1 and (
            gmpy2.sign(x.rest) in (0, *signs) or bits(x.rest) < EXACT_BITS // 4 and all(bits(c) < EXACT_BITS // 4 for c in x.terms.values())
        ):
            return signs.pop()
        scale = self.scale
        try:
            side = self.sign(self.against_largest(x))
            if side:
                return side
        except Open:
            pass
        finally:
            self.scale = scale
        # beside the largest power even a million is nothing, so nothing short of whole numbers can say 0
        exact = in_full(x)
        if exact is not None:
            return gmpy2.sign(exact)
        if not self.final:
            raise Open
        if all(modulo(x, m) == 0 for m in MODULI):
            return 0
        raise Unsure("two very large numbers too close to tell apart")

    def against_largest(self, x):
        logs = {k: self.wide(self.big_log(k)) for k in x.terms}
        lead = next(iter(logs))
        for k in logs:
            if k != lead and lib.mpf_gt(logs[k].hi, logs[lead].hi):
                lead = k
        total = self.wide(x.terms[lead])
        for k, c in x.terms.items():
            if k != lead:
                total = self.plus(total, self.times(c, self.exp(self.minus(logs[k], logs[lead]))))
        if x.rest:
            total = self.plus(total, self.times(x.rest, self.exp(self.negative(logs[lead]))))
        return total

    # Powers

    def exp(self, x):
        if not isinstance(x, (Interval, Big)):
            if x == 0:
                return mpq(1)
        x = self.wide(x)
        if x.hi[1] and x.hi[2] + x.hi[3] > 5000:
            raise Unsure("an exponent beyond all measure")
        return self.rising(lib.mpf_exp, x)

    def ln(self, x):
        sign = self.sign(x)
        if sign == 0:
            raise NoValue
        if sign < 0:
            raise NotReal
        if not isinstance(x, (Interval, Big)) and x == 1:
            return mpq(0)
        if isinstance(x, Big) and len(x.terms) == 1 and x.rest == 0:
            ((k, c),) = x.terms.items()
            return self.plus(self.big_log(k), self.ln(c))
        x = self.wide(x)
        if lib.mpf_sign(x.lo) <= 0:
            raise Open
        return self.rising(lib.mpf_log, x)

    def power(self, a, b):
        exact = not isinstance(b, (Interval, Big))
        sign = self.sign(a)
        if sign == 0:
            down = self.sign(b)
            if down < 0:
                raise NoValue
            return mpq(1) if down == 0 else mpq(0)
        if exact and b == 0 or not isinstance(a, (Interval, Big)) and a == 1:
            return mpq(1)
        if sign < 0:
            if isinstance(b, Big):
                odd = modulo(b, 2)
                if odd is None:
                    raise Unsure("a negative number to a very large fraction")
                size = self.power(self.negated(a), b)
                return self.negated(size) if odd else size
            b = self.fraction_near(b)
            if b is None or b.denominator % 2 == 0:
                raise NotReal
            size = self.power(self.negated(a), b)
            return self.negated(size) if b.numerator % 2 else size
        if isinstance(a, Interval) and a.of and exact and b.denominator == 1 and abs(b) <= 6:
            result = functools.reduce(self.times, [a] * int(abs(b)))
            return result if b > 0 else self.over(mpq(1), result)
        if isinstance(a, Interval) and a.of and exact and all(not isinstance(y, Big) or len(y.terms) == 1 and y.rest == 0 for y in a.of):
            ends = [self.power(self.absolute(y), abs(b)) for y in a.of]  # 1 ÷ 10^N to a power is again a quotient of such numbers
            if not any(isinstance(y, Interval) for y in ends):
                return self.over(*ends[:: 1 if b > 0 else -1])
        if self.snaps and isinstance(a, Interval) and exact and b % 2 == 0:  # the square of a root of a fraction is one
            near = self.fraction_near(self.times(a, a))
            if near is not None:
                return self.power(near, b / 2)
        if self.snaps and isinstance(b, Interval):
            near = self.fraction_near(b)
            if near is not None:
                return self.power(a, near)
        if not isinstance(a, (Interval, Big)) and a.numerator == 1 and not isinstance(b, Interval) and self.sign(b) < 0:
            return self.power(1 / a, self.negated(b))
        if exact and isinstance(a, Big):
            result = self.big_to_small(a, b)
            if result is not None:
                return result
        if not isinstance(a, (Interval, Big)):
            if exact:
                result = self.exact_power(a, b)
                if result is not None:
                    return result
            elif isinstance(b, Big) and modulo(b, 1) is not None and a.denominator == 1 and self.sign(b) > 0:
                base, k = root_of(a.numerator)
                return linear({monomial({base: times_big(b, mpq(k))}): mpq(1)})
        return self.exp(self.times(b, self.ln(a)))

    def exact_power(self, a, b):
        """For fractions, where the result is one."""
        q = b.denominator
        if q > 1:
            if q > 100_000:
                return None
            (n, whole), (d, too) = gmpy2.iroot(a.numerator, int(q)), gmpy2.iroot(a.denominator, int(q))
            if not (whole and too):
                return None
            a = mpq(n, d)
        p = b.numerator
        if bits(a) * abs(p) <= EXACT_BITS * (1 if a.denominator == 1 and p > 0 or a.numerator == 1 and p < 0 else 0.1):
            return self.small(a ** int(p))
        if a.denominator == 1 and p > 0:
            base, k = root_of(a.numerator)
            return linear({frozenset([(base, mpq(p * k))]): mpq(1)}) if a != 1 else mpq(1)
        if p < 0:
            a, p = 1 / a, -p
        return self.over(*(self.exact_power(mpq(n), mpq(p)) for n in (a.numerator, a.denominator)))  # both may have to be long

    def big_to_small(self, a, b):
        if len(a.terms) == 1 and a.rest == 0:
            ((k, c),) = a.terms.items()
            powers = {base: thawed(e) for base, e in k}
            if self.sign(c) > 0:
                powers = {base: times_big(e, b) if isinstance(e, Big) else e * b for base, e in powers.items()}
                front = self.exact_power(c, b) if c != 1 else c
                if (
                    front is not None
                    and not isinstance(front, (Big, Interval))
                    and all(modulo(e, 1) is not None and self.sign(e) > 0 for e in powers.values())
                ):
                    return linear({monomial(powers): front})
        if b.denominator == 1 and 0 < b <= 6:
            result = a
            for _ in range(int(b) - 1):
                result = times_big(result, a)
            return result
        return None

    def negated(self, x):
        if isinstance(x, Interval):
            return self.negative(x)
        return times_big(x, mpq(-1)) if isinstance(x, Big) else -x

    # Functions

    def sin_cos(self, x):
        if not isinstance(x, (Interval, Big)) and x == 0:
            return mpq(0), mpq(1)
        if isinstance(x, Big):
            raise Unsure("an angle beyond all measure")
        x = self.wide(x)
        width = lib.mpf_sub(x.hi, x.lo, 30, "c")
        if width[1] and width[2] + width[3] > -4:
            raise Open
        out = []
        for function in (lib.mpf_sin, lib.mpf_cos):
            y = function(x.lo, self.guarded(x.lo), "n")
            ends = [f(y, width, self.prec + GUARD, side) for f, side in ((lib.mpf_sub, "f"), (lib.mpf_add, "c"))] if width[1] else [y, y]
            out.append(self.around(*ends))
        return out

    def circular(self, name, x):
        sin, cos = self.sin_cos(x)
        match name:
            case "sin":
                return sin
            case "cos":
                return cos
            case "tan":
                return self.over(sin, cos)
            case "cot":
                return self.over(cos, sin)
            case "sec":
                return self.over(mpq(1), cos)
            case "csc":
                return self.over(mpq(1), sin)

    def hyperbolic(self, name, x):
        if not isinstance(x, (Interval, Big)) and x == 0:
            return mpq(name == "cosh")
        if name == "tanh":
            x = self.wide(x)
            if min(end[2] + end[3] for end in (x.lo, x.hi)) > 60 and (side := lib.mpf_sign(x.lo)) == lib.mpf_sign(x.hi):
                return self.nearly(mpq(1), side)  # mpmath's would take as much memory as x is large
            # it comes as close to 1 as e^(−2x) is small
            for end in (x.lo, x.hi):
                self.scale = max(self.scale, 3 * abs(int(lib.to_int(end))) if end[2] + end[3] < 60 else ENDLESS)
            # beyond 2^60 nothing changes that is seen, and where all cancels one end may be as large as any noise
            ends = [lib.from_man_exp(lib.mpf_sign(end), 60) if end[2] + end[3] > 60 else end for end in (x.lo, x.hi)]
            return self.rising(lib.mpf_tanh, Interval(*ends))
        if name == "sinh" and not isinstance(x, Big):
            small = self.wide(x)
            if max(end[2] + end[3] for end in (small.lo, small.hi)) <= 0:  # as a difference it would lose its digits
                return self.rising(lib.mpf_sinh, small)
        up, down = self.exp(x), self.exp(self.negated(x))
        return self.over((self.minus if name == "sinh" else self.plus)(up, down), mpq(2))

    def inverse(self, name, x):
        exact = not isinstance(x, (Interval, Big))
        if name == "atan" or name == "asinh":
            if exact and x == 0:
                return x
            return self.rising(lib.mpf_atan if name == "atan" else lib.mpf_asinh, self.wide(x))
        if name == "acosh":
            side = self.compare(x, mpq(1))
            if side < 0:
                raise NotReal
            if side == 0:
                return mpq(0)
            # acosh x = 2 asinh √((x − 1) ÷ 2), as mpmath's own loses its digits next to 1
            half = self.over(self.minus(self.wide(x), mpq(1)), mpq(2))
            return self.times(mpq(2), self.rising(lib.mpf_asinh, self.wide(self.power(half, mpq(1, 2)))))
        sides = self.compare(x, mpq(1)), self.compare(x, mpq(-1))
        if sides[0] > 0 or sides[1] < 0:
            raise NotReal
        if name == "atanh":
            if 0 in sides:
                raise NoValue
            return x if exact and x == 0 else self.rising(lib.mpf_atanh, self.wide(x))
        if 0 in sides:
            half = self.over(self.pi(), mpq(2))
            if name == "asin":
                return half if sides[0] == 0 else self.negated(half)
            return mpq(0) if sides[0] == 0 else self.pi()
        if name == "asin":
            return x if exact and x == 0 else self.rising(lib.mpf_asin, self.wide(x))
        x = self.wide(x)
        return self.around(lib.mpf_acos(x.hi, self.prec + GUARD, "n"), lib.mpf_acos(x.lo, self.prec + GUARD, "n"))

    def pi(self):
        return self.around(*[lib.mpf_pi(self.prec + GUARD, "n")] * 2)

    def factorial(self, x):
        if isinstance(x, Big):
            raise Unsure("the factorial of a very large number")
        if isinstance(x, Interval):
            if (size := max(end[2] + end[3] for end in (x.lo, x.hi))) > self.prec:
                raise Open if size < WIDEST else Unsure("the factorial of a very large number")
            nearest = mpq(lib.to_int(lib.mpf_nint(x.lo, 53 + max(0, x.lo[2] + x.lo[3]), "n")))
            if self.compare(x, nearest) != 0:
                raise NotReal
            x = nearest
        if x.denominator != 1:
            raise NotReal
        if x < 0:
            raise NoValue
        if x > 210_000:
            return linear({frozenset([(Factorial(int(x)), mpq(1))]): mpq(1)})
        return mpq(gmpy2.fac(int(x)))

    def remainder(self, a, b):
        side = self.sign(b)
        if side == 0:
            raise NoValue
        if isinstance(a, Big) and not isinstance(b, (Interval, Big)):
            whole = modulo(times_big(a, mpq(b.denominator)), abs(b.numerator))
            if whole is None:
                raise Unsure("the remainder of a very large fraction")
            left = mpq(whole, b.denominator)
            return left + b if side < 0 and left else left
        if isinstance(b, Big):
            if self.sign(a) * side >= 0 and self.compare(self.absolute(a), self.absolute(b)) < 0:
                return a
            raise Unsure("a remainder by a very large number")
        if isinstance(a, Interval) or isinstance(b, Interval):
            ratio = self.over(a, b)
            if not isinstance(ratio, Interval):
                return mpq(0)
            if max(0, ratio.hi[2] + ratio.hi[3], ratio.lo[2] + ratio.lo[3]) > self.prec:
                raise Open
            down, up = lib.to_int(lib.mpf_floor(ratio.lo)), lib.to_int(lib.mpf_floor(ratio.hi))
            if down != up:
                if up - down == 1 and self.compare(ratio, mpq(up)) == 0:
                    return mpq(0)
                raise Open
            return self.minus(a, self.times(b, mpq(down)))
        ratio = a / b
        return a - b * (ratio.numerator // ratio.denominator)

    def absolute(self, x):
        if isinstance(x, Interval):
            lo, hi = lib.mpf_sign(x.lo), lib.mpf_sign(x.hi)
            if lo >= 0:
                return x
            if hi <= 0:
                return self.negative(x)
            top = lib.mpf_neg(x.lo) if lib.mpf_gt(lib.mpf_neg(x.lo), x.hi) else x.hi
            return Interval(lib.fzero, top)
        return self.negated(x) if self.sign(x) < 0 else x

    # The tree

    def all(self, trees, fatal=()):
        """Every part is looked at, so that what happens does not depend on the order.

        `fatal` are places with a number that leaves the whole without a value, whatever stands in the other place.
        """
        values, no, unreal = {}, False, False
        for place, t in enumerate(trees):
            try:
                values[place] = self.value(t)
            except NoValue:
                no = True
            except NotReal:
                unreal = True
        if unreal and not no:
            no = any(place in values and self.sign(self.minus(values[place], mpq(n))) == 0 for place, n in fatal)
        if no:
            raise NoValue
        if unreal:
            raise NotReal
        return list(values.values())

    def value(self, tree):
        match tree:
            case ("num", digits, scale):
                return self.small(mpq(mpz(digits), mpz(10) ** scale))
            case ("pi",):
                return self.pi()
            case ("e",):
                return self.exp(mpq(1))
            case ("var", _) | ("later", _):
                raise NotReal
            case ("add" | "sub", a, ("pct", b)):
                a, b = self.all([a, b])
                part = self.over(self.times(a, b), mpq(100))
                return self.plus(a, part) if tree[0] == "add" else self.minus(a, part)
            case ("call", "ln" | "log", *args) if args[-1][0] == "pow":
                try:
                    return self.called(tree[1], self.all(args, self.fatal(tree[1], args)))
                except Unsure:
                    return self.log_of_power(args[:-1], *self.all(args[-1][1:]))
            case ("call", name, *args):
                return self.called(name, self.all(args, self.fatal(name, args)))
            case ("add" | "sub", a, b):
                found = (self.plus if tree[0] == "add" else self.minus)(*self.all([a, b]))
                hidden = isinstance(found, Interval) and not found.of and not told_from_nothing(found)
                return hidden and self.estimates and tree[0] == "sub" and ONE in (a, b) and self.short_of_one(a, b) or found
            case ("mul", a, b):
                return self.times(*self.all([a, b]))
            case ("div", a, b):
                return self.over(*self.all([a, b], [(1, 0)]))
            case ("mod", a, b):
                return self.remainder(*self.all([a, b], [(1, 0)]))
            case ("pow", a, b):
                return self.power(*self.all([a, b]))
        (x,) = self.all(tree[1:2])
        match tree[0]:
            case "own":
                return x
            case "neg":
                return self.negated(x)
            case "fact":
                return self.factorial(x)
            case "pct":
                return self.over(x, mpq(100))
            case "deg":
                return self.over(self.times(x, self.pi()), mpq(180))
        raise ValueError(tree[0])

    def log_of_power(self, base, a, b):
        """The logarithm of a power that is itself beyond all measure."""
        if self.sign(a) <= 0:
            raise Unsure("the logarithm of a power beyond all measure")
        log = self.times(b, self.ln(a))
        if not base:
            return log
        base = self.value(base[0])
        if self.sign(base) <= 0 or self.compare(base, mpq(1)) == 0:
            raise Unsure("a base that is none")
        return self.over(log, self.ln(base))

    def nearly(self, limit, side):
        """What atan and tanh make of a number beyond all measure: their limit, less something that no precision shows."""
        self.scale = max(self.scale, ENDLESS)
        limit = self.wide(limit)
        speck = lib.from_man_exp(1, -4 * self.prec)
        below = Interval(lib.mpf_sub(limit.lo, speck, self.prec, "f"), limit.hi)
        return self.seen(below if side > 0 else self.negative(below))

    @staticmethod
    def fatal(name, args):
        """A root of degree 0, a logarithm of 0 and one to the base 0 or 1."""
        return {"root": [(0, 0)], "log": [(0, 0), (0, 1), (1, 0)]}.get(name, []) if len(args) == 2 else []

    def called(self, name, args):
        x = args[-1]
        match name:
            case "abs":
                return self.absolute(x)
            case "sqrt":
                return self.root(mpq(2), x)
            case "root":
                return self.root(args[0], x)
            case "exp":
                return self.exp(x)
            case "ln":
                return self.ln(x)
            case "log":
                return self.log(args[0] if len(args) == 2 else mpq(10), x)
        if name in CIRCULAR:
            return self.circular(name, x)
        try:
            return self.hyperbolic(name, x) if name in ("sinh", "cosh", "tanh") else self.inverse(name, x)
        except Unsure:
            if isinstance(x, Big) and name in ("tanh", "atan"):
                return self.nearly(mpq(1) if name == "tanh" else self.over(self.pi(), mpq(2)), self.sign(x))
            raise

    def root(self, n, x):
        if self.sign(n) == 0:
            raise NoValue
        return self.power(x, self.over(mpq(1), n))

    def log(self, base, x):
        signs = self.sign(base), self.sign(x)
        if 0 in signs or signs[0] > 0 and self.compare(base, mpq(1)) == 0:
            raise NoValue
        if min(signs) < 0:
            raise NotReal
        if not isinstance(x, (Interval, Big)) and not isinstance(base, (Interval, Big)):
            if x == 1:
                return mpq(0)
            (r, k), (s, j) = root_of_fraction(base), root_of_fraction(x)
            if r == s or r * s == 1:
                return mpq(j if r == s else -j, k)
        return self.over(self.ln(x), self.ln(base))

    # The answer

    def cut(self, x, places):
        """floor(|x| × 10^places), and whether nothing is lost by that."""
        x = self.absolute(x)
        if not isinstance(x, Interval):
            n = x * mpz(10) ** places if places >= 0 else x / mpz(10) ** -places
            whole = n.numerator // n.denominator
            return whole, whole == n
        ten = mpz(10) ** abs(places)
        ends = []
        for end in (x.lo, x.hi):
            n = mpq(*lib.to_rational(end))
            n = n * ten if places >= 0 else n / ten
            ends.append((n.numerator // n.denominator, n.denominator == 1))
        (low, on_it), (high, _) = ends
        if low == high and not on_it:
            return low, False
        if x.of and high - low <= 1:
            side = self.compare(x, mpq(high) / ten if places >= 0 else mpq(high) * ten)
            return (high, side == 0) if side >= 0 else (high - 1, False)
        if not self.final:
            raise Open
        if self.compare(x, mpq(high) / ten if places >= 0 else mpq(high) * ten) != 0:
            raise Open
        return high, True

    def huge(self, x):
        residue = modulo(x, mpz(10) ** 20)
        if residue is None:
            return Outcome("long")
        side = self.sign(x)
        x = self.absolute(x)
        last = str(modulo(x, mpz(10) ** 20)).zfill(20)
        count = first = why = None
        scale = self.scale
        try:
            count, first = self.beginning(x)
        except Unsure:
            why = NOT_COUNTED
        except Open:
            if not self.last:
                raise
            try:  # as many bits again as the length has
                length = self.wide(self.ln(x)).hi
                more = Evaluator(self.prec + 2 * max(0, length[2] + length[3]), False)
                if more.prec < 100_000:
                    count, first = more.beginning(x)
                else:
                    why = NOT_COUNTED
            except (Open, Unsure):
                pass
        self.scale = scale  # what is close to a power of ten was settled in whole numbers
        return Outcome("huge", side, last=last, count=count, first=first, why=why)

    def can_be_written(self, x):
        scale = self.scale
        try:
            count, _ = self.beginning(self.absolute(x))
        except Unsure:
            return False
        except Open:
            size = self.wide(self.over(self.ln(self.absolute(x)), self.ln(mpq(10))))
            if not self.last or not lib.mpf_gt(size.lo, lib.from_int(WRITTEN_OUT + 1)):
                raise
            return False
        self.scale = scale
        return int(count) <= WRITTEN_OUT

    def beginning(self, x):
        """How many digits, and the first 20."""
        if any(isinstance(e, tuple) for k in x.terms for _, e in k):
            raise Unsure("more digits than can be counted")
        if len(x.terms) == 1 and x.rest == 0:
            ((powers, c),) = x.terms.items()
            if [base for base, _ in powers] == [10] and (10**60 * c).denominator == 1:  # its digits are those of c
                digits = str((10**60 * c).numerator)
                return str(len(digits) + int(next(iter(powers))[1]) - 60), digits[:20].ljust(20, "0")
        log = self.over(self.ln(x), self.ln(mpq(10)))
        low, high = (int(lib.to_int(lib.mpf_floor(end))) for end in (log.lo, log.hi))
        if low != high:
            width = lib.mpf_sub(log.hi, log.lo, 30, "c")
            if high - low != 1 or width[2] + width[3] > -70:
                raise Open
            # so close to a power of ten that the first 20 digits show nothing of the difference
            side = self.sign(add_big(x, linear({frozenset([(mpz(10), mpq(high))]): mpq(1)}), -1))
            return (str(high), "9" * 20) if side < 0 else (str(high + 1), "1" + "0" * 19)
        first = self.power(mpq(10), self.minus(log, mpq(low - 19)))
        if isinstance(first, Interval):
            ends = [int(lib.to_int(lib.mpf_floor(end))) for end in (first.lo, first.hi)]
            if ends[1] - ends[0] > 1:
                raise Open
            if ends[1] - ends[0] == 1:  # what is taken from a number so long is seen by no logarithm
                side = self.sign(add_big(x, linear({frozenset([(mpz(10), mpq(low - 19))]): mpq(ends[1])}), -1))
                return str(low + 1), str(ends[1] if side >= 0 else ends[0])
            return str(low + 1), str(ends[0])
        return str(low + 1), str(self.cut(first, 0)[0])

    def power_of_ten(self, x):
        """The exponent of scientific notation, 0 for plain."""
        x = self.absolute(x)
        if self.compare(x, mpq(1, mpz(10) ** PLAIN)) >= 0:
            return 0
        log = self.over(self.ln(x), self.ln(mpq(10)))
        low, high = (int(lib.to_int(lib.mpf_floor(end))) for end in (log.lo, log.hi))
        if high - low > 1:
            raise Open
        return high if low == high or self.reaches(x, high, log) else low

    def reaches(self, x, e, log):
        """Whether a number above 0 is 10^e or more, where its logarithm does not tell. A quotient of whole numbers is compared in whole numbers."""
        exact = x.of if isinstance(x, Interval) else (x, mpq(1))
        if exact:
            top, bottom = map(self.absolute, exact)
            return self.compare(self.times(top, self.power(mpq(10), mpq(-e))), bottom) >= 0
        if not self.final:
            raise Open
        return self.compare(x, mpq(1, mpz(10) ** -e)) >= 0 if e >= -100_000 else self.compare(log, mpq(e)) >= 0

    def drift(self, tree):
        """(sign, the logarithm of its amount) of powers, roots and products of quotients next to 1, else `None`. It takes no digits of them."""
        match tree:
            case ("own", a):
                return self.drift(a)
            case ("neg", a):
                return (-found[0], found[1]) if (found := self.drift(a)) else None
            case ("mul" | "div", a, b) if (one := self.drift(a)) and (two := self.drift(b)):
                return one[0] * two[0], (self.plus if tree[0] == "mul" else self.minus)(one[1], two[1])
            case ("pow", a, b) | ("call", "root", b, a) if found := self.drift(a):
                n = self.value(b)
                if isinstance(n, (Interval, Big)) or n == 0 or found[0] < 0 and (n.denominator > 1 or tree[0] != "pow"):
                    return None
                return -1 if found[0] < 0 and n % 2 else 1, self.times(found[1], n) if tree[0] == "pow" else self.over(found[1], n)
            case ("call", "sqrt", a) if (found := self.drift(a)) and found[0] > 0:
                return 1, self.over(found[1], mpq(2))
        x = self.value(tree)
        if not (exact := exact_of(x)) or not (sign := self.sign(x)):
            return None
        top, bottom = map(self.absolute, exact) if isinstance(x, Interval) else (self.absolute(x), mpq(1))
        apart, below = (self.wide(part) for part in (self.minus(top, bottom), bottom))
        apart = self.basic(lib.mpi_div, apart, below)
        return (sign, self.or_its_square(apart)) if largest(apart) < -1 else None  # ln(1 + a) is a, but for less than a²

    def or_its_square(self, x):
        """All that is no further from it than its square."""
        square = lib.mpf_shift(lib.fone, 2 * largest(x))
        return self.seen(Interval(lib.mpf_sub(x.lo, square, self.prec, "f"), lib.mpf_add(x.hi, square, self.prec, "c")))

    def short_of_one(self, a, b):
        """The difference of two of which one is 1, when the other is a power, root or product of quotients next to it: the first digits are lost otherwise."""
        found = self.drift(b if a == ONE else a)
        if not found or found[0] < 0 or largest(found[1]) >= -1 or not told_from_nothing(found[1]):
            return None
        x = self.or_its_square(found[1])  # e^t − 1 is t, but for less than t²
        return self.negated(x) if a == ONE else x

    def side_of_one(self, tree):
        """(sign, on which side of 1 its amount lies, how far from it at most), or `None` when that is not seen without digits."""
        found = self.drift(tree)
        if not found or largest(found[1]) >= -1 or not (side := told_from_nothing(found[1])):
            return None
        return found[0], side, Interval(lib.fzero, lib.mpf_shift(lib.fone, largest(found[1]) + 1))

    def beside_one(self, tree, digits):
        """What is closer to 1 than the digits show."""
        if not (found := self.side_of_one(tree)) or self.compare(found[2], mpq(1, mpz(10) ** (digits + 1))) >= 0:
            return None
        return Outcome("number", found[0], int(mpz(10) ** digits - (found[1] < 0)))

    def order(self, a, b):
        """Which of two sides is the larger, also where only their quotient tells it."""
        try:
            return self.compare(*self.all([a, b]))
        except (Open, Unsure):
            if beside := self.sign(self.value(b)):
                if (found := self.side_of_one(("div", a, b))) and found[0] > 0:
                    return found[1] * beside
            elif a[0] == "sub":
                return self.order(*a[1:])
            elif a[:2] == ("call", "ln"):
                return self.order(a[2], ONE)
            raise

    def hyperbolic_tangent(self, tree, digits):
        """That of a large number, alone, with a sign or below a line: what it lacks to 1 is less than 2 ÷ e^(2x), and one over it is as much above 1."""
        found = bounded(tree)
        if not found:
            return None
        sign, below, x = found
        x = self.value(x)
        if self.compare(self.absolute(x), mpq(2 * digits + 10)) <= 0:
            return None
        return Outcome("number", sign * self.sign(x), int(mpz(10) ** digits - (not below)))

    def answer(self, tree, digits):
        if tree[0] == "rel":
            _, sign, a, b = tree
            side = self.order(a, b)
            holds = {"=": side == 0, "≠": side != 0, "<": side < 0, "≤": side <= 0, ">": side > 0, "≥": side >= 0}[sign]
            return Outcome("true" if holds else "false")
        if found := self.hyperbolic_tangent(tree, digits):
            return found
        try:
            return self.number(tree, digits)
        except (Open, Unsure) as why:
            if self.prec > WIDEST:  # with fewer digits it was the same
                raise why
            try:
                found = self.beside_one(tree, digits)
            except (Open, Unsure, NoValue, NotReal):
                found = None
            if found:
                return found
            raise why

    def number(self, tree, digits):
        x = self.value(tree)
        if isinstance(x, Big) and self.sign(self.minus(x, x.rest)) == 0:  # all that is long in it goes away
            x = x.rest
        if isinstance(x, Big):
            out = self.huge(x)
            if not self.can_be_written(x):
                return out
            x = written_out(x)
        side = self.sign(x)
        if side == 0:
            return Outcome("number", 0, ends=True, rational=not isinstance(x, Interval))
        places = digits
        if isinstance(x, Interval):
            near, far = (lib.mpf_abs(end) for end in ((x.lo, x.hi) if side > 0 else (x.hi, x.lo)))
            if near[2] + near[3] > WRITTEN_OUT * 3.33:
                return Outcome("long", why=MAYBE_WHOLE)
            if far[2] + far[3] > WRITTEN_OUT * 3.33:
                raise Open
        scale = self.scale
        e = self.power_of_ten(x)
        self.scale = scale
        if e < -10_000 and isinstance(x, Interval) and x.of:
            x = self.times(x, self.power(mpq(10), mpq(-e)))
            if isinstance(x, Big) and (x := in_full(x)) is None:
                raise Open
            places = digits
        elif e < -10_000 and isinstance(x, Interval):
            x = self.exp(self.minus(self.ln(self.absolute(x)), self.times(mpq(e), self.ln(mpq(10)))))
            places = digits
        elif e:
            places = digits - e
        cut, ends = self.cut(x, places)
        return Outcome("number", side, cut, ends, e, rational=not isinstance(x, Interval))


def bounded(tree):
    """(sign, whether it is 1 over it, x) when it is the hyperbolic tangent of x, or `None`."""
    sign, below = 1, False
    while tree[0] in ("neg", "own") or tree[0] == "div" and tree[1] in (("num", "1", 0), ("neg", ("num", "1", 0))):
        if tree[0] == "div":
            sign, below, tree = sign if tree[1][0] == "num" else -sign, not below, tree[2]
        else:
            sign, tree = -sign if tree[0] == "neg" else sign, tree[1]
    return (sign, below, tree[2]) if tree[:2] == ("call", "tanh") else None


def large_tangent(tree, digits):
    """Whether it is the hyperbolic tangent, or 1 over it, of a number so large that so many digits do not tell it from 1."""
    if not (found := bounded(tree)):
        return False
    ev = Evaluator(200, False)
    try:
        return ev.compare(ev.absolute(ev.value(found[2])), mpq(2 * digits + 10)) > 0
    except (Open, Unsure, NoValue, NotReal):
        return False


def first_look(tree):
    """An interval of some 60 digits that holds the value, for a statement that of the difference; `None` when more is needed even for that."""
    ev = Evaluator(200, False)
    try:
        x = ev.wide(ev.minus(*ev.all(list(tree[2:]))) if tree[0] == "rel" else ev.value(tree))
    except (Open, Unsure, NoValue, NotReal):
        return None
    return None if {lib.finf, lib.fninf, lib.fnan} & {x.lo, x.hi} else x


def seen(tree):
    """Whether its size is known at a first look, because nothing in it cancels."""
    ev = Evaluator(200, False)
    ev.estimates = False
    try:
        return ev.sign(ev.value(tree)) != 0
    except (Open, Unsure, NoValue, NotReal):
        return False


def written_out(x):
    """All of a long number whose digits can still be written."""
    total = x.rest
    for powers, c in x.terms.items():
        for base, e in powers:
            c = c * mpq(number(base)) ** int(e)
        total += c
    return total


def ladder(digits):
    start = int(digits * 3.33) + 90
    return start, 3 * start, 9 * start


def evaluated(work, digits):
    """`work(evaluator)` at growing precision, until it is settled."""
    scale = 0
    try:
        steps = list(ladder(digits))
        for prec in steps:  # may grow by one
            ev = Evaluator(prec, False)
            ev.last = prec == steps[-1]
            try:
                out = work(ev)
            except Open:
                scale = max(scale, ev.scale)
                if scale > WIDEST and len(steps) == 3 and ev.last:  # equality is out of reach, but digits may not be
                    steps.append(max(3 * prec, 3 * CERTAIN) + (scale if scale <= DEEPEST else 0))
                continue
            return out
        while True:
            if scale > WIDEST:
                raise Unsure("sizes too far apart")
            ev = Evaluator(max(ladder(digits)[2], 2 * CERTAIN) + 8 * scale, True)
            ev.limit = CERTAIN + 4 * scale
            out = work(ev)
            if ev.scale <= scale:
                return out
            scale = ev.scale
    except Unsure as why:
        return Outcome("unsure", why=str(why))
    except Open:
        return Outcome("unsure", why="not settled")


def answer(tree, digits):
    def work(ev):
        try:
            return ev.answer(tree, digits)
        except NoValue:
            return Outcome("no")
        except NotReal:
            return Outcome("notyet")

    return evaluated(work, digits)


def as_fraction(tree):
    """The value, if fractions are enough all the way and it is short enough to be written."""
    try:
        x = Evaluator(200, False).value(tree)
    except (Open, Unsure, NoValue, NotReal):
        return None
    return None if isinstance(x, (Interval, Big)) else x


def is_whole(tree):
    """Whether what fractions make of it is a whole number, however long: `False` also where that is not known."""
    try:
        x = Evaluator(200, False).value(tree)
        return not isinstance(x, Interval) and modulo(x, 1) is not None
    except (Open, Unsure, NoValue, NotReal):
        return False


def digits_of(ev, x):
    """How many digits the numbers have of which it is made."""
    if not isinstance(x, Big):
        return bits(x) * math.log10(2)
    ends = [ev.wide(ev.big_log(k)).hi for k in x.terms]
    return max(lib.to_float(end) if end[2] + end[3] < 1000 else math.inf for end in ends) / math.log(10)


@functools.lru_cache(maxsize=5000)
def length(tree):
    """How many digits its value has before or behind the mark, or 0 if that is not known at a first look."""
    ev = Evaluator(200, False)
    try:
        x = ev.value(tree)
        if isinstance(x, Big):
            return digits_of(ev, x)
    except Unsure:
        return math.inf
    except (Open, NoValue, NotReal):
        return 0
    if isinstance(x, Interval):
        return max((abs(int(end[2] + end[3])) for end in (x.lo, x.hi) if end[1]), default=0) * math.log10(2)
    return abs(x.numerator.bit_length() - x.denominator.bit_length()) * math.log10(2)


def proof_lengths(tree, shown, e):
    """How many digits are compared to tell a quotient from `shown` × 10^`e` beside it: with both sides multiplied out, and with only what is left of them
    when what they have in common is taken away. `None` if it is not known as a quotient."""

    def work(ev):
        try:
            x = ev.value(tree)
        except (NoValue, NotReal):
            return None
        of = x.of if isinstance(x, Interval) else (x, mpq(1))
        if not of:
            return None
        up, down = (ev.power(mpq(10), mpq(max(0, sign * e))) for sign in (-1, 1))
        left = ev.minus(ev.times(of[0], up), ev.times(ev.times(of[1], ev.value(shown)), down))
        return 2 * max(digits_of(ev, part) for part in of), math.inf if isinstance(left, Interval) else digits_of(ev, left)

    found = evaluated(work, 30)
    return None if isinstance(found, Outcome) else found


def as_whole(tree, digits):
    """What a number too long to work out would be if its bases and exponents are the fractions they cannot be told from, or `None`."""
    ev = Evaluator(4 * CERTAIN, False)
    ev.snaps = ev.last = True
    try:
        return ev.answer(tree, digits)
    except (Open, Unsure, NoValue, NotReal):
        return None


def plain_value(tree):
    """("", q) or ("π", q) when a value of any making cannot be told from the short fraction q or from q × π, or `None`."""
    ev = Evaluator(4 * CERTAIN, False)
    ev.snaps = True
    for unit in ("", "π"):
        try:
            x = ev.value(tree)
            near = ev.fraction_near(ev.over(x, ev.pi()) if unit else x)
        except (Open, Unsure, NoValue, NotReal):
            continue
        if near is not None and not isinstance(near, Big) and bits(near) < 400:
            return unit, near
    return None


def differ_by_less(a, b, digits):
    """Whether two trees have values closer than 10^−digits: `False` also when one has none, `None` when it cannot be settled."""

    def work(ev):
        try:
            x = ev.minus(*ev.all([a, b]))
        except (NoValue, NotReal):
            return False
        if isinstance(x, Big):
            return False
        x = ev.absolute(x)
        if not isinstance(x, Interval):
            return x < mpq(1, mpz(10) ** digits)
        line = lib.from_rational(1, 10**digits, ev.prec, "f")
        if lib.mpf_lt(x.hi, line):
            return True
        if lib.mpf_gt(x.lo, line):
            return False
        raise Open

    found = evaluated(work, digits + 20)
    if isinstance(found, bool):
        return found
    side = as_fraction(b)
    one = (
        evaluated(lambda ev: ev.beside_one(a, digits), 30) if side in (1, -1) else None
    )  # of a power with a long exponent that is seen without digits
    return True if one and one.kind == "number" and one.sign == side else None


def are_equal(a, b):
    """Whether two trees have the same value: `False` also when one has none, `None` when it cannot be settled."""

    def work(ev):
        try:
            return ev.compare(*ev.all([a, b])) == 0
        except (NoValue, NotReal):
            return False

    found = evaluated(work, 30)
    return found if isinstance(found, bool) else None
