//! Between which bounds a number lies whose exponents are all in hand.
//!
//! Powers of ten are kept as they are, so `10^10^10 − 1` is known to be below the power and not only near it. Every other product goes by
//! its logarithm: `L = Σ x · ln b`, and with a whole `n` near `L ÷ ln 10` it is `e^(L − n · ln 10) · 10^n`.
//!
//! Where terms cancel each other, little is left of the digits that were worked out. What is said about a digit comes from [`Range::floors`]
//! alone, and it is certain only if both ends of the range say the same.
use super::{Base, Huge, Power};
use crate::show::{Cut, decimal, places_in_binary, power_of_ten, size};
use alloc::vec::Vec;
use core::cmp::Ordering;
use num::{CALL, Fuel, Int, Nat, Rat, Real, Stop};

/// Longer exponents, in binary digits, would need as many digits of every logarithm.
const LONGEST_EXPONENT: u64 = 1 << 12;

/// With so many digits it is looked at how much of the terms cancels.
const LOOKS: [u32; 4] = [40, 320, 2560, 20_480];

/// As often it is tried again with as many digits more as were missing.
const TRIES: u32 = 3;

/// Digits beyond those that are asked for.
const SPARE: u32 = 5;

/// All numbers from `low · 10^tens` to `high · 10^tens`.
#[derive(Clone)]
pub(super) struct Range {
    low: End,
    high: End,
    tens: Int,
}

#[derive(Clone)]
struct End {
    value: Int,
    /// Then the number is not the end itself.
    is_open: bool,
}

impl Huge {
    /// Bounds on one side of zero, or zero itself, that are no further apart than the last of so many digits, if that can be had: what cancels
    /// is made up for. None if there are no bounds, or none on one side.
    pub(super) fn range(&self, digits: u32, fuel: &mut Fuel) -> Result<Option<Range>, Stop> {
        let mut known = None;
        for look in LOOKS.into_iter().chain([digits, digits.saturating_mul(8)]) {
            let Some(range) = self.bounds(look, fuel)? else { return Ok(None) };
            let kept = range.kept();
            if range.sign().is_some() {
                known = Some(range);
            }
            if kept > 0 {
                return match i64::from(digits) - kept {
                    ..=0 => Ok(known),
                    missing => self.with_digits(look, missing, digits, fuel),
                };
            }
        }
        Ok(known)
    }

    /// Bounds with more digits than `look`, of which so many are `missing`.
    fn with_digits(
        &self,
        mut look: u32,
        mut missing: i64,
        digits: u32,
        fuel: &mut Fuel,
    ) -> Result<Option<Range>, Stop> {
        let mut range = None;
        for _ in 0..TRIES {
            look = u32::try_from(i64::from(look) + missing + i64::from(SPARE)).map_err(|_| Stop::TooBig)?;
            let next = self.bounds(look, fuel)?.ok_or(Stop::TooBig)?;
            missing = i64::from(digits) - next.kept();
            range = Some(next);
            if missing <= 0 {
                break;
            }
        }
        Ok(range.filter(|range| range.sign().is_some()))
    }

    fn bounds(&self, digits: u32, fuel: &mut Fuel) -> Result<Option<Range>, Stop> {
        let mut sum = Range::of(&self.rest, digits, fuel)?;
        for term in &self.terms {
            let Some(product) = range_of_product(&term.product, digits, fuel)? else { return Ok(None) };
            let size = product.mul(&Range::of(&term.factor.abs(), digits, fuel)?, digits, fuel)?;
            sum = sum.add(&if term.factor.signum() < 0 { size.neg() } else { size }, digits, fuel)?;
        }
        Ok(Some(sum))
    }
}

impl Range {
    fn of(value: &Rat, digits: u32, fuel: &mut Fuel) -> Result<Range, Stop> {
        let (top, bottom) = (value.num(), value.den());
        let places = i64::from(digits) + 1 - decimal(top.bits() as i64 - bottom.bits() as i64);
        let is_short = value.to_int().is_some() && places >= 0;
        if is_short || value.is_zero() {
            let end = End { value: top.clone(), is_open: false };
            return Ok(Range { low: end.clone(), high: end, tens: Int::ZERO });
        }
        let power = power_of_ten(places.unsigned_abs(), fuel)?;
        let (top, bottom) = if places >= 0 {
            (top.mul(&power, fuel)?, bottom.clone())
        } else {
            (top.clone(), bottom.mul(&power, fuel)?)
        };
        let (low, rest) = top.div_rem_floor(&bottom, fuel)?.ok_or(Stop::TooBig)?;
        let is_open = !rest.is_zero();
        let high = if is_open { low.add(&Int::ONE) } else { low.clone() };
        Ok(Range { low: End { value: low, is_open }, high: End { value: high, is_open }, tens: Int::from_i64(-places) })
    }

