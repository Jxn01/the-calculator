//! Products of forms, multiplied out as long as that stays short.
use super::power::short_power;
use super::{Base, Canon, Power, Term, collect, least_multiple, limit, negative, one, ratio, sorted};
use crate::{Fuel, Int, Rat, Stop};
use alloc::rc::Rc;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;

/// A product is multiplied out up to this many terms, worked out from at most so many pairs of them for each.
pub(super) const MOST_TERMS: usize = limit(64, option_env!("CALC_MOST_TERMS_OF_PRODUCT"));
const PAIRS_A_TERM: usize = limit(16, option_env!("CALC_PAIRS_A_TERM"));

/// The same where nothing shorter shows whether a number is zero.
pub(super) const MOST_LONG_TERMS: usize = 2048;

/// Powers of longer sums whose factors would get more binary digits than this stay together.
const LONGEST_FACTOR: u64 = limit(1 << 14, option_env!("CALC_LONGEST_FACTOR")) as u64;

/// The same where nothing shorter shows whether a number is zero.
const LONGEST_FOR_ZERO: u64 = 1 << 24;

/// So many denominators are looked at in one sum.
const MOST_ROUNDS: usize = 16;

impl Canon {
    pub(crate) fn mul(&self, other: &Canon, fuel: &mut Fuel) -> Result<Canon, Stop> {
        self.mul_up_to(MOST_TERMS, other, fuel)
    }

    fn mul_up_to(&self, most: usize, other: &Canon, fuel: &mut Fuel) -> Result<Canon, Stop> {
        match (self.as_rat(), other.as_rat()) {
            (Some(a), Some(b)) => return Ok(a.mul(b, fuel)?.into()),
            (Some(by), None) => return other.scale(by, fuel),
            (None, Some(by)) => return self.scale(by, fuel),
            (None, None) => {}
        }
        if let Some(product) = self.multiply_out(other, most, fuel)? {
            return product.without_needless_denominators(fuel);
        }
        multiply(&self.as_piece(fuel)?, &other.as_piece(fuel)?, most, fuel)
    }

    /// The product term by term, or none if it is too long.
    fn multiply_out(&self, other: &Canon, most: usize, fuel: &mut Fuel) -> Result<Option<Canon>, Stop> {
        let (a, b) = (self.terms(), other.terms());
        let is_short = |terms: usize| terms <= most || a.len() == 1 || b.len() == 1;
        if !is_short(a.len().max(b.len())) || a.len() * b.len() > PAIRS_A_TERM * most {
            return Ok(None);
        }
        let mut sum = Vec::with_capacity(a.len() * b.len());
        for (x, y) in a.iter().flat_map(|x| b.iter().map(move |y| (x, y))) {
            sum.extend(multiply(x, y, most, fuel)?.terms());
            // One pair can bring many terms, when a sum that had been kept together falls out of it.
            if sum.len() > 4 * PAIRS_A_TERM * most {
                return Ok(None);
            }
        }
        let sum = collect(sum, fuel)?;
        Ok(if is_short(sum.len()) { Canon::up_to(most.max(super::MOST_TERMS), sum) } else { None })
    }

    /// The form as one term: a sum is kept together, with its first factor above zero, but for what all its terms have in common.
    pub(crate) fn as_piece(&self, fuel: &mut Fuel) -> Result<Term, Stop> {
        fuel.spend(1)?;
        if let Some(term) = self.single() {
            return Ok(term.clone());
        }
        let (mut term, sum) = self.split(fuel)?;
        let (mut sum, times) = sum.roots(&[2, 3, 5, 7], fuel)?;
        if sum.starts_negative() {
            sum = sum.neg(fuel)?;
            // An odd power of the other sign.
            if times % 2 != 0 {
                term.factor = negative(&term.factor, fuel)?;
            }
        }
        term.powers.push(Power { base: Base::Sum(sum), exponent: Rat::from(Int::from_i64(times)).into() });
        Ok(term)
    }

