//! Numbers that are too long to be written as a fraction, but not to be described: `9^9^9`, `10^10^100 − 1`, `(10^9)!`, `(1 + 10^−9)^(10^9)`.
//!
//! A [`Huge`] is a sum of fractions times products of powers, and every exponent is such a number again. Three questions are answered about it,
//! each from a proof of its own, and each may stay open:
//!
//! - What is left when it is divided by something: [`remainder`]. The last digits come from this.
//! - Between which bounds it lies: [`size`]. How many digits there are comes from this, and the first ones.
//! - Whether it is above or below zero, also where no bounds can be had: [`order`].
mod logarithm;
mod order;
mod remainder;
mod size;
#[cfg(test)]
mod tests;

use crate::reply::Long;
use crate::show::{Cut, LARGEST_EXPONENT, MOST_BITS, MOST_DIGITS, Shown};
use alloc::boxed::Box;
use alloc::collections::BinaryHeap;
use alloc::rc::Rc;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::{mem, slice};
use num::factor::{factor, few_primes, is_surely_prime};
use num::{CALL, Fuel, Int, Nat, Rat, Stop};

/// `Σ factor · product + rest`, no factor zero and no two products alike. Without terms it is a fraction in hand.
///
/// All numbers in it are shared, so a copy costs next to nothing however long they are.
#[derive(Clone)]
pub struct Huge {
    terms: Vec<Term>,
    rest: Rc<Rat>,
}

#[derive(Clone)]
struct Term {
    /// Has no factor in common with the bases.
    factor: Rc<Rat>,
    /// Shared by all numbers that were made from this one, so that much is worked out only once.
    product: Rc<Product>,
}

/// Powers with different bases.
type Product = Vec<Power>;

#[derive(Clone)]
struct Power {
    base: Base,
    /// A whole number, not zero.
    exponent: Huge,
}

#[derive(Clone)]
enum Base {
    /// From [`factor`]: nearly always a prime, so that equal products look alike.
    Number(Rc<Int>),
    /// `n!` for this `n`, which is above [`MOST_FACTORIAL`]. If it is not in hand, it has more than [`MOST_DIGITS`] digits.
    Factorial(Huge),
}

/// What there is to say about a number.
pub enum Answer {
    /// It can be written out after all.
    Fraction(Rc<Rat>),
    Number(Shown),
    Long(Long),
}

/// Up to so many binary digits for each decimal one before the mark, division beats logarithms.
const LONGEST_QUOTIENT: u64 = 256;

/// The largest number whose factorial has no more than [`MOST_DIGITS`] digits.
pub const MOST_FACTORIAL: u64 = 205_022;

/// Two products are alike if one is a fraction of the other with no more binary digits than this, and than twice those of the factors before
/// them: what is multiplied out in one factor may be in the product of the other.
const LONGEST_RATIO: u64 = 1 << 12;

/// Longer sums are not kept.
const MOST_TERMS: usize = 64;

/// A sum is multiplied out up to this power.
const LARGEST_POWER_OF_SUM: i64 = 16;

/// Two factorials whose numbers are no further apart are divided.
const LARGEST_GAP: u64 = 1 << 16;

/// Factorials with more binary digits than this are not taken in hand.
const LONGEST_FACTORIAL: u64 = 1 << 23;

/// How many digits are said of either end.
const END: u32 = 20;

/// What it may cost to find out on which side of a round number a number lies.
const MOST_FOR_SIDE: u64 = 1 << 31;

/// What is known about the digits at the front.
struct Front {
    /// So many digits stand before the mark, if that is certain. Zeros right after the mark count as less than none.
    count: Option<Int>,
    /// And at least so many.
    least_count: Int,
    first: Option<Int>,
}

impl From<Rc<Rat>> for Huge {
    fn from(rest: Rc<Rat>) -> Huge {
        Huge { terms: Vec::new(), rest }
    }
}

impl From<Rat> for Huge {
    fn from(rest: Rat) -> Huge {
        Rc::new(rest).into()
    }
}

impl From<Int> for Huge {
    fn from(value: Int) -> Huge {
        Rat::from(value).into()
    }
}

impl Power {
    /// The base worked out, and the exponent, if both are short enough.
    fn in_hand(&self, fuel: &mut Fuel) -> Result<(Int, i64), Stop> {
        let exponent = self.exponent.to_int().and_then(Int::to_i64).ok_or(Stop::TooBig)?;
        let base = match &self.base {
            Base::Number(base) => copy(base, fuel)?,
            Base::Factorial(n) => Int::factorial(n.in_hand().ok_or(Stop::TooBig)?, fuel)?,
        };
        Ok((base, exponent))
    }
}

impl From<Term> for Huge {
    fn from(term: Term) -> Huge {
        Huge { terms: vec![term], rest: Rc::new(Int::ZERO.into()) }
    }
}

impl Huge {
    /// The value, if it is a fraction in hand.
    pub fn to_rat(&self) -> Option<&Rat> {
        self.as_shared().map(|value| &**value)
    }

    /// The same, to be shared.
    pub fn as_shared(&self) -> Option<&Rc<Rat>> {
        self.terms.is_empty().then_some(&self.rest)
    }

    /// The value, if it is a whole number in hand.
    pub fn to_int(&self) -> Option<&Int> {
        self.to_rat()?.to_int()
    }