    /// None if the numbers are on both sides of zero, or one of them is zero and not all.
    pub fn sign(&self) -> Option<Ordering> {
        match (self.low.value.signum(), self.high.value.signum()) {
            (0, 0) => Some(Ordering::Equal),
            (1, _) => Some(Ordering::Greater),
            (_, -1) => Some(Ordering::Less),
            (0, _) if self.low.is_open => Some(Ordering::Greater),
            (_, 0) if self.high.is_open => Some(Ordering::Less),
            _ => None,
        }
    }

    /// Whether it is one number and not a stretch of them.
    fn is_exact(&self) -> bool {
        self.low.value == self.high.value && !self.low.is_open && !self.high.is_open
    }

    /// So many digits are known at the front: every number in the range is more than 10^this times as large as the distance between its ends.
    fn kept(&self) -> i64 {
        if self.is_exact() {
            return i64::MAX;
        }
        if self.low.value.signum() != self.high.value.signum() {
            return 0;
        }
        let least = self.low.value.bits().min(self.high.value.bits());
        let distance = self.high.value.sub(&self.low.value).bits();
        (decimal(least as i64 - 1) - decimal(distance as i64) - 1).max(0)
    }

    fn neg(self) -> Range {
        let neg = |end: End| End { value: end.value.neg(), is_open: end.is_open };
        Range { low: neg(self.high), high: neg(self.low), tens: self.tens }
    }

    /// For numbers above zero.
    fn mul(&self, other: &Range, digits: u32, fuel: &mut Fuel) -> Result<Range, Stop> {
        let mut mul = |a: &End, b: &End| -> Result<End, Stop> {
            Ok(End { value: a.value.mul(&b.value, fuel)?, is_open: a.is_open || b.is_open })
        };
        let (low, high) = (mul(&self.low, &other.low)?, mul(&self.high, &other.high)?);
        let product = Range { low, high, tens: self.tens.add(&other.tens) };
        let too_many = decimal(product.high.value.bits() as i64) - i64::from(digits + SPARE);
        if too_many <= 0 {
            return Ok(product);
        }
        let tens = product.tens.add(&Int::from_i64(too_many));
        product.counted_in(&tens, fuel)
    }

    fn add(self, other: &Range, digits: u32, fuel: &mut Fuel) -> Result<Range, Stop> {
        if self.sign() == Some(Ordering::Equal) {
            return Ok(other.clone());
        }
        if other.sign() == Some(Ordering::Equal) {
            return Ok(self);
        }
        let (a, b) = (self.with_digits(digits, fuel)?, other.clone().with_digits(digits, fuel)?);
        let tens = a.tens.clone().max(b.tens.clone());
        let (a, b) = (a.counted_in(&tens, fuel)?, b.counted_in(&tens, fuel)?);
        let add = |a: End, b: End| End { value: a.value.add(&b.value), is_open: a.is_open || b.is_open };
        Ok(Range { low: add(a.low, b.low), high: add(a.high, b.high), tens })
    }

    /// Counted in a smaller unit if it has fewer digits.
    fn with_digits(mut self, digits: u32, fuel: &mut Fuel) -> Result<Range, Stop> {
        let longest = self.low.value.bits().max(self.high.value.bits());
        let missing = i64::from(digits) - decimal(longest as i64);
        if missing > 0 {
            let power = power_of_ten(missing.unsigned_abs(), fuel)?;
            for end in [&mut self.low, &mut self.high] {
                end.value = end.value.mul(&power, fuel)?;
            }
            self.tens = self.tens.sub(&Int::from_i64(missing));
        }
        Ok(self)
    }