    /// `(c, x)` with `self = c · x` and `c` above zero, where the factors in `x` are whole numbers without a common divisor.
    pub(crate) fn primitive(&self, fuel: &mut Fuel) -> Result<(Rat, Canon), Stop> {
        let (mut top, mut bottom) = (Int::ZERO, Int::ONE);
        for Term { factor, .. } in self.terms() {
            top = top.gcd(factor.num(), fuel)?;
            bottom = least_multiple(&bottom, factor.den(), fuel)?;
        }
        let content = Rat::new(top, bottom, fuel)?.filter(|content| !content.is_zero());
        let Some(content) = content else { return Ok((Int::ONE.into(), self.clone())) };
        let inverse = content.pow(-1, fuel)?.ok_or(Stop::TooBig)?;
        Ok((content, self.scale(&inverse, fuel)?))
    }

    fn longest_factor(&self) -> u64 {
        self.terms().iter().map(|Term { factor, .. }| factor.num().bits().max(factor.den().bits())).max().unwrap_or(0)
    }

    /// Whether to look for a root of this sum. Long factors are slow to take apart, and powers of sums with such factors stay together anyway.
    pub(super) fn may_be_power(&self) -> bool {
        self.longest_factor() <= LONGEST_FACTOR
    }

    /// `self^n` multiplied out for a sum and an `n` above zero, or none if it is too long.
    pub(super) fn power_multiplied_out(&self, n: u64, most: usize, fuel: &mut Fuel) -> Result<Option<Canon>, Stop> {
        let longest = if most > MOST_TERMS { LONGEST_FOR_ZERO } else { LONGEST_FACTOR };
        if n > 1 && n.saturating_mul(self.longest_factor() + 1) > longest {
            return Ok(None);
        }
        let mut power = self.clone();
        for index in (0..n.max(1).ilog2()).rev() {
            let Some(square) = power.multiply_out(&power, most, fuel)? else { return Ok(None) };
            power = square;
            if n >> index & 1 == 1 {
                let Some(next) = power.multiply_out(self, most, fuel)? else { return Ok(None) };
                power = next;
            }
        }
        Ok(Some(power))
    }

    /// `(π² + π) · (π + 1)^(−1)` is multiplied out term by term, and only the sum of all its terms shows that it is `π`.
    pub(super) fn without_needless_denominators(self, fuel: &mut Fuel) -> Result<Canon, Stop> {
        let mut form = self;
        for _ in 0..MOST_ROUNDS {
            let Some(shorter) = form.without_one_denominator(fuel)? else { break };
            form = shorter;
        }
        Ok(form)
    }

    /// The same with the exponent of one denominator raised, if the sum of all terms over it can be divided by its base.
    fn without_one_denominator(&self, fuel: &mut Fuel) -> Result<Option<Canon>, Stop> {
        let terms = self.sum_terms();
        let denominators = terms.iter().flat_map(|term| &term.powers).filter(|power| power.exponent.signum() < 0);
        let mut tried: Vec<&Power> = Vec::new();
        for power in denominators {
            let Base::Sum(sum) = &power.base else { continue };
            // Often all terms are over the same.
            if tried.contains(&power) {
                continue;
            }
            tried.push(power);
            fuel.spend(self.cost())?;
            let is_over = |term: &Term| term.powers.contains(power);
            // One term is no multiple of a sum.
            if terms.iter().filter(|term| is_over(term)).count() < 2 {
                continue;
            }
            let (mut over, mut others) = (Vec::new(), Vec::new());
            for term in terms {
                let mut term = term.clone();
                if is_over(&term) {
                    term.powers.retain(|other| other != power);
                    over.push(term);
                } else {
                    others.push(term);
                }
            }
            let numerator = Canon::from_terms(over, fuel)?;
            let Some((quotient, times)) = numerator.divided_by_power(sum, &*negative(&power.exponent, fuel)?, fuel)?
            else {
                continue;
            };
            let exponent = power.exponent.add(&times.into(), fuel)?;
            let kept = tidy(&one(), vec![Power { base: power.base.clone(), exponent: exponent.into() }], 0, fuel)?;
            for (x, y) in quotient.terms().iter().flat_map(|x| kept.terms().into_iter().map(move |y| (x, y))) {
                others.extend(multiply(x, &y, MOST_TERMS, fuel)?.terms());
            }
            return Canon::from_terms(others, fuel).map(Some);
        }
        Ok(None)
    }

