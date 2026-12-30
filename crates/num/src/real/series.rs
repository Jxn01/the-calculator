//! Numbers in which something tiny stands beside something larger, by the first terms of power series.
//!
//! A number `x` is taken as a form and a bound: `|x − form| ≤ 2^rest`. Forms are added and multiplied as always, so what two functions have in
//! common cancels exactly, and what remains is seen as soon as it is larger than the bound. A long whole number `T` stands in them as `e^(ln T)`,
//! and others are written in powers of it: so `10^−5000` is `T^−1`, and its powers cost the same however many digits they would have. That a
//! number is zero is never said here.
//!
//! Each series is `1 + r(0) w (1 + r(1) w (1 + …))` with short fractions `r(j)`, none of them larger than `2^g`. Let `|w| ≤ 2^(t − g)` and
//! `t ≤ −2`. Then every term is no more than a quarter of the one before, so all of them after `w^n` are less than `2 · 2^((n + 1) t)` together.
//! The derivative is no larger than `2^g (1 + 2 · 2^t + 3 · 2^(2t) + …) ≤ 2^(g + 1)`, so an error `d` in `w` changes the sum by no more than
//! `2^(g + 1) d`.
//!
//! | Series | `w` | `r(j)` | `2^g` |
//! |---|---|---|---|
//! | `e^u` | `u` | `1 ÷ (j + 1)` | 1 |
//! | `(1 + u)^(p ÷ q)` | `u` | `(p − q j) ÷ (q (j + 1))` | `|p ÷ q| + 1` |
//! | `ln(1 + u) ÷ u` | `u` | `−(j + 1) ÷ (j + 2)` | 1 |
//! | `atan(u) ÷ u` | `u²` | `−(2j + 1) ÷ (2j + 3)` | 1 |
//! | `cos u` | `u²` | `−1 ÷ ((2j + 1) (2j + 2))` | 1 |
//! | `sin(u) ÷ u` | `u²` | `−1 ÷ ((2j + 2) (2j + 3))` | 1 |
use super::{Operation, Real, Sign};
use crate::canon::{Base, Canon, Factorial, Term, ratio};
use crate::value::Value;
use crate::value::digits::{real_of, real_of_term};
use crate::{CALL, Fuel, Int, Rat, Stop};
use alloc::vec::Vec;

/// What is smaller than another number by so many binary digits is tiny beside it.
const GAP: i64 = 64;

/// The size of a term is known to be from 2^m to 2^(m + 2), and a form has no more than 256 of them. So 2^(m + LOOSE) is a bound for all of them
/// together, and four times that.
const LOOSE: i64 = 12;

/// Whole numbers up to this length are what they are.
const SHORT: u64 = 100;

/// Higher powers of a long number are not looked for in another one.
const MOST_TIMES: u64 = 16;

/// No size is below 2 to minus this, and a smaller bound is raised to that.
const SMALLEST: i64 = 1 << 59;

/// Operations may lie so deep inside each other.
const DEEPEST: u32 = 64;

/// A number no further than `2^rest` from a form, or the form itself.
struct Close {
    form: Canon,
    rest: Option<i64>,
}

struct Series {
    /// Long whole numbers, and what stands for them.
    known: Vec<(Int, Canon)>,
    /// Those of them that stand for themselves.
    bases: Vec<(Int, Canon)>,
    /// So many terms are taken after the first one.
    order: i64,
    depth: u32,
}