    /// The size of a whole number that is short.
    fn in_hand(&self) -> Option<u64> {
        self.to_int()?.magnitude().to_u64()
    }

    fn is_zero(&self) -> bool {
        self.to_rat().is_some_and(Rat::is_zero)
    }

    /// The only term, if there is nothing else.
    fn single(&self) -> Option<&Term> {
        match self.terms.as_slice() {
            [term] if self.rest.is_zero() => Some(term),
            _ => None,
        }
    }

    /// Whether it is certain to be a whole number.
    pub fn is_whole(&self, fuel: &mut Fuel) -> Result<bool, Stop> {
        match self.to_rat() {
            Some(value) => Ok(value.to_int().is_some()),
            None => Ok(self.rem(&Int::ONE.into(), fuel)?.is_some_and(|rest| rest.is_zero())),
        }
    }

    pub fn neg(&self, fuel: &mut Fuel) -> Result<Huge, Stop> {
        let mut terms = Vec::with_capacity(self.terms.len());
        for term in &self.terms {
            terms.push(Term { factor: negative(&term.factor, fuel)?, product: term.product.clone() });
        }
        Ok(Huge { terms, rest: negative(&self.rest, fuel)? })
    }

    pub fn add(&self, other: &Huge, fuel: &mut Fuel) -> Result<Huge, Stop> {
        self.add_with(other, &mut Seen::new(), fuel)
    }

    fn add_with(&self, other: &Huge, seen: &mut Seen, fuel: &mut Fuel) -> Result<Huge, Stop> {
        let mut sum = Huge { terms: self.terms.clone(), rest: sum_of(&self.rest, &other.rest, fuel)? };
        let mut waiting = other.terms.clone();
        while let Some(mut term) = waiting.pop() {
            fuel.spend(CALL)?;
            let mut like = None;
            for (index, known) in sum.terms.iter().enumerate() {
                let most = length(&term.factor).saturating_add(length(&known.factor));
                if let Some(ratio) = ratio(&term.product, &known.product, most, seen, fuel)? {
                    like = Some((index, ratio));
                    break;
                }
            }
            let Some((index, ratio)) = like else {
                if sum.terms.len() >= MOST_TERMS {
                    return Err(Stop::TooBig);
                }
                sum.terms.push(term);
                continue;
            };
            let known = sum.terms.swap_remove(index);
            term.factor = sum_of(&known.factor, &product_of(&term.factor, &ratio, fuel)?, fuel)?;
            // What comes out may be like another term.
            let joined = Huge::times(term.factor, &known.product, fuel)?;
            sum.rest = sum_of(&sum.rest, &joined.rest, fuel)?;
            waiting.extend(joined.terms);
        }
        sum.written_out(fuel)
    }

    /// The same number, where a term beside a long fraction is written out if the two could be of the same size to the last digit.
    fn written_out(self, fuel: &mut Fuel) -> Result<Huge, Stop> {
        self.write_out(false, fuel)
    }

    /// The same number, in hand if it has no more than a million digits. Before that it is a sum of products still, for nothing that is left out of
    /// one by a small factor may come to stand beside the others as a long fraction.
    pub fn in_short(self, fuel: &mut Fuel) -> Result<Huge, Stop> {
        let is_short = self.is_written_with(MOST_BITS as u64 - 1, fuel)?;
        self.write_out(is_short, fuel)
    }

    fn write_out(mut self, all: bool, fuel: &mut Fuel) -> Result<Huge, Stop> {
        for term in mem::take(&mut self.terms) {
            if all || is_near(&self.rest, &term, fuel)? {
                self.rest = sum_of(&self.rest, &multiplied_out(term.factor, &term.product, fuel)?, fuel)?;
            } else {
                self.terms.push(term);
            }
        }
        Ok(self)
    }

    /// A fraction in hand. A long one that is made of a few small primes becomes a product like the others.
    pub fn from_hand(value: &Rc<Rat>, fuel: &mut Fuel) -> Result<Huge, Stop> {
        if length(value) > LONGEST_RATIO {
            match powers_with(few_primes, value, &Int::ONE.into(), fuel) {
                Err(Stop::TooBig) => {}
                powers => return Huge::product(sign(value.signum()), powers?, fuel),
            }
        }
        Ok(value.clone().into())
    }

    pub fn sub(&self, other: &Huge, fuel: &mut Fuel) -> Result<Huge, Stop> {
        self.add(&other.neg(fuel)?, fuel)
    }

    pub fn mul(&self, other: &Huge, fuel: &mut Fuel) -> Result<Huge, Stop> {
        let rest = |number: &Huge| Term { factor: number.rest.clone(), product: Rc::default() };
        let mut sum = Huge::from(Int::ZERO);
        for a in self.terms.iter().chain([&rest(self)]).filter(|term| !term.factor.is_zero()) {
            for b in other.terms.iter().chain([&rest(other)]).filter(|term| !term.factor.is_zero()) {
                let factor = product_of(&a.factor, &b.factor, fuel)?;
                let part = match (a.product.is_empty(), b.product.is_empty()) {
                    (true, _) => Huge::times(factor, &b.product, fuel)?,
                    (_, true) => Huge::times(factor, &a.product, fuel)?,
                    _ => {
                        let powers = joined(&a.product, &b.product, &mut Seen::new(), fuel)?;
                        let powers = divide_numbers(powers, 0, fuel)?;
                        let (factor, powers) = divide_factorials(factor, powers, 0, fuel)?;
                        Huge::product(factor, powers, fuel)?
                    }
                };
                sum = sum.add(&part, fuel)?;
            }
        }
        Ok(sum)
    }