    /// `(x, n)` with `x · sum^n = self`, for the largest `n` that is found and not above `most`, or 1.
    fn divided_by_power(&self, sum: &Canon, most: &Rat, fuel: &mut Fuel) -> Result<Option<(Canon, Int)>, Stop> {
        // What does not divide by a sum does not divide by its powers either. But where products of pieces turn into sums or fractions, long
        // division may miss that it divides by the sum and see it with a power.
        let mut powers = sum.sum_terms().iter().flat_map(|term| &term.powers);
        let is_plain = !powers.any(|power| {
            matches!(power.base, Base::Prime(_) | Base::Angle(..) | Base::Cos(_) | Base::Sin(_) | Base::Sum(_))
        });
        if is_plain && self.quotient(sum, fuel)?.is_none() {
            return Ok(None);
        }
        // Whatever the terms of a sum are, its n-th power has more than n of them.
        let most = most.floor(fuel)?.to_i64().unwrap_or(i64::MAX).min(self.len() as i64 - 1);
        for n in (2..=most).rev() {
            if let Some(power) = sum.power_multiplied_out(n.unsigned_abs(), MOST_TERMS, fuel)?
                && let Some(quotient) = self.quotient(&power, fuel)?
            {
                return Ok(Some((quotient, Int::from_i64(n))));
            }
        }
        Ok(self.quotient(sum, fuel)?.map(|quotient| (quotient, Int::ONE)))
    }
}

/// The product of two terms, which may be a sum of up to `most` terms.
pub(super) fn multiply(x: &Term, y: &Term, most: usize, fuel: &mut Fuel) -> Result<Canon, Stop> {
    fuel.spend(4 * x.size().plus(y.size()).cost())?;
    let factor = x.factor.mul(&y.factor, fuel)?.into();
    let mut powers = Vec::with_capacity(x.powers.len() + y.powers.len());
    let (mut left, mut right) = (x.powers.iter().peekable(), y.powers.iter().peekable());
    // Below that, sums that have been too long before are not tried again.
    let mut has_grown = most > MOST_TERMS;
    while let (Some(a), Some(b)) = (left.peek(), right.peek()) {
        match a.base.cmp(&b.base) {
            Ordering::Less => powers.extend(left.next().cloned()),
            Ordering::Greater => powers.extend(right.next().cloned()),
            Ordering::Equal => {
                let exponent = a.exponent.add(&b.exponent, fuel)?;
                has_grown |= matches!(a.base, Base::Sum(_));
                if !exponent.is_zero() {
                    powers.push(Power { base: a.base.clone(), exponent: exponent.into() });
                }
                left.next();
                right.next();
            }
        }
    }
    powers.extend(left.cloned());
    powers.extend(right.cloned());
    tidy(&factor, powers, if has_grown { most } else { 0 }, fuel)
}