impl Real {
    /// The sign of a number and the number itself as closely as was needed to see that, if there is something tiny or long in it and the first
    /// terms of series tell.
    pub(crate) fn by_series(&self, fuel: &mut Fuel) -> Result<Option<(Sign, Real)>, Stop> {
        if let Operation::Near(x, rest, _) = &self.0.operation {
            return Ok(x.sign_within(-rest - 2, fuel)?.map(|sign| (sign, self.clone())));
        }
        let mut numbers = Vec::new();
        if !self.has_long_numbers(&mut numbers, DEEPEST, fuel)? {
            return Ok(None);
        }
        let mut series = Series { known: Vec::new(), bases: Vec::new(), order: 0, depth: 0 };
        numbers.iter().try_for_each(|number| series.take(number, fuel))?;
        for order in [2, 5, 9] {
            (series.order, series.depth) = (order, 0);
            match series.of(self, fuel).and_then(|x| Ok((x.parts(fuel)?.0, x))) {
                Ok((sign, Close { form, rest })) => {
                    let near = |form| Real::new(Operation::Near(form, rest.unwrap_or(-2 * SMALLEST), self.clone()));
                    return Ok(real_of(&form).map(|form| (sign, near(form))));
                }
                Err(Stop::TooBig) => {}
                Err(stop) => return Err(stop),
            }
        }
        Ok(None)
    }

    /// A product of nothing but one number, as that number and how often it is there.
    fn as_power(&self, depth: u32) -> (&Real, i64) {
        if let (Operation::Mul(a, b), Some(depth)) = (&self.0.operation, depth.checked_sub(1)) {
            let (x, n) = a.as_power(depth);
            if a.is_same(b) {
                return (x, n.saturating_mul(2));
            }
            if x.is_same(b) {
                return (x, n.saturating_add(1));
            }
        }
        (self, 1)
    }

    /// Whether something in it is tiny or long, and all the long whole numbers in rising order.
    fn has_long_numbers(&self, numbers: &mut Vec<Int>, depth: u32, fuel: &mut Fuel) -> Result<bool, Stop> {
        fuel.spend(CALL)?;
        let Some(depth) = depth.checked_sub(1) else { return Ok(false) };
        let mut found = self.0.top.get().is_some_and(|top| top.abs() > GAP);
        if let Operation::Rat(value) = &self.0.operation {
            for part in [value.num().abs(), value.den().clone()] {
                if part.bits() > SHORT {
                    found = true;
                    fuel.spend(part.bits() / 32)?;
                    if let Err(place) = numbers.binary_search(&part) {
                        numbers.insert(place, part);
                    }
                }
            }
        }
        for x in self.0.operation.operands().into_iter().flatten() {
            found |= x.has_long_numbers(numbers, depth, fuel)?;
        }
        Ok(found)
    }
}

/// The place of the highest binary digit of a term, or one less, if it is not far from where the first bound of the term says.
fn place(term: &Term, fuel: &mut Fuel) -> Result<i64, Stop> {
    real_of_term(term).ok_or(Stop::TooBig)?.place(i64::MIN, 4 * GAP, fuel)?.ok_or(Stop::TooBig)
}

/// `2^this` is a bound for the whole, and `2^(this − LOOSE)` for no term of it. None for zero.
fn top(form: &Canon, fuel: &mut Fuel) -> Result<Option<i64>, Stop> {
    form.terms().iter().try_fold(None, |top, term| Ok(top.max(Some(place(term, fuel)? + LOOSE))))
}

/// The terms from this place on and those below it, which are less than `2^(at + LOOSE)` together.
fn split(form: &Canon, at: i64, fuel: &mut Fuel) -> Result<(Canon, Canon), Stop> {
    let (mut large, mut small) = (Vec::new(), Vec::new());
    for term in form.terms() {
        if place(&term, fuel)? < at { small.push(term) } else { large.push(term) }
    }
    Ok((Canon::from_terms(large, fuel)?, Canon::from_terms(small, fuel)?))
}

impl From<Canon> for Close {
    fn from(form: Canon) -> Close {
        Close { form, rest: None }
    }
}

impl Close {
    fn plus(&self, other: &Close, fuel: &mut Fuel) -> Result<Close, Stop> {
        Ok(Close { form: self.form.add(&other.form, fuel)?, rest: self.rest.max(other.rest).map(|rest| rest + 1) })
    }