    /// `self ÷ other`, for an `other` that is not zero.
    pub fn div(&self, other: &Huge, fuel: &mut Fuel) -> Result<Huge, Stop> {
        if self.sub(other, fuel)?.is_zero() {
            return Ok(Int::ONE.into());
        }
        self.mul(&other.pow(&Int::from_i64(-1).into(), fuel)?, fuel)
    }

    /// `(q, r)` with `self = q · other + r`, where `q` is the quotient of their largest terms if that is a long whole number. Else it is zero, and
    /// `r` the same number as `self` with the products of `other`. It is too much if one has no largest term.
    pub fn div_with_rest(&self, other: &Huge, fuel: &mut Fuel) -> Result<(Huge, Huge), Stop> {
        let quotient = self.largest(fuel)?.div(&other.largest(fuel)?, fuel)?;
        let part = other.mul(&quotient, fuel)?;
        let rest = self.sub(&part, fuel)?;
        if quotient.to_rat().is_none() && quotient.is_whole(fuel)? {
            return Ok((quotient, rest));
        }
        Ok((Int::ZERO.into(), part.add(&rest, fuel)?))
    }

    /// `self^exponent`, for a `self` that is not zero and an exponent that is a whole number.
    pub fn pow(&self, exponent: &Huge, fuel: &mut Fuel) -> Result<Huge, Stop> {
        if exponent.is_zero() {
            return Ok(Int::ONE.into());
        }
        if !exponent.is_whole(fuel)? {
            return Err(Stop::TooBig);
        }
        if let Some(base) = self.to_rat() {
            return power(base, exponent, fuel);
        }
        if let Some(term) = self.single() {
            let (factor, powers) = divide_factorials(one(), raised(&term.product, exponent, fuel)?, 0, fuel)?;
            return Huge::product(factor, powers, fuel)?.mul(&power(&term.factor, exponent, fuel)?, fuel);
        }
        match exponent.to_int().and_then(Int::to_i64) {
            Some(times @ 1..=LARGEST_POWER_OF_SUM) => {
                (1..times).try_fold(self.clone(), |power, _| power.mul(self, fuel))
            }
            _ => Err(Stop::TooBig),
        }
    }

    /// The real `index`-th root for an index from 1 up, if it is a number of this kind; none for a negative number and an even index.
    pub fn root(&self, index: &Int, fuel: &mut Fuel) -> Result<Option<Huge>, Stop> {
        let Some(k) = index.to_i64().and_then(|k| u32::try_from(k).ok()) else { return Ok(None) };
        let (factor, powers) = match self.single() {
            Some(term) => (&*term.factor, term.product.as_slice()),
            None => match self.to_rat() {
                Some(value) => (value, [].as_slice()),
                None => return Ok(None),
            },
        };
        let (Some((top, true)), Some((bottom, true))) = (factor.num().root(k, fuel)?, factor.den().root(k, fuel)?)
        else {
            return Ok(None);
        };
        let roots = raised(powers, &fraction(Int::ONE, index.clone(), fuel)?.into(), fuel)?;
        for power in &roots {
            if !power.exponent.is_whole(fuel)? {
                return Ok(None);
            }
        }
        let (factor, roots) = divide_factorials(fraction(top, bottom, fuel)?.into(), roots, 0, fuel)?;
        Huge::product(factor, roots, fuel).map(Some)
    }

    /// `self!`, for a whole number from zero up.
    pub fn factorial(&self, fuel: &mut Fuel) -> Result<Huge, Stop> {
        if let Some(n) = self.in_hand().filter(|n| *n <= MOST_FACTORIAL) {
            return Ok(Int::factorial(n, fuel)?.into());
        }
        if self.to_rat().is_none() && !self.is_long(fuel)? {
            return Err(Stop::TooBig);
        }
        let power = Power { base: Base::Factorial(self.clone()), exponent: Int::ONE.into() };
        Huge::product(one(), vec![power], fuel)
    }

    /// `factor · product`. A factor that has nothing in common with the bases leaves the product as it is, and shared.
    fn times(factor: Rc<Rat>, product: &Rc<Product>, fuel: &mut Fuel) -> Result<Huge, Stop> {
        let (left, powers) = gather(factor.clone(), &Int::ONE.into(), product.to_vec(), fuel)?;
        if !Rc::ptr_eq(&left, &factor) {
            return Huge::product(left, powers, fuel);
        }
        Huge::term(factor, product.clone(), fuel)
    }

    /// The same, where the factor has nothing in common with the bases.
    fn term(factor: Rc<Rat>, product: Rc<Product>, fuel: &mut Fuel) -> Result<Huge, Stop> {
        if factor.is_zero() || product.is_empty() {
            return Ok(factor.into());
        }
        Huge::from(Term { factor, product }).written_out(fuel)
    }