/// `factor · Π base^exponent` for bases in rising order and any exponents, in its proper form.
///
/// Whole powers of sums are multiplied out if that makes up to `most` terms. For 0 only a sum that stands alone is: others have been found too
/// long before.
pub(super) fn tidy(factor: &Rc<Rat>, powers: Vec<Power>, most: usize, fuel: &mut Fuel) -> Result<Canon, Stop> {
    let mut factor = factor.clone();
    let mut kept = Vec::with_capacity(powers.len());
    let mut others = Vec::new();
    let (mut angles, mut waves, mut sums) = (Vec::new(), Vec::new(), Vec::new());
    let mut exponents = Vec::new();
    for power in powers.into_iter().filter(|power| !power.exponent.is_zero()) {
        let whole = power.exponent.floor(fuel)?;
        match &power.base {
            Base::Prime(prime) if !whole.is_zero() => {
                let times = short_power(&Int::clone(prime).into(), whole.to_i64().ok_or(Stop::TooBig)?, fuel)?;
                factor = factor.mul(&times, fuel)?.into();
                keep(&mut kept, power, &whole, fuel)?;
            }
            Base::Exp(_) => exponents.push(power),
            Base::Angle(..) if whole.signum() > 0 => angles.push((power, whole)),
            Base::Cos(_) | Base::Sin(_) if whole.signum() > 0 => waves.push((power, whole)),
            Base::Sum(_) if whole.signum() > 0 => sums.push((power, whole)),
            _ => kept.push(power),
        }
    }
    match exponents.as_slice() {
        [Power { exponent, .. }] if exponent.to_int() == Some(&Int::ONE) => kept.append(&mut exponents),
        [] => {}
        _ => {
            let mut sum = Canon::whole(0);
            for Power { base, exponent } in &exponents {
                if let Base::Exp(x) = base {
                    sum = sum.add(&x.scale(exponent, fuel)?, fuel)?;
                }
            }
            others.push(sum.exp(fuel)?);
        }
    }
    for list in [angles, waves] {
        // `n` equal waves make a sum of about `n ÷ 2` terms.
        let length = list.iter().fold(1_i64, |length, (_, whole)| {
            length.saturating_mul(whole.to_i64().unwrap_or(i64::MAX).saturating_add(1))
        });
        if length <= 2 || length > 2 * MOST_TERMS as i64 {
            kept.extend(list.into_iter().map(|(power, _)| power));
            continue;
        }
        let mut each = Vec::new();
        for (power, whole) in list {
            each.extend((0..whole.to_i64().unwrap_or(0)).map(|_| power.base.clone()));
            keep(&mut kept, power, &whole, fuel)?;
        }
        if let [first, second, more @ ..] = each.as_slice() {
            let mut product = super::angle::product_of_waves(first, second, fuel)?;
            for wave in more {
                product = product.mul(&Canon::from(wave.clone()), fuel)?;
            }
            others.push(product);
        }
    }
    let is_alone = matches!(sums.as_slice(), [(_, whole)] if *whole == Int::ONE);
    let most = if is_alone { most.max(MOST_TERMS) } else { most };
    let product = if most > 0 { product_of_sums(&sums, most, fuel)? } else { None };
    let single = |kept| Canon::from_sorted(vec![Term { factor: factor.clone(), powers: sorted(kept, Power::cmp) }]);
    let mut short = None;
    if let Some(product) = product {
        let mut beside = kept.clone();
        for (power, whole) in &sums {
            keep(&mut beside, power.clone(), whole, fuel)?;
        }
        short = single(beside).multiply_out(&product, most, fuel)?;
    }
    // Where the product is too long beside the rest, `mul` would put it together again without end.
    let mut result = match short {
        Some(product) => product.without_needless_denominators(fuel)?,
        None => {
            kept.extend(sums.into_iter().map(|(power, _)| power));
            single(kept)
        }
    };
    for other in others {
        result = result.mul_up_to(most.max(MOST_TERMS), &other, fuel)?;
    }
    Ok(result)
}

/// Keeps what is left of a power after its whole part has been taken out.
fn keep(kept: &mut Vec<Power>, power: Power, whole: &Int, fuel: &mut Fuel) -> Result<(), Stop> {
    let exponent = power.exponent.sub(&whole.clone().into(), fuel)?;
    if !exponent.is_zero() {
        kept.push(Power { base: power.base, exponent: exponent.into() });
    }
    Ok(())
}

/// The whole powers of sums, multiplied out; none if that is too long.
fn product_of_sums(sums: &[(Power, Int)], most: usize, fuel: &mut Fuel) -> Result<Option<Canon>, Stop> {
    let mut product: Option<Canon> = None;
    for (power, whole) in sums {
        let (Base::Sum(sum), Some(times)) = (&power.base, whole.to_i64()) else { return Ok(None) };
        let Some(next) = sum.power_multiplied_out(times.unsigned_abs(), most, fuel)? else { return Ok(None) };
        product = match product {
            None => Some(next),
            Some(before) => match before.multiply_out(&next, most, fuel)? {
                None => return Ok(None),
                longer => longer,
            },
        };
    }
    Ok(product)
}

/// Half of a sum.
pub(super) fn half(sum: Canon, fuel: &mut Fuel) -> Result<Canon, Stop> {
    let half = ratio(1, 2, fuel)?;
    sum.scale(&half, fuel)
}