    /// `x y − f g = (x − f) g + (y − g) f + (x − f) (y − g)`
    fn times(&self, other: &Close, fuel: &mut Fuel) -> Result<Close, Stop> {
        let form = self.form.mul(&other.form, fuel)?;
        let mut largest = None;
        if self.rest.max(other.rest).is_some() {
            let (f, g) = (top(&self.form, fuel)?, top(&other.form, fuel)?);
            for (a, b) in [(self.rest, g), (other.rest, f), (self.rest, other.rest)] {
                largest = largest.max(a.zip(b).map(|(a, b)| a + b));
            }
        }
        let Some(rest) = largest else { return Ok(form.into()) };
        let rest = rest.max(-SMALLEST) + 2;
        Ok(Close { form: split(&form, rest - LOOSE, fuel)?.0, rest: Some(rest + 1) })
    }

    /// The sign, the head and `u`, if the number is `head · (1 + u)` with a tiny `u`.
    fn parts(&self, fuel: &mut Fuel) -> Result<(Sign, Canon, Close), Stop> {
        let highest = top(&self.form, fuel)?.ok_or(Stop::TooBig)? - LOOSE;
        let (head, tail) = split(&self.form, highest - GAP, fuel)?;
        let real = real_of(&head).ok_or(Stop::TooBig)?;
        let size = real.msb(highest - GAP / 2, fuel)?.ok_or(Stop::TooBig)?;
        let sign = real.sign_within(2 - size, fuel)?.ok_or(Stop::TooBig)?;
        let rest = self.rest.map(|rest| rest - size);
        if rest > Some(-GAP / 2) {
            return Err(Stop::TooBig);
        }
        let form = if tail.is_zero() { tail } else { tail.mul(&head.inverse(fuel)?, fuel)? };
        Ok((sign, head, Close { form, rest }))
    }

    /// The part that is not tiny, and the part that is.
    fn beside_zero(&self, fuel: &mut Fuel) -> Result<(Canon, Close), Stop> {
        let (head, form) = split(&self.form, -GAP, fuel)?;
        Ok((head, Close { form, rest: self.rest }))
    }
}

impl Series {
    fn of(&mut self, x: &Real, fuel: &mut Fuel) -> Result<Close, Stop> {
        fuel.spend(CALL)?;
        if self.depth == DEEPEST {
            return Err(Stop::TooBig);
        }
        self.depth += 1;
        let close = match (x.as_power(DEEPEST), &x.0.operation) {
            ((_, 1), operation) => self.of_operation(operation, fuel),
            ((x, n), _) => self.of(x, fuel).and_then(|x| self.power(&x, n, 1, fuel)),
        };
        self.depth -= 1;
        close
    }

    fn of_operation(&mut self, operation: &Operation, fuel: &mut Fuel) -> Result<Close, Stop> {
        Ok(match operation {
            Operation::Rat(value) => {
                let bottom = self.whole(value.den(), fuel)?.into();
                self.power(&bottom, -1, 1, fuel)?.times(&self.whole(value.num(), fuel)?.into(), fuel)?
            }
            Operation::Pi => Canon::pi().into(),
            Operation::E => Canon::whole(1).exp(fuel)?.into(),
            Operation::Ln2 => Canon::whole(2).ln(fuel)?.into(),
            Operation::Factorial(n, ..) => {
                Canon::from(Base::Factorial(Factorial { n: n.clone(), digits: Real::factorial(n.clone()) })).into()
            }
            Operation::Add(a, b) => self.of(a, fuel)?.plus(&self.of(b, fuel)?, fuel)?,
            Operation::Mul(a, b) => self.of(a, fuel)?.times(&self.of(b, fuel)?, fuel)?,
            Operation::Neg(x) => self.of(x, fuel)?.times(&Canon::whole(-1).into(), fuel)?,
            Operation::Inv(x) => {
                let x = self.of(x, fuel)?;
                self.power(&x, -1, 1, fuel)?
            }
            Operation::Root(x, k) => {
                let x = self.of(x, fuel)?;
                self.power(&x, 1, (*k).into(), fuel)?
            }
            Operation::Exp(x) => {
                let (head, x) = self.of(x, fuel)?.beside_zero(fuel)?;
                self.sum(&x, 0, &|j| (1, j + 1), fuel)?.times(&head.exp(fuel)?.into(), fuel)?
            }
            Operation::Sin(x) | Operation::Cos(x) => {
                let (head, x) = self.of(x, fuel)?.beside_zero(fuel)?;
                let square = x.times(&x, fuel)?;
                let cos = self.sum(&square, 0, &|j| (-1, (2 * j + 1) * (2 * j + 2)), fuel)?;
                let sin = self.sum(&square, 0, &|j| (-1, (2 * j + 2) * (2 * j + 3)), fuel)?.times(&x, fuel)?;
                let direction = head.direction(fuel)?;
                let (by_cos, by_sin) = match operation {
                    Operation::Sin(_) => (direction.sin, direction.cos),
                    _ => (direction.cos, direction.sin.neg(fuel)?),
                };
                cos.times(&by_cos.into(), fuel)?.plus(&sin.times(&by_sin.into(), fuel)?, fuel)?
            }
            Operation::Ln(x) => {
                let (_, head, x) = self.of(x, fuel)?.parts(fuel)?;
                self.sum(&x, 0, &|j| (-(j + 1), j + 2), fuel)?.times(&x, fuel)?.plus(&head.ln(fuel)?.into(), fuel)?
            }
            Operation::Atan(x) => {
                let x = self.of(x, fuel)?;
                self.atan(x, fuel)?
            }
            Operation::Near(_, _, x) => self.of(x, fuel)?,
            _ => return Err(Stop::TooBig),
        })
    }