    /// `factor · Π powers`, where the bases are all different. Whoever multiplies products or changes their exponents divides the factorials first:
    /// two of them can be close and stay undivided only while an exponent is too long for a machine word.
    fn product(factor: Rc<Rat>, powers: Vec<Power>, fuel: &mut Fuel) -> Result<Huge, Stop> {
        let (factor, powers) = gather(factor, &Int::ONE.into(), powers, fuel)?;
        if written_length(&powers, fuel)?.is_some_and(|bits| bits <= LONGEST_RATIO) {
            return Ok(multiplied_out(factor, &powers, fuel)?.into());
        }
        Huge::term(factor, Rc::new(powers), fuel)
    }

    /// Whether division gives the digits of the number sooner than logarithms do, for a number with so many digits before the mark.
    fn is_soon_written(&self, count: u32, fuel: &mut Fuel) -> Result<bool, Stop> {
        self.is_written_with((2 * MOST_BITS as u64).max(LONGEST_QUOTIENT * u64::from(count)), fuel)
    }

    /// Whether all products together have no more binary digits than this.
    pub fn is_written_with(&self, most: u64, fuel: &mut Fuel) -> Result<bool, Stop> {
        let mut left = most;
        for term in &self.terms {
            let Some(less) = written_length(&term.product, fuel)?.and_then(|bits| left.checked_sub(bits)) else {
                return Ok(false);
            };
            left = less;
        }
        Ok(true)
    }

    /// The number over one line, where every exponent is in hand.
    fn quotient(&self, fuel: &mut Fuel) -> Result<size::Quotient, Stop> {
        let (mut top, mut bottom) = (copy(self.rest.num(), fuel)?, copy(self.rest.den(), fuel)?);
        for Term { factor, product } in &self.terms {
            let (mut above, mut below) = (copy(factor.num(), fuel)?, copy(factor.den(), fuel)?);
            for power in product.iter() {
                let (base, exponent) = power.in_hand(fuel)?;
                let side = if exponent < 0 { &mut below } else { &mut above };
                *side = side.mul(&base.pow(exponent.unsigned_abs(), fuel)?, fuel)?;
            }
            top = top.mul(&below, fuel)?.add(&above.mul(&bottom, fuel)?);
            bottom = bottom.mul(&below, fuel)?;
        }
        Ok(size::Quotient { top, bottom })
    }

    /// Whether it is certain to have more digits than can be written.
    fn is_long(&self, fuel: &mut Fuel) -> Result<bool, Stop> {
        let written = power(&Int::from_i64(10).into(), &Int::from_i64(MOST_DIGITS.into()).into(), fuel)?;
        Ok(self.sub(&written, fuel)?.sign(fuel)? == Some(Ordering::Greater))
    }

    /// The digits, all of them or those at both ends. It is too much if nothing certain can be said.
    pub fn answer(&self, fuel: &mut Fuel) -> Result<Answer, Stop> {
        if let Some(value) = self.as_shared()
            && (value.to_int().is_none() || (value.num().bits() as i64) < MOST_BITS)
        {
            return Ok(Answer::Fraction(value.clone()));
        }
        let negative = match self.sign(fuel)? {
            Some(Ordering::Equal) => return Ok(Answer::Fraction(Rc::new(Int::ZERO.into()))),
            Some(sign) => sign == Ordering::Less,
            None => return Err(Stop::TooBig),
        };
        let number = if negative { self.neg(fuel)? } else { self.clone() };
        let (count, first) = match number.front(fuel)? {
            Some(front) if front.least_count <= Int::from_i64(MOST_DIGITS.into()) => {
                return number.digits(negative, &front.least_count, fuel).map(Answer::Number);
            }
            Some(front) => (front.count, front.first),
            None if number.is_long(fuel)? => (None, None),
            None => return Err(Stop::TooBig),
        };
        let end = Int::from_i64(10).pow(END.into(), fuel)?;
        let last = match number.rem(&end.into(), fuel)?.as_ref().and_then(Rat::to_int) {
            Some(last) => last.to_decimal(fuel)?,
            None => return Err(Stop::TooBig),
        };
        let mut text = |number: Option<Int>| number.map(|number| number.to_decimal(fuel)).transpose();
        let (count, first) = (text(count)?, text(first)?);
        Ok(Answer::Long(Long { negative, count, first, last: "0".repeat(END as usize - last.len()) + &last }))
    }

    /// The first digits of a number above zero, and how many there are.
    fn front(&self, fuel: &mut Fuel) -> Result<Option<Front>, Stop> {
        let mut ends = None;
        for digits in [2 * END, 10 * END] {
            let Some(range) = self.range(digits, fuel)? else { return Ok(None) };
            ends = range.front(END, fuel)?;
            if ends.as_ref().is_some_and(|[low, high, _]| low == high) {
                break;
            }
        }
        let Some([mut low, mut high, tens]) = ends else { return Ok(None) };
        // Beside a round number the ends of a range differ however short it is.
        if high.sub(&Int::ONE) == low {
            let mut part = fuel.part(MOST_FOR_SIDE);
            let given = part.left();
            let side = self.side_of(&high, &tens, &mut part);
            fuel.spend(given - part.left())?;
            match side {
                Ok(Some(Ordering::Less)) => high = low.clone(),
                Ok(Some(_)) => low = high.clone(),
                _ => {}
            }
        }
        let mut count = |end: &Int| Ok(Int::from_i64(size::length(end, fuel)?).add(&tens));
        let (least_count, most_count) = (count(&low)?, count(&high)?);
        // One digit more than wanted is the last zero of a power of ten.
        let more = least_count.sub(&tens).sub(&Int::from_i64(END.into()));
        let first =
            if low == high && more.signum() >= 0 { Some(size::without_digits(&low, &more, fuel)?.0) } else { None };
        Ok(Some(Front { count: (least_count == most_count).then_some(most_count), least_count, first }))
    }

