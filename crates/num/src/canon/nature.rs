//! What a form says about the kind of number it is.
use super::power::{power_of_fraction, raise};
use super::product::{MOST_TERMS, tidy};
use super::{Base, Canon, Power, Term, one, ratio};
use crate::factor::is_surely_prime;
use crate::{Fuel, Int, Stop};
use alloc::vec;

impl Canon {
    /// Whether the number is certainly no fraction.
    ///
    /// Different products of roots of primes are linearly independent over the fractions, so a sum of them is not zero and, if there is
    /// more in it than a fraction, not a fraction either. With such sums as coefficients, a sum of different powers of π, of `ln n` for one
    /// whole number, or of `e` to different fractions is transcendental, as Lindemann, Weierstrass and Hermite have shown.
    pub(crate) fn is_surely_irrational(&self) -> bool {
        let mut transcendental: Option<&Base> = None;
        self.as_rat().is_none()
            && self.sum_terms().iter().flat_map(|term| &term.powers).all(|Power { base, .. }| match base {
                Base::Prime(prime) => is_surely_prime(prime),
                Base::Pi | Base::Log(_) | Base::Exp(_) => {
                    let known = *transcendental.get_or_insert(base);
                    match (known, base) {
                        (Base::Exp(_), Base::Exp(x)) => x.as_rat().is_some(),
                        _ => known == base,
                    }
                }
                _ => false,
            })
    }

    /// A number of either sign whose square is this one, which is above zero, if it is easy to see. Where nothing but roots of numbers above
    /// zero would come out, there is none.
    pub(crate) fn root_of_square(&self, fuel: &mut Fuel) -> Result<Option<Canon>, Stop> {
        fuel.spend(1)?;
        match self.sum_terms() {
            [term] if term.powers.iter().all(Power::is_positive) => Ok(None),
            [term] => term.root(2, fuel),
            [a, b] => a.root_with_wave(b, fuel),
            // (A ± B)² = A² ± 2AB + B², in any order
            [a, b, c] if self.may_be_power() => {
                for (square, cross, other) in [(a, b, c), (b, a, c), (a, c, b)] {
                    if let Some(x) = square.root(2, fuel)?
                        && let Some(y) = other.root(2, fuel)?
                    {
                        let double = x.mul(&y, fuel)?.scale(&Int::from_i64(2).into(), fuel)?;
                        let cross = Canon::from_sorted(vec![cross.clone()]);
                        if double == cross {
                            return x.add(&y, fuel).map(Some);
                        }
                        if double == cross.neg(fuel)? {
                            return x.sub(&y, fuel).map(Some);
                        }
                    }
                }
                Ok(None)
            }
            _ => self.exact_root(2, fuel),
        }
    }

    /// Any angle with this tangent, if the form is `± sin x ÷ cos x`, or the other way round.
    pub(crate) fn angle_with_tangent(&self, fuel: &mut Fuel) -> Result<Option<Canon>, Stop> {
        fuel.spend(1)?;
        let Some((term, is_negative)) = self.single_without_factor() else { return Ok(None) };
        let [Power { base: Base::Cos(x), exponent: of_cos }, Power { base: Base::Sin(y), exponent: of_sin }] =
            term.powers.as_slice()
        else {
            return Ok(None);
        };
        let one = Int::ONE;
        let angle = match (of_cos.to_int(), of_sin.to_int()) {
            _ if x != y => return Ok(None),
            (Some(of_cos), Some(of_sin)) if *of_cos == one.neg() && *of_sin == one => x.clone(),
            (Some(of_cos), Some(of_sin)) if *of_cos == one && *of_sin == one.neg() => x.complement(fuel)?,
            _ => return Ok(None),
        };
        Ok(Some(if is_negative { angle.neg(fuel)? } else { angle }))
    }

    /// Any angle with this sine, if the form is `± sin x` or `± cos x`.
    pub(crate) fn angle_with_sine(&self, fuel: &mut Fuel) -> Result<Option<Canon>, Stop> {
        fuel.spend(1)?;
        let Some((term, is_negative)) = self.single_without_factor() else { return Ok(None) };
        let angle = match term.only_base() {
            Some(Base::Sin(x)) => x.clone(),
            Some(Base::Cos(x)) => x.complement(fuel)?,
            _ => return Ok(None),
        };
        Ok(Some(if is_negative { angle.neg(fuel)? } else { angle }))
    }

    /// The only term and whether its factor is −1, if it is that or 1.
    fn single_without_factor(&self) -> Option<(&Term, bool)> {
        let term = self.single()?;
        let factor = term.factor.to_int()?;
        (factor.abs() == Int::ONE).then_some((term, factor.signum() < 0))
    }

    /// `π/2 − self`: the sine of one is the cosine of the other.
    fn complement(&self, fuel: &mut Fuel) -> Result<Canon, Stop> {
        Canon::pi().scale(&ratio(1, 2, fuel)?, fuel)?.sub(self, fuel)
    }
}

impl Term {
    /// `x` with `x^k = self`: every base is either above zero itself or has a multiple of `k` as its exponent, and for an even `k` the factor
    /// is above zero.
    pub(super) fn root(&self, k: u32, fuel: &mut Fuel) -> Result<Option<Canon>, Stop> {
        let is_negative = self.factor.signum() < 0;
        let part = ratio(1, k.into(), fuel)?;
        let powers = raise(self.powers.clone(), &part, fuel)?;
        let has_root = |power: &Power| power.base.is_positive() || power.exponent.to_int().is_some();
        if is_negative && k.is_multiple_of(2) || !powers.iter().all(has_root) {
            return Ok(None);
        }
        let root = tidy(&one(), powers, MOST_TERMS, fuel)?;
        let root = root.mul(&power_of_fraction(&self.factor.abs(), &part, fuel)?, fuel)?;
        Ok(Some(if is_negative { root.neg(fuel)? } else { root }))
    }

    /// `√(2a) · cos x` for `a + a cos 2x`, and `√(2a) · sin x` for `a − a cos 2x`. Their sign is that of `a`, so `a` is above zero.
    fn root_with_wave(&self, wave: &Term, fuel: &mut Fuel) -> Result<Option<Canon>, Stop> {
        let Some(Base::Cos(double)) = wave.only_base() else { return Ok(None) };
        let is_cosine = wave.factor == self.factor;
        if !self.powers.is_empty() || !(is_cosine || wave.factor.add(&self.factor, fuel)?.is_zero()) {
            return Ok(None);
        }
        let half = ratio(1, 2, fuel)?;
        let direction = double.scale(&half, fuel)?.direction(fuel)?;
        let size = power_of_fraction(&self.factor.add(&self.factor, fuel)?, &half, fuel)?;
        size.mul(if is_cosine { &direction.cos } else { &direction.sin }, fuel).map(Some)
    }
}
