//! Powers and roots of forms.
use super::product::{MOST_TERMS, tidy};
use super::{Base, Canon, Power, Term, least_multiple, one, pay_for, ratio, sorted};
use crate::factor::{factor, may_be_power};
use crate::{Fuel, Int, Rat, Stop};
use alloc::vec;
use alloc::vec::Vec;

impl Canon {
    /// `self^n`; for a negative `n` the number must not be zero.
    pub(crate) fn power(&self, n: i64, fuel: &mut Fuel) -> Result<Canon, Stop> {
        fuel.spend(1)?;
        if let Some(value) = self.as_rat() {
            return match short_power(value, n, fuel) {
                Ok(power) => Ok(power.into()),
                Err(Stop::TooBig) => {
                    let size = Canon::from(value.abs()).ln(fuel)?.scale(&Int::from_i64(n).into(), fuel)?.exp(fuel)?;
                    Ok(if value.signum() < 0 && n % 2 != 0 { size.neg(fuel)? } else { size })
                }
                Err(stop) => Err(stop),
            };
        }
        if n < 0 {
            let inverse = self.inverse(fuel)?;
            return if n == -1 { Ok(inverse) } else { inverse.power(n.checked_neg().ok_or(Stop::TooBig)?, fuel) };
        }
        if n <= 1 {
            return Ok(if n == 0 { Canon::whole(1) } else { self.clone() });
        }
        let term = match self.single() {
            Some(term) => term.clone(),
            None => match self.power_multiplied_out(n.unsigned_abs(), MOST_TERMS, fuel)? {
                Some(power) => return power.without_needless_denominators(fuel),
                None => self.as_piece(fuel)?,
            },
        };
        let factor = short_power(&term.factor, n, fuel)?;
        let most = if self.single().is_some() { MOST_TERMS } else { 0 };
        tidy(&factor.into(), raise(term.powers, &Int::from_i64(n).into(), fuel)?, most, fuel)
    }

    /// The fraction `q` and the least `k` with `self^k = q`, for a single product of roots that is not a fraction itself.
    pub(crate) fn as_root(&self, fuel: &mut Fuel) -> Result<Option<(Canon, i64)>, Stop> {
        fuel.spend(1)?;
        let Some(term) = self.single() else { return Ok(None) };
        let mut index = Int::ONE;
        for power in &term.powers {
            if !matches!(power.base, Base::Prime(_)) {
                return Ok(None);
            }
            index = least_multiple(&index, power.exponent.den(), fuel)?;
        }
        let Some(index) = index.to_i64() else { return Ok(None) };
        match self.power(index, fuel) {
            Ok(power) => Ok(power.as_rat().is_some().then_some((power, index))),
            Err(Stop::TooBig) => Ok(None),
            Err(stop) => Err(stop),
        }
    }

    /// `1 ÷ self`, for a number that is not zero.
    pub(crate) fn inverse(&self, fuel: &mut Fuel) -> Result<Canon, Stop> {
        if let Some(value) = self.as_rat() {
            return value.pow(-1, fuel)?.map(Canon::from).ok_or(Stop::TooBig);
        }
        if let Some(roots) = self.as_plain_roots(fuel) {
            return roots.inverse(fuel);
        }
        if let Some(inverse) = self.rationalised_inverse(fuel)? {
            return Ok(inverse);
        }
        let Term { factor, powers } = self.as_piece(fuel)?;
        let factor = factor.pow(-1, fuel)?.ok_or(Stop::TooBig)?;
        tidy(&factor.into(), raise(powers, &Int::from_i64(-1).into(), fuel)?, MOST_TERMS, fuel)
    }

    /// `1 ÷ (A + B) = (A − B) ÷ (A² − B²)`, if `A² − B²` is a single term that is certainly not zero.
    pub(super) fn rationalised_inverse(&self, fuel: &mut Fuel) -> Result<Option<Canon>, Stop> {
        let terms = self.terms();
        let [a, b] = terms.as_slice() else { return Ok(None) };
        let (a, b) = (Canon::from_sorted(vec![a.clone()]), Canon::from_sorted(vec![b.clone()]));
        let difference = a.mul(&a, fuel)?.sub(&b.mul(&b, fuel)?, fuel)?;
        let is_not_zero = match difference.single() {
            Some(term) => term.powers.iter().all(Power::is_positive),
            None => difference.as_rat().is_some_and(|value| !value.is_zero()),
        };
        if !is_not_zero {
            return Ok(None);
        }
        a.sub(&b, fuel)?.mul(&difference.inverse(fuel)?, fuel).map(Some)
    }

