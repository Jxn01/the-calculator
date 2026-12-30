//! Logarithms and powers of e.
use super::power::{Signed, power_of_fraction};
use super::{Base, Canon, Power, Term, one};
use crate::factor::factor;
use crate::{Fuel, Int, Rat, Stop};
use alloc::vec;
use alloc::vec::Vec;

impl Canon {
    /// The natural logarithm of a number above zero.
    pub(crate) fn ln(&self, fuel: &mut Fuel) -> Result<Canon, Stop> {
        if let Some(value) = self.as_rat() {
            return ln_of_fraction(value, fuel);
        }
        let Some(term) = self.single() else {
            if let Some(roots) = self.as_plain_roots(fuel) {
                return roots.ln(fuel);
            }
            let (common, sum) = self.split(fuel)?;
            return Canon::from_sorted(vec![common]).ln(fuel)?.add(&sum.ln_of_sum(fuel)?, fuel);
        };
        let mut result = ln_of_fraction(&term.factor.abs(), fuel)?;
        let (mut powers, signed) = term.positive_part(fuel)?;
        match signed {
            Some(Signed::One(power)) => powers.push(power),
            Some(Signed::Whole(form)) => result = result.add(&Base::Ln(form).into(), fuel)?,
            None => {}
        }
        for Power { base, exponent } in powers {
            let logarithm = match base {
                Base::Exp(x) => x,
                Base::Prime(prime) => Base::Log(prime).into(),
                Base::Sum(sum) => sum.ln_of_piece(fuel)?,
                base => Base::Ln(base.into()).into(),
            };
            result = result.add(&logarithm.scale(&exponent, fuel)?, fuel)?;
        }
        Ok(result)
    }

    /// The logarithm of a sum above zero. `3 + 2√2`, its root `1 + √2` and `√2 − 1`, which is 1 over that, share one logarithm.
    fn ln_of_sum(self, fuel: &mut Fuel) -> Result<Canon, Stop> {
        if let Some(root) = self.square_root(fuel)? {
            return root.ln(fuel)?.scale(&Int::from_i64(2).into(), fuel);
        }
        let (root, times) = self.roots(&[3, 5, 7], fuel)?;
        if times > 1 {
            return root.ln(fuel)?.scale(&Int::from_i64(times).into(), fuel);
        }
        if let Some(inverse) = self.rationalised_inverse(fuel)? {
            let (common, inverse) = inverse.split(fuel)?;
            // Of the two the one that comes later in the order, so both agree on it.
            if inverse > self {
                return Canon::from_sorted(vec![common]).ln(fuel)?.add(&Base::Ln(inverse).into(), fuel)?.neg(fuel);
            }
        }
        Ok(Base::Ln(self).into())
    }

    /// The logarithm of the inside of a [`Base::Sum`], which need not be a sum itself.
    fn ln_of_piece(self, fuel: &mut Fuel) -> Result<Canon, Stop> {
        // A single term with a factor of −1 would be split the same way again and again.
        if self.single().is_some() { Ok(Base::Ln(self).into()) } else { self.ln(fuel) }
    }

    /// `e^self`.
    pub(crate) fn exp(&self, fuel: &mut Fuel) -> Result<Canon, Stop> {
        fuel.spend(1 + self.cost())?;
        if let Some(roots) = self.as_plain_roots(fuel) {
            return roots.exp(fuel);
        }
        let (mut product, mut rest) = (Canon::whole(1), Vec::new());
        for term in self.terms() {
            // e^(q ln x) = x^q, where x is above zero because it has a logarithm.
            let power = match term.only_base() {
                Some(Base::Log(prime)) => power_of_fraction(&Int::clone(prime).into(), &term.factor, fuel),
                Some(Base::Ln(x)) => x.power_of_positive(&term.factor, fuel),
                _ => Err(Stop::TooBig),
            };
            match power {
                Ok(power) => product = product.mul(&power, fuel)?,
                Err(Stop::TooBig) => rest.push(term),
                Err(stop) => return Err(stop),
            }
        }
        if rest.is_empty() {
            return Ok(product);
        }
        product.mul(&Base::Exp(Canon::from_sorted(rest)).into(), fuel)
    }
}

/// `ln` of a fraction above zero, split over the factors of its two whole numbers.
fn ln_of_fraction(value: &Rat, fuel: &mut Fuel) -> Result<Canon, Stop> {
    let mut terms = Vec::new();
    for (part, sign) in [(value.num(), 1), (value.den(), -1)] {
        for (base, times) in factor(&part.magnitude(), fuel)? {
            let factor = Rat::from(Int::from(crate::Nat::from_u64(times)).mul(&Int::from_i64(sign), fuel)?).into();
            terms.push(Term { factor, powers: vec![Power { base: Base::Log(base.into()), exponent: one() }] });
        }
    }
    Canon::from_terms(terms, fuel)
}
