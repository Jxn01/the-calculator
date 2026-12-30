//! Logarithms, and with their help the size and the first digits of a number, however long it is.
use super::{Base, Huge, Power, Seen, divided, is_same_base, powers_of, raised};
use alloc::vec::Vec;
use num::{Fuel, Int, Outcome, Stop, Value};

impl Huge {
    /// `ln self` for a number above zero. It is too much if it is longer than anything that can be worked with.
    pub fn ln(&self, fuel: &mut Fuel) -> Result<Value, Stop> {
        let Some(powers) = self.powers(fuel)? else { return value(self.to_value(fuel)?.ln(fuel)?) };
        let mut sum = Value::from(Int::ZERO);
        for power in &powers {
            sum = value(sum.add(&power.ln(fuel)?, fuel)?)?;
        }
        Ok(sum)
    }

    /// The `x` in `base^x = self`, for numbers above zero, if both are made of the same powers.
    pub fn log(&self, base: &Huge, fuel: &mut Fuel) -> Result<Option<Huge>, Stop> {
        let (Some(powers), Some(of_base)) = (self.powers(fuel)?, base.powers(fuel)?) else { return Ok(None) };
        let seen = &mut Seen::new();
        for power in &powers {
            // If there is such an `x`, it can be read off from any of the powers.
            if let Some(first) = of_base.first()
                && first.exponent.to_rat().is_some()
                && is_same_base(&power.base, &first.base, seen, fuel)?
            {
                let ratio = power.exponent.div(&first.exponent, fuel)?;
                let left = divided(&powers, &raised(&of_base, &ratio, fuel)?, seen, fuel)?;
                return Ok(left.is_empty().then_some(ratio));
            }
        }
        Ok(None)
    }

    /// The powers that a number above zero is the product of. None for a sum.
    fn powers(&self, fuel: &mut Fuel) -> Result<Option<Vec<Power>>, Stop> {
        let one = Int::ONE.into();
        if let Some(value) = self.to_rat() {
            return powers_of(value, &one, fuel).map(Some);
        }
        let Some(term) = self.single() else { return Ok(None) };
        let mut powers = powers_of(&term.factor, &one, fuel)?;
        powers.extend(term.product.iter().cloned());
        Ok(Some(powers))
    }

    /// The number by its logarithms. Its size and its first digits cost next to nothing, all the others as much as they are long.
    ///
    /// The recursion is as deep as the tower of exponents is high.
    pub fn to_value(&self, fuel: &mut Fuel) -> Result<Value, Stop> {
        let mut sum = Value::from(self.rest.clone());
        for term in &self.terms {
            let mut product = Value::from(term.factor.clone());
            for power in &*term.product {
                let part = match power.exponent.as_shared() {
                    Some(exponent) => power.base.to_value(fuel)?.pow(&exponent.clone().into(), fuel)?,
                    None => power.ln(fuel)?.exp(fuel)?,
                };
                product = value(product.mul(&value(part)?, fuel)?)?;
            }
            sum = value(sum.add(&product, fuel)?)?;
        }
        Ok(sum)
    }
}

impl Power {
    fn ln(&self, fuel: &mut Fuel) -> Result<Value, Stop> {
        let ln = value(self.base.to_value(fuel)?.ln(fuel)?)?;
        value(ln.mul(&self.exponent.to_value(fuel)?, fuel)?)
    }
}

impl Base {
    fn to_value(&self, fuel: &mut Fuel) -> Result<Value, Stop> {
        match self {
            Base::Number(base) => Ok(Int::clone(base).into()),
            Base::Factorial(n) => Value::long_factorial(n.to_int().ok_or(Stop::TooBig)?, fuel),
        }
    }
}

/// For steps that always have a value.
fn value(outcome: Outcome) -> Result<Value, Stop> {
    match outcome {
        Outcome::Val(value) => Ok(value),
        _ => Err(Stop::TooBig),
    }
}