    /// `self^exponent` for a number above zero.
    pub(crate) fn power_of_positive(&self, exponent: &Rat, fuel: &mut Fuel) -> Result<Canon, Stop> {
        if let Some(n) = exponent.to_int().and_then(Int::to_i64) {
            return self.power(n, fuel);
        }
        pay_for(exponent, fuel)?;
        if let Some(value) = self.as_rat() {
            return power_of_fraction(value, exponent, fuel);
        }
        if let Some(term) = self.single() {
            let (mut powers, signed) = term.positive_part(fuel)?;
            powers = raise(powers, exponent, fuel)?;
            if let Some(rest) = signed {
                powers.extend(rest.power(exponent, fuel)?);
                powers = sorted(powers, Power::cmp);
            }
            let of_factor = power_of_fraction(&term.factor.abs(), exponent, fuel)?;
            return tidy(&one(), powers, MOST_TERMS, fuel)?.mul(&of_factor, fuel);
        }
        if let Some(roots) = self.as_plain_roots(fuel) {
            let power = roots.power_of_positive(exponent, fuel)?;
            // A root of a sum of roots would look like one that was typed, and that has no text.
            if !power.has(|power| matches!(&power.base, Base::Sum(sum) if sum.is_plain())) {
                return Ok(power);
            }
        }
        let (common, sum) = self.split(fuel)?;
        let of_common = Canon::from_sorted(vec![common]).power_of_positive(exponent, fuel)?;
        let (sum, times) = match sum.square_root(fuel)? {
            Some(root) => (root, 2),
            None => sum.roots(&[3, 5, 7], fuel)?,
        };
        let of_sum = if times > 1 {
            sum.power_of_positive(&exponent.mul(&Int::from_i64(times).into(), fuel)?, fuel)?
        } else {
            tidy(&one(), vec![Power { base: Base::Sum(sum), exponent: exponent.clone().into() }], MOST_TERMS, fuel)?
        };
        of_sum.mul(&of_common, fuel)
    }

    /// The square root of `a + b√c`, a number above zero, if that is a sum of two simple roots.
    ///
    /// With `d² = a² − b²c` it is `√((a + d) ÷ 2) ± √((a − d) ÷ 2)`, where the sign is that of `b`: the square of this is `a ± √(a² − d²)`, and
    /// the first root is not the smaller one. There is no such `d` for an `a` below zero: `b√c` is larger than that, so `d²` would be below zero.
    pub(super) fn square_root(&self, fuel: &mut Fuel) -> Result<Option<Canon>, Stop> {
        let terms = self.terms();
        let [Term { factor: a, powers: none }, Term { factor: b, powers }] = terms.as_slice() else { return Ok(None) };
        let half = ratio(1, 2, fuel)?;
        if !none.is_empty() || !powers.iter().all(Power::is_square_root) {
            return Ok(None);
        }
        let square = a.mul(a, fuel)?.sub(&b.mul(b, fuel)?.mul(&radicand(powers, fuel)?, fuel)?, fuel)?;
        let Some(d) = exact_root(&square, 2, fuel)? else { return Ok(None) };
        let larger = power_of_fraction(&a.add(&d, fuel)?.mul(&half, fuel)?, &half, fuel)?;
        let smaller = power_of_fraction(&a.sub(&d, fuel)?.mul(&half, fuel)?, &half, fuel)?;
        Ok(Some(if b.signum() < 0 { larger.sub(&smaller, fuel)? } else { larger.add(&smaller, fuel)? }))
    }
}

/// The product of the bases, which are whole numbers.
fn radicand(powers: &[Power], fuel: &mut Fuel) -> Result<Rat, Stop> {
    let mut product = Rat::from(Int::ONE);
    for power in powers {
        if let Base::Prime(prime) = &power.base {
            product = product.mul(&Int::clone(prime).into(), fuel)?;
        }
    }
    Ok(product)
}

/// Every exponent multiplied by the same fraction. If that is not a whole number, every base must be above zero.
pub(super) fn raise(mut powers: Vec<Power>, by: &Rat, fuel: &mut Fuel) -> Result<Vec<Power>, Stop> {
    for power in &mut powers {
        power.exponent = power.exponent.mul(by, fuel)?.into();
    }
    Ok(powers)
}