    /// The series with the fractions `r(j)`, none of them larger than `2^growth`.
    fn sum(&self, w: &Close, growth: i64, r: &dyn Fn(i64) -> (i64, i64), fuel: &mut Fuel) -> Result<Close, Stop> {
        let mut sum = Canon::whole(1);
        let Some(t) = top(&w.form, fuel)?.max(w.rest) else { return Ok(sum.into()) };
        let t = t.max(-SMALLEST) + growth + 1;
        if t > -GAP / 4 {
            return Err(Stop::TooBig);
        }
        let rest = (self.order + 1) * t;
        for j in (0..self.order).rev() {
            let (p, q) = r(j);
            sum = sum.mul(&w.form, fuel)?.scale(&ratio(p, q, fuel)?, fuel)?.add(&Canon::whole(1), fuel)?;
            // What is dropped here would have been multiplied by j more factors that are no larger than 2^t.
            sum = split(&sum, rest - j * t - LOOSE, fuel)?.0;
        }
        // No more than ten parts of this size were dropped, and there are two more bounds.
        let rest = rest.max(w.rest.map_or(rest, |rest| rest + growth)) + 4;
        Ok(Close { form: sum, rest: Some(rest.max(-SMALLEST)) })
    }

    /// `x^(p ÷ q)`, where a fraction is given to numbers above zero only.
    fn power(&self, x: &Close, p: i64, q: i64, fuel: &mut Fuel) -> Result<Close, Stop> {
        let exponent = ratio(p, q, fuel)?;
        if x.form.len() == 1 && x.rest.is_none() {
            return Ok(x.form.power_of_positive(&exponent, fuel)?.into());
        }
        let (sign, head, x) = x.parts(fuel)?;
        // |p ÷ q| + 1 is no larger than 2 to this power.
        let growth = i64::from((p / q).unsigned_abs().bit_width()) + 1;
        if growth > GAP / 2 || q > 1 && sign == Sign::Negative {
            return Err(Stop::TooBig);
        }
        let sum = self.sum(&x, growth, &|j| (p - q * j, q * (j + 1)), fuel)?;
        sum.times(&head.power_of_positive(&exponent, fuel)?.into(), fuel)
    }

    fn atan(&self, x: Close, fuel: &mut Fuel) -> Result<Close, Stop> {
        // atan(c + u) = atan c + atan(u ÷ (1 + c (c + u)))
        let (head, tail) = x.beside_zero(fuel)?;
        let divisor = x.times(&head.clone().into(), fuel)?.plus(&Canon::whole(1).into(), fuel)?;
        let u = self.power(&divisor, -1, 1, fuel)?.times(&tail, fuel)?;
        let sum = self.sum(&u.times(&u, fuel)?, 0, &|j| (-(2 * j + 1), 2 * j + 3), fuel)?.times(&u, fuel)?;
        let of_head = match real_of(&head) {
            _ if head.is_zero() => head,
            Some(real) => Value::of(head, real).form_of_atan(fuel)?,
            None => return Err(Stop::TooBig),
        };
        sum.plus(&of_head.into(), fuel)
    }