    /// Where the number lies beside `round · 10^tens`.
    fn side_of(&self, round: &Int, tens: &Int, fuel: &mut Fuel) -> Result<Option<Ordering>, Stop> {
        let round = power(&Int::from_i64(10).into(), &tens.clone().into(), fuel)?.mul(&round.clone().into(), fuel)?;
        self.sub(&round, fuel)?.sign(fuel)
    }

    /// For a number above zero with so many digits before the mark, or one more. Zeros right after the mark count as less than none.
    fn digits(&self, negative: bool, count: &Int, fuel: &mut Fuel) -> Result<Shown, Stop> {
        let count = count.to_i64().ok_or(Stop::TooBig)?;
        let tens = if count < 1 { count.abs_diff(1) as i64 } else { 0 };
        if tens > LARGEST_EXPONENT {
            return Err(Stop::TooBig);
        }
        let by = power(&Int::from_i64(10).into(), &Int::from_i64(tens).into(), fuel)?;
        let (number, count) = (self.mul(&by, fuel)?, count.max(1) as u32);
        let number: Box<dyn Cut> = if self.is_soon_written(count, fuel)? || self.is_whole(fuel)? {
            Box::new(number.quotient(fuel)?)
        } else {
            Box::new(size::Digits { number, count })
        };
        Ok(Shown::cut(negative, number, tens, None))
    }
}

/// `base^exponent` for a `base` that is not zero and a whole exponent that is not zero.
fn power(base: &Rat, exponent: &Huge, fuel: &mut Fuel) -> Result<Huge, Stop> {
    // A number in hand is in hand upside down too, however long it is.
    if let Some(sign) = exponent.to_int().filter(|exponent| exponent.bits() == 1).and_then(Int::to_i64) {
        return Ok(base.pow(sign, fuel)?.ok_or(Stop::TooBig)?.into());
    }
    let powers = powers_of(base, exponent, fuel)?;
    let is_odd = base.signum() < 0 && {
        let rest = exponent.rem(&Int::from_i64(2).into(), fuel)?.ok_or(Stop::TooBig)?;
        !rest.is_zero()
    };
    Huge::product(sign(if is_odd { -1 } else { 1 }), powers, fuel)
}

/// The size of `base^exponent` as a product of powers.
fn powers_of(base: &Rat, exponent: &Huge, fuel: &mut Fuel) -> Result<Vec<Power>, Stop> {
    powers_with(factor, base, exponent, fuel)
}

/// Takes a number apart.
type Factor = fn(&Nat, &mut Fuel) -> Result<Vec<(Int, u64)>, Stop>;

fn powers_with(factor: Factor, base: &Rat, exponent: &Huge, fuel: &mut Fuel) -> Result<Vec<Power>, Stop> {
    let mut powers = Vec::new();
    for (part, sign) in [(base.num(), 1), (base.den(), -1)] {
        for (base, times) in factor(&part.magnitude(), fuel)? {
            let times = Int::from_i64(sign).mul(&Int::from_i64(times as i64), fuel)?;
            powers.push(Power { base: Base::Number(base.into()), exponent: exponent.mul(&times.into(), fuel)? });
        }
    }
    Ok(powers)
}

/// Whether a power of a fraction should be made here and not be worked out, because it may have more than a million digits.
pub fn is_long_power(base: &Rat, exponent: &Int, fuel: &mut Fuel) -> Result<bool, Stop> {
    let Some(times) = exponent.magnitude().to_u64() else { return Ok(true) };
    let mut bits = 0_u64;
    for part in [base.num(), base.den()].into_iter().filter(|part| part.bits() > 1) {
        bits = bits.saturating_add(part.bits_of_power(times, fuel)?);
    }
    Ok(bits >= MOST_BITS as u64)
}

/// `n` without all factors `base`, and how many there were; nothing if there were none. `n` is not zero and `base` at least 2.
fn divide_out(n: &Int, base: &Int, fuel: &mut Fuel) -> Result<Option<(Int, i64)>, Stop> {
    let Some(mut n) = quotient(n, base, fuel)? else { return Ok(None) };
    let mut times = 1;
    let mut powers = vec![base.clone()];
    // By larger and larger powers, and then by smaller and smaller ones: each of those fits once at most.
    while let Some(power) = powers.last()
        && let Some(quotient) = quotient(&n, power, fuel)?
    {
        n = quotient;
        times += 1 << (powers.len() - 1);
        powers.push(power.mul(power, fuel)?);
    }
    while let Some(power) = powers.pop() {
        if let Some(quotient) = quotient(&n, &power, fuel)? {
            n = quotient;
            times += 1 << powers.len();
        }
    }
    Ok(Some((n, times)))
}

/// `a ÷ b` if that is a whole number.
fn quotient(a: &Int, b: &Int, fuel: &mut Fuel) -> Result<Option<Int>, Stop> {
    Ok(a.div_rem(b, fuel)?.filter(|(_, rest)| rest.is_zero()).map(|(quotient, _)| quotient))
}