/// `value^exponent` for a fraction that is not negative; zero needs an exponent above zero. It stops when the result is too long to write out.
pub(super) fn power_of_fraction(value: &Rat, exponent: &Rat, fuel: &mut Fuel) -> Result<Canon, Stop> {
    if value.is_zero() {
        fuel.spend(1)?;
        return Ok(value.clone().into());
    }
    let index = exponent.den().to_i64().and_then(|index| u32::try_from(index).ok());
    if let (Some(index), Some(n)) = (index, exponent.num().to_i64())
        && let Some(root) = exact_root(value, index, fuel)?
    {
        return short_power(&root, n, fuel).map(Canon::from);
    }
    let mut result = Canon::whole(1);
    for (part, sign) in [(value.num(), 1), (value.den(), -1)] {
        for (base, times) in factor(&part.magnitude(), fuel)? {
            let times = Int::from(crate::Nat::from_u64(times)).mul(&Int::from_i64(sign), fuel)?;
            let powers =
                vec![Power { base: Base::Prime(base.into()), exponent: exponent.mul(&times.into(), fuel)?.into() }];
            result = result.mul(&tidy(&one(), powers, 0, fuel)?, fuel)?;
        }
    }
    Ok(result)
}

/// A power as part of a form is written out up to so many binary digits. A longer one is better off as `e^(n ln x)`: nothing can be cut short
/// with it that could not be with its logarithm, and every step would go through all of it.
const LONGEST_POWER: u64 = 1 << 22;

/// `value^n`, unless it is longer than a form should be, or 0 is divided by. One over a fraction is no longer than the fraction itself, however
/// long that has become by other means.
pub(super) fn short_power(value: &Rat, n: i64, fuel: &mut Fuel) -> Result<Rat, Stop> {
    let at_least = value.num().bits().max(value.den().bits()) - 1;
    if n.unsigned_abs() > 1 && at_least.saturating_mul(n.unsigned_abs()) > LONGEST_POWER {
        return Err(Stop::TooBig);
    }
    value.pow(n, fuel)?.ok_or(Stop::TooBig)
}

/// The `k`-th root of a fraction, if that is a fraction too; none for a fraction below zero and an even `k`.
fn exact_root(value: &Rat, k: u32, fuel: &mut Fuel) -> Result<Option<Rat>, Stop> {
    for part in [value.num(), value.den()] {
        if !may_be_power(&part.magnitude(), k, fuel)? {
            return Ok(None);
        }
    }
    let Some((top, true)) = value.num().root(k, fuel)? else { return Ok(None) };
    let Some((bottom, true)) = value.den().root(k, fuel)? else { return Ok(None) };
    Rat::new(top, bottom, fuel)
}

/// The part of a term above zero whose factors can be of either sign.
pub(super) enum Signed {
    /// A single base that is above zero, with its exponent.
    One(Power),
    /// Anything else, as a whole.
    Whole(Canon),
}

impl Signed {
    fn power(self, exponent: &Rat, fuel: &mut Fuel) -> Result<Option<Power>, Stop> {
        Ok(Some(match self {
            Signed::One(power) => Power { exponent: power.exponent.mul(exponent, fuel)?.into(), ..power },
            Signed::Whole(form) => Power { base: Base::Sum(form), exponent: exponent.clone().into() },
        }))
    }
}

impl Power {
    /// Whether this is above zero whatever the number is: a fraction as exponent is given to bases above zero only.
    pub(crate) fn is_positive(&self) -> bool {
        self.base.is_positive() || self.exponent.to_int().is_none()
    }
}

impl Term {
    /// Splits a term above zero into powers of bases that are certainly above zero and the rest. The size of the factor belongs to neither,
    /// its sign goes with the rest.
    pub(super) fn positive_part(&self, fuel: &mut Fuel) -> Result<(Vec<Power>, Option<Signed>), Stop> {
        let (positive, mut rest): (Vec<_>, Vec<_>) = self.powers.iter().cloned().partition(Power::is_positive);
        let is_negative = self.factor.signum() < 0;
        let signed = match rest.as_mut_slice() {
            [] => None,
            // An odd power has the sign of its base.
            [power] if power.exponent.to_int().is_some_and(|n| !n.is_even()) => {
                if is_negative {
                    power.base = Base::Sum(match &power.base {
                        Base::Sum(sum) => sum.neg(fuel)?,
                        base => Canon::from(base.clone()).neg(fuel)?,
                    });
                }
                rest.pop().map(Signed::One)
            }
            _ => {
                let factor = Rat::from(Int::from_i64(if is_negative { -1 } else { 1 })).into();
                Some(Signed::Whole(Canon::from_sorted(vec![Term { factor, powers: rest }])))
            }
        };
        Ok((positive, signed))
    }
}