    /// Counted in units of 10^tens, which is not smaller than the present one. The ends move outwards to the next whole unit.
    fn counted_in(self, tens: &Int, fuel: &mut Fuel) -> Result<Range, Stop> {
        let by = tens.sub(&self.tens);
        let (low, is_below) = without_digits(&self.low.value, &by, fuel)?;
        let (high, is_above) = without_digits(&self.high.value, &by, fuel)?;
        Ok(Range {
            low: End { value: low, is_open: self.low.is_open || is_below },
            high: End {
                value: if is_above { high.add(&Int::ONE) } else { high },
                is_open: self.high.is_open || is_above,
            },
            tens: tens.clone(),
        })
    }

    /// `⌊x ÷ 10^place⌋` for the lowest and for the highest number in the range, and whether nothing is left over of either.
    ///
    /// This is where digits come from. None if the place is below the units in which the ends are counted: nothing is known about it then,
    /// except of a number that is exact.
    fn floors(&self, place: &Int, fuel: &mut Fuel) -> Result<Option<(Int, Int, bool)>, Stop> {
        let by = place.sub(&self.tens);
        if by.signum() < 0 {
            if !self.is_exact() {
                return Ok(None);
            }
            let by = by.magnitude().to_u64().ok_or(Stop::TooBig)?;
            let all = self.low.value.mul(&power_of_ten(by, fuel)?, fuel)?;
            return Ok(Some((all.clone(), all, true)));
        }
        let (low, has_rest) = without_digits(&self.low.value, &by, fuel)?;
        let (high, _) = without_digits(&self.highest(), &by, fuel)?;
        Ok(Some((low, high, self.is_exact() && !has_rest)))
    }

    /// The highest whole number of units that is not above every number in the range.
    fn highest(&self) -> Int {
        if self.high.is_open { self.high.value.sub(&Int::ONE) } else { self.high.value.clone() }
    }

    /// The lowest and the highest number above zero, cut behind the first `wanted` digits, and in units of which power of ten. None if the range
    /// reaches down to zero.
    pub fn front(&self, wanted: u32, fuel: &mut Fuel) -> Result<Option<[Int; 3]>, Stop> {
        if self.low.value.signum() <= 0 {
            return Ok(None);
        }
        let tens = Int::from_i64(length(&self.low.value, fuel)? - i64::from(wanted)).add(&self.tens);
        Ok(Some(match self.floors(&tens, fuel)? {
            Some((low, high, _)) => [low, high, tens],
            None => [self.low.value.clone(), self.highest(), self.tens.clone()],
        }))
    }
}

/// `⌊value ÷ 10^by⌋` for a `by` from zero up, and whether anything is left over.
pub(super) fn without_digits(value: &Int, by: &Int, fuel: &mut Fuel) -> Result<(Int, bool), Stop> {
    if by.is_zero() || value.is_zero() {
        return Ok((value.clone(), false));
    }
    let longest = decimal(value.bits() as i64) + 1;
    let Some(by) = by.to_i64().filter(|by| *by <= longest) else {
        return Ok((Int::from_i64(if value.signum() < 0 { -1 } else { 0 }), true));
    };
    let (quotient, rest) = value.div_rem_floor(&power_of_ten(by.unsigned_abs(), fuel)?, fuel)?.ok_or(Stop::TooBig)?;
    Ok((quotient, !rest.is_zero()))
}

/// The number of decimal digits of a whole number above zero.
pub(super) fn length(n: &Int, fuel: &mut Fuel) -> Result<i64, Stop> {
    let less = decimal(n.bits() as i64 - 1);
    let next = power_of_ten(less.unsigned_abs() + 1, fuel)?;
    Ok(if *n < next { less + 1 } else { less + 2 })
}