fn one() -> Rc<Rat> {
    sign(1)
}

/// 1 or −1 as a factor.
fn sign(value: i32) -> Rc<Rat> {
    Rc::new(Int::from_i64(value.into()).into())
}

/// The copy is paid for like that of a [`negative`] number.
fn copy(value: &Int, fuel: &mut Fuel) -> Result<Int, Stop> {
    fuel.spend(1 + value.bits() / 32)?;
    Ok(value.clone())
}

/// `−value`. The copy is paid for by its length, and before it is made: long ones are seen by whoever looks at the memory.
fn negative(value: &Rc<Rat>, fuel: &mut Fuel) -> Result<Rc<Rat>, Stop> {
    if value.is_zero() {
        return Ok(value.clone());
    }
    fuel.spend(1 + (value.num().bits() + value.den().bits()) / 32)?;
    Ok(value.neg().into())
}

/// `a + b`, which is one of them if the other is zero.
fn sum_of(a: &Rc<Rat>, b: &Rc<Rat>, fuel: &mut Fuel) -> Result<Rc<Rat>, Stop> {
    match (a.is_zero(), b.is_zero()) {
        (true, _) => Ok(b.clone()),
        (_, true) => Ok(a.clone()),
        _ => Ok(a.add(b, fuel)?.into()),
    }
}

/// `a · b`, which is one of them if the other is 1.
fn product_of(a: &Rc<Rat>, b: &Rc<Rat>, fuel: &mut Fuel) -> Result<Rc<Rat>, Stop> {
    let is_one = |value: &Rat| value.to_int() == Some(&Int::ONE);
    match (is_one(a), is_one(b)) {
        (true, _) => Ok(b.clone()),
        (_, true) => Ok(a.clone()),
        _ => Ok(a.mul(b, fuel)?.into()),
    }
}

/// `top ÷ bottom` for a `bottom` that is not zero.
fn fraction(top: Int, bottom: Int, fuel: &mut Fuel) -> Result<Rat, Stop> {
    Rat::new(top, bottom, fuel)?.ok_or(Stop::TooBig)
}

/// The product of two products.
fn joined(a: &[Power], b: &[Power], seen: &mut Seen, fuel: &mut Fuel) -> Result<Vec<Power>, Stop> {
    let mut powers = a.to_vec();
    fuel.spend(CALL * (a.len() + b.len()) as u64)?;
    for power in b {
        let mut is_new = true;
        // Those of `b` are all different, so only the ones of `a` can be the same.
        for known in powers.iter_mut().take(a.len()) {
            if is_same_base(&known.base, &power.base, seen, fuel)? {
                known.exponent = known.exponent.add_with(&power.exponent, seen, fuel)?;
                is_new = false;
                break;
            }
        }
        if is_new {
            powers.push(power.clone());
        }
    }
    powers.retain(|power| !power.exponent.is_zero());
    Ok(powers)
}

/// A product to some power.
fn raised(powers: &[Power], exponent: &Huge, fuel: &mut Fuel) -> Result<Vec<Power>, Stop> {
    let mut raised = Vec::with_capacity(powers.len());
    for power in powers {
        raised.push(Power { base: power.base.clone(), exponent: power.exponent.mul(exponent, fuel)? });
    }
    Ok(raised)
}

/// The quotient of two products.
fn divided(a: &[Power], b: &[Power], seen: &mut Seen, fuel: &mut Fuel) -> Result<Vec<Power>, Stop> {
    joined(a, &raised(b, &Int::from_i64(-1).into(), fuel)?, seen, fuel)
}

/// Products that were divided by each other before. Every base of a tower asks for the same ones on the next storey.
type Seen = Vec<(Rc<Product>, Rc<Product>, u64, Option<Rc<Rat>>)>;

/// `a ÷ b`, if that is a short fraction for two terms whose factors have `beside` binary digits. `P` and `2P` look different when there is a 2
/// in the product.
fn ratio(
    a: &Rc<Product>,
    b: &Rc<Product>,
    beside: u64,
    seen: &mut Seen,
    fuel: &mut Fuel,
) -> Result<Option<Rc<Rat>>, Stop> {
    fuel.spend(CALL + seen.len() as u64)?;
    if Rc::ptr_eq(a, b) {
        return Ok(Some(one()));
    }
    let most = LONGEST_RATIO.max(beside.saturating_mul(2));
    if let Some((.., ratio)) = seen.iter().find(|(x, y, z, _)| Rc::ptr_eq(x, a) && Rc::ptr_eq(y, b) && *z == most) {
        return Ok(ratio.clone());
    }
    let (factor, powers) = divide_factorials(one(), divided(a, b, seen, fuel)?, most, fuel)?;
    let (factor, powers) = gather(factor, &Int::ONE.into(), powers, fuel)?;
    let powers = divide_numbers(powers, most, fuel)?;
    let is_short = written_length(&powers, fuel)?.is_some_and(|bits| bits.saturating_add(length(&factor)) <= most);
    let ratio = if is_short { Some(multiplied_out(factor, &powers, fuel)?) } else { None };
    seen.push((a.clone(), b.clone(), most, ratio.clone()));
    Ok(ratio)
}