    fn whole(&self, number: &Int, fuel: &mut Fuel) -> Result<Canon, Stop> {
        if number.bits() <= SHORT {
            return Ok(Rat::from(number.clone()).into());
        }
        fuel.spend(number.bits() / 64)?;
        let size = number.abs();
        let (_, form) = self.known.iter().find(|(known, _)| *known == size).ok_or(Stop::TooBig)?;
        if number.signum() < 0 { form.neg(fuel) } else { Ok(form.clone()) }
    }

    /// Finds a form for a long whole number: a few powers of the same base with short fractions before them, or a base of its own.
    fn take(&mut self, number: &Int, fuel: &mut Fuel) -> Result<(), Stop> {
        for (base, form) in self.bases.clone() {
            if let Some(form) = self.in_powers(number, &base, &form, fuel)? {
                self.known.push((number.clone(), form));
                return Ok(());
            }
        }
        let form = Canon::from(Base::Exp(Canon::opaque(Some(Real::from_rat(Rat::from(number.clone())).ln()))));
        self.bases.push((number.clone(), form.clone()));
        self.known.push((number.clone(), form));
        Ok(())
    }

    fn in_powers(&mut self, number: &Int, base: &Int, form: &Canon, fuel: &mut Fuel) -> Result<Option<Canon>, Stop> {
        // The number is the sum and `left ÷ by`.
        let (mut sum, mut left, mut by) = (Canon::whole(0), number.clone(), Int::ONE);
        while left.bits() > SHORT {
            let times = (2 * left.bits() / base.bits()).div_ceil(2);
            if times > MOST_TIMES {
                return Ok(None);
            }
            let form = form.power(times as i64, fuel)?;
            let power = match self.known.iter().find(|(_, known)| *known == form) {
                Some((power, _)) => power.clone(),
                None => {
                    let power = base.pow(times, fuel)?;
                    self.known.push((power.clone(), form.clone()));
                    power
                }
            };
            let Some((p, q)) = simple_ratio(&left, &power, fuel)? else { return Ok(None) };
            let rest = left.mul(&q, fuel)?.sub(&power.mul(&p, fuel)?);
            by = by.mul(&q, fuel)?;
            if rest.bits() + SHORT / 4 > left.bits() || by.bits() > SHORT {
                return Ok(None);
            }
            sum = sum.add(&form.scale(&Rat::new(p, by.clone(), fuel)?.ok_or(Stop::TooBig)?, fuel)?, fuel)?;
            left = rest;
        }
        sum.add(&Rat::new(left, by, fuel)?.ok_or(Stop::TooBig)?.into(), fuel).map(Some)
    }
}

/// A short fraction close to `a ÷ b`, for two numbers of about the same length.
fn simple_ratio(a: &Int, b: &Int, fuel: &mut Fuel) -> Result<Option<(Int, Int)>, Stop> {
    // The first digits are enough.
    let below = b.bits().saturating_sub(3 * SHORT);
    let (mut a, mut b) = (a.shr(below), b.shr(below));
    let (enough, mut last, mut next) = (b.bits(), (Int::ZERO, Int::ONE), (Int::ONE, Int::ZERO));
    while next.1.bits() < SHORT / 2 {
        let Some((times, rest)) = a.div_rem(&b, fuel)? else { return Ok(None) };
        let (p, q) = (last.0.add(&times.mul(&next.0, fuel)?), last.1.add(&times.mul(&next.1, fuel)?));
        (last, next) = (next, (p, q));
        (a, b) = (b, rest);
        if b.bits() + SHORT / 2 < enough {
            return Ok(Some(next));
        }
    }
    Ok(None)
}