/// None if an exponent is not in hand, or too long.
fn range_of_product(product: &[Power], digits: u32, fuel: &mut Fuel) -> Result<Option<Range>, Stop> {
    let mut powers = Vec::with_capacity(product.len());
    for power in product {
        match power.exponent.to_int() {
            Some(exponent) if exponent.bits() <= LONGEST_EXPONENT => powers.push((&power.base, exponent.clone())),
            _ => return Ok(None),
        }
    }
    let tens = take_tens(&mut powers);
    // The mantissa is worked out to so many digits after the mark, decimal and binary.
    let places = digits + SPARE;
    let bits = places_in_binary(places) + 4;
    let mut whole = Int::ONE;
    let mut log: Option<Real> = None;
    for (base, exponent) in powers {
        fuel.spend(CALL)?;
        let ln = match base {
            Base::Number(base) => {
                if let Some(times) = exponent.to_i64().and_then(|times| u64::try_from(times).ok())
                    && base.bits().saturating_mul(times) <= bits
                {
                    whole = whole.mul(&base.pow(times, fuel)?, fuel)?;
                    continue;
                }
                Real::from_rat(Rat::from(Int::clone(base))).ln()
            }
            Base::Factorial(n) => {
                let Some(n) = n.to_int().filter(|n| n.bits() <= LONGEST_EXPONENT) else { return Ok(None) };
                Real::ln_factorial(n, fuel)?
            }
        };
        let part = ln.mul(&real(exponent));
        log = Some(log.map_or(part.clone(), |sum| sum.add(&part)));
    }
    let closed = |value| End { value, is_open: false };
    let exact = Range { low: closed(whole.clone()), high: closed(whole), tens };
    let Some(log) = log else { return Ok(Some(exact)) };
    let ln_ten = real(Int::from_i64(10)).ln();
    let n = log.mul(&ln_ten.inv()).approx(8, fuel)?.shr(8);
    let mantissa = log.add(&ln_ten.mul(&real(n.neg()))).exp().approx(bits as i64, fuel)?;
    let power = power_of_ten(places.into(), fuel)?;
    let low = mantissa.sub(&Int::ONE).mul(&power, fuel)?.shr(bits);
    let high = mantissa.add(&Int::ONE).mul(&power, fuel)?.shr(bits).add(&Int::ONE);
    let mantissa = Range { low: closed(low), high: closed(high), tens: n.sub(&Int::from_i64(places.into())) };
    exact.mul(&mantissa, digits, fuel).map(Some)
}

/// Takes as many powers of ten as there are of 2 and of 5, so that no more than one of these two is left, with an exponent above zero.
fn take_tens(powers: &mut Vec<(&Base, Int)>) -> Int {
    let mut tens: Vec<&mut Int> = powers
        .iter_mut()
        .filter(|(base, _)| matches!(base, Base::Number(base) if matches!(base.to_i64(), Some(2 | 5))))
        .map(|(_, exponent)| exponent)
        .collect();
    let [twos, fives] = tens.as_mut_slice() else { return Int::ZERO };
    let both = (**twos).clone().min((**fives).clone());
    **twos = twos.sub(&both);
    **fives = fives.sub(&both);
    powers.retain(|(_, exponent)| !exponent.is_zero());
    both
}

pub(super) fn real(value: Int) -> Real {
    Real::from_rat(Rat::from(value))
}

/// A number from zero up as one long number over another. What they have in common stays: to find it takes far longer than to divide.
pub(super) struct Quotient {
    pub top: Int,
    /// Above zero.
    pub bottom: Int,
}

impl Cut for Quotient {
    fn cut(&self, places: u32, fuel: &mut Fuel) -> Result<(Nat, bool), Stop> {
        let raised = self.top.mul(&power_of_ten(places.into(), fuel)?, fuel)?;
        let (units, rest) = raised.div_rem(&self.bottom, fuel)?.ok_or(Stop::TooBig)?;
        Ok((size(&units)?, rest.is_zero()))
    }
}

/// A number from 1 up, or below 1 if so many zeros follow the mark, that is cut anywhere by its bounds.
pub(super) struct Digits {
    pub number: Huge,
    /// Of the digits before the mark.
    pub count: u32,
}

impl Cut for Digits {
    fn cut(&self, places: u32, fuel: &mut Fuel) -> Result<(Nat, bool), Stop> {
        let mut beside = None;
        for spare in [10, 100] {
            let range = self.number.range(self.count + places + spare, fuel)?.ok_or(Stop::TooBig)?;
            let Some((low, high, is_all)) = range.floors(&Int::from_i64(-i64::from(places)), fuel)? else { continue };
            if low == high {
                return Ok((size(&low)?, is_all));
            }
            // Between the two there is one round number, and it is on one side of that, or this one.
            beside = Some(high).filter(|high| high.sub(&Int::ONE) == low);
        }
        let round = beside.ok_or(Stop::TooBig)?;
        let units = self.number.mul(&power_of_ten(places.into(), fuel)?.into(), fuel)?;
        match units.sub(&round.clone().into(), fuel)?.sign(fuel)? {
            Some(Ordering::Less) => Ok((size(&round.sub(&Int::ONE))?, false)),
            Some(sign) => Ok((size(&round)?, sign == Ordering::Equal)),
            None => Err(Stop::TooBig),
        }
    }
}