fn is_same_base(a: &Base, b: &Base, seen: &mut Seen, fuel: &mut Fuel) -> Result<bool, Stop> {
    fuel.spend(1)?;
    match (a, b) {
        (Base::Number(a), Base::Number(b)) => {
            if Rc::ptr_eq(a, b) || a.bits() != b.bits() {
                return Ok(Rc::ptr_eq(a, b));
            }
            // They may be alike up to the last digit that is compared.
            fuel.spend(a.bits() / 32)?;
            Ok(a == b)
        }
        (Base::Factorial(a), Base::Factorial(b)) => Ok(a.add_with(&b.neg(fuel)?, seen, fuel)?.is_zero()),
        _ => Ok(false),
    }
}

/// Moves what the factor shares with a base into the exponent: `2 · 2^x` and `2^(x + 1)` are to look alike. A factor that shares nothing stays the
/// same one.
fn gather(
    factor: Rc<Rat>,
    exponent: &Huge,
    mut powers: Vec<Power>,
    fuel: &mut Fuel,
) -> Result<(Rc<Rat>, Vec<Power>), Stop> {
    if factor.is_zero() || factor.num().bits() == 1 && factor.den() == &Int::ONE {
        return Ok((factor, powers));
    }
    let (mut top, mut bottom) = (None, None);
    for power in &mut powers {
        let Base::Number(base) = &power.base else { continue };
        for (part, whole, sign) in [(&mut top, factor.num(), 1), (&mut bottom, factor.den(), -1)] {
            if let Some((less, times)) = divide_out(part.as_ref().unwrap_or(whole), base, fuel)? {
                *part = Some(less);
                let times = exponent.mul(&Int::from_i64(sign * times).into(), fuel)?;
                power.exponent = power.exponent.add(&times, fuel)?;
            }
        }
    }
    powers.retain(|power| !power.exponent.is_zero());
    if top.is_none() && bottom.is_none() {
        return Ok((factor, powers));
    }
    let left = |part: Option<Int>, whole: &Int| part.unwrap_or_else(|| whole.clone());
    Ok((fraction(left(top, factor.num()), left(bottom, factor.den()), fuel)?.into(), powers))
}

/// Puts as many as have had their turn behind the others.
fn turned(powers: &mut Vec<Power>, turn: usize) {
    let mut waiting = powers.split_off(turn);
    waiting.append(powers);
    *powers = waiting;
}

/// Nobody finds the primes of a long number in hand, or of 10007 · 10009. If it is a multiple of another one, both are written as powers of that
/// one. A factorial beside long numbers is taken in hand for this, if it is no longer than three times all of them: a part of it is in the powers
/// of short primes. So is one that is about as long as all the rest, if the quotient may have as many as `most` binary digits.
fn divide_numbers(mut powers: Vec<Power>, most: u64, fuel: &mut Fuel) -> Result<Vec<Power>, Stop> {
    let long = |power: &Power| if let Base::Number(base) = &power.base { base.bits() } else { 0 };
    let length: u64 = powers.iter().map(long).sum();
    let written = written_length(&powers, fuel)?.unwrap_or(0);
    // Each has its turn until none of them changes any more. One that stays as it is also stays where it is: for a long product, moving all the
    // others up every time would be most of the work.
    let (mut turn, mut unchanged) = (0, 0);
    while unchanged < powers.len()
        && let Some(power) = powers.get(turn)
    {
        let whole = match &power.base {
            Base::Number(base) if !is_surely_prime(base) => Some(copy(base, fuel)?),
            Base::Factorial(n) => match n.in_hand() {
                Some(n) => {
                    // With an exponent too long for this there is no length, and nothing speaks against trying.
                    let own = written_length(slice::from_ref(power), fuel)?.unwrap_or(0);
                    let others = powers.len() as u64 - 1;
                    let is_balanced = most > 0 && written.saturating_sub(own).abs_diff(own) <= most + 2 * others;
                    let bits = Int::bits_of_factorial(n);
                    if length > LONGEST_RATIO && bits <= 3 * length || is_balanced && bits <= LONGEST_FACTORIAL {
                        Some(Int::factorial(n, fuel)?)
                    } else {
                        None
                    }
                }
                _ => None,
            },
            _ => None,
        };
        let Some(whole) = whole else {
            turn += 1;
            unchanged += 1;
            continue;
        };
        turned(&mut powers, mem::take(&mut turn));
        let power = powers.remove(0);
        let whole = Rc::new(whole.into());
        let mut less = Rc::clone(&whole);
        if let Base::Number(_) = power.base {
            (less, powers) = gather(less, &power.exponent, powers, fuel)?;
            if Rc::ptr_eq(&less, &whole) {
                powers.push(power);
                unchanged += 1;
                continue;
            }
        }
        powers = joined(&powers, &powers_of(&less, &power.exponent, fuel)?, &mut Seen::new(), fuel)?;
        unchanged = 0;
    }
    turned(&mut powers, turn);
    Ok(powers)
}

/// `a! ÷ b!` is a short product if `a` and `b` are close to each other. It may always have as many as `most` binary digits.
fn divide_factorials(
    mut factor: Rc<Rat>,
    mut powers: Vec<Power>,
    most: u64,
    fuel: &mut Fuel,
) -> Result<(Rc<Rat>, Vec<Power>), Stop> {
    // In order of size. If two that can be divided are close, so are two of them that have no other in between.
    let mut waiting: Vec<(&Int, usize, i64)> = Vec::new();
    let mut known: Vec<(&Int, usize, i64)> = Vec::new();
    for (index, power) in powers.iter().enumerate() {
        if let (Base::Factorial(n), Some(times)) = (&power.base, power.exponent.to_int().and_then(Int::to_i64))
            && let Some(n) = n.to_int()
        {
            known.push((n, index, times));
        }
    }
    // Only one above the line and one below it can be divided.
    if [1, -1].iter().any(|side| known.iter().all(|(.., times)| times.signum() == *side)) {
        return Ok((factor, powers));
    }
    // Each is compared with a few others for every doubling of their number, and all its digits may be the same as theirs.
    let length: u64 = known.iter().map(|(n, ..)| CALL + n.bits() / 32).sum();
    fuel.spend(length * u64::from(known.len().bit_width() + 2))?;
    let (mut changed, mut new) = (Vec::new(), Vec::new());
    // The other sorts of the library weigh six times as much.
    for (n, index, mut times) in BinaryHeap::from(known).into_sorted_vec() {
        while let Some((m, below, others)) = waiting.pop() {
            let largest = LARGEST_GAP.max(most / n.bits().max(1));
            let gap = n.sub(m).to_i64().and_then(|gap| u64::try_from(gap).ok()).filter(|gap| *gap <= largest);
            let (Some(gap), true) = (gap, times != 0 && (times > 0) != (others > 0)) else {
                waiting.push((m, below, others));
                break;
            };
            let mut between = Int::ONE;
            for step in 1..=gap {
                fuel.spend(CALL)?;
                between = between.mul(&m.add(&Int::from_i64(step as i64)), fuel)?;
            }
            let shared = times.unsigned_abs().min(others.unsigned_abs()).min(i64::MAX as u64) as i64 * times.signum();
            let (quotient, exponent) = (Rat::from(between), Int::from_i64(shared));
            // Of long powers of factorials even the quotient can be too long to be written out.
            if is_long_power(&quotient, &exponent, fuel)? {
                new.push(powers_of(&quotient, &exponent.into(), fuel)?);
            } else {
                factor = product_of(&factor, &quotient.pow(shared, fuel)?.ok_or(Stop::TooBig)?.into(), fuel)?;
            }
            times -= shared;
            changed.push((below, others + shared));
            changed.push((index, times));
            if others + shared != 0 {
                waiting.push((m, below, others + shared));
                break;
            }
        }
        if times != 0 {
            waiting.push((n, index, times));
        }
    }
    for (index, exponent) in changed {
        if let Some(power) = powers.get_mut(index) {
            power.exponent = Int::from_i64(exponent).into();
        }
    }
    powers.retain(|power| !power.exponent.is_zero());
    let powers = new.iter().try_fold(powers, |powers, new| joined(&powers, new, &mut Seen::new(), fuel))?;
    Ok((factor, powers))
}

/// Whether a term could be the same number as a fraction, but for the sign: then what is above and below the line in its product is no longer than
/// what is there in the fraction divided by its factor. That is asked beside long numbers only.
fn is_near(rest: &Rat, Term { factor, product }: &Term, fuel: &mut Fuel) -> Result<bool, Stop> {
    if length(rest).saturating_add(length(factor)) <= LONGEST_RATIO {
        return Ok(false);
    }
    let sides = [(rest.num(), factor.den()), (rest.den(), factor.num())];
    let mut left = sides.map(|(a, b)| a.bits().saturating_add(b.bits()).saturating_add(LONGEST_RATIO));
    for power in &**product {
        let side = &mut left[usize::from(power.exponent.to_int().is_some_and(|times| times.signum() < 0))];
        let bits = written_length(slice::from_ref(power), fuel)?;
        let Some(less) = bits.and_then(|bits| side.checked_sub(bits)) else { return Ok(false) };
        *side = less;
    }
    Ok(true)
}

/// No less than the binary digits of the product, above and below the line together, if every exponent is a short number.
fn written_length(powers: &[Power], fuel: &mut Fuel) -> Result<Option<u64>, Stop> {
    let mut bits = 0_u64;
    for power in powers {
        let Some(times) = power.exponent.in_hand() else { return Ok(None) };
        let more = match &power.base {
            Base::Number(base) => base.bits_of_power(times, fuel)?,
            Base::Factorial(n) => {
                let Some(n) = n.in_hand() else { return Ok(None) };
                fuel.spend(CALL)?;
                Int::bits_of_factorial(n).saturating_mul(times)
            }
        };
        bits = bits.saturating_add(more);
    }
    Ok(Some(bits))
}

/// The binary digits above and below the line.
fn length(value: &Rat) -> u64 {
    value.num().bits().saturating_add(value.den().bits())
}

fn multiplied_out(factor: Rc<Rat>, powers: &[Power], fuel: &mut Fuel) -> Result<Rc<Rat>, Stop> {
    powers.iter().try_fold(factor, |product, power| {
        let (base, exponent) = power.in_hand(fuel)?;
        product_of(&product, &Rc::new(Rat::from(base).pow(exponent, fuel)?.ok_or(Stop::TooBig)?), fuel)
    })
}
