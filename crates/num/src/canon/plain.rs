//! Numbers made of roots as people write them: at most one root of a sum in a term, no root of a sum below the line, and no function for what
//! roots can say.
//!
//! | Rule | Holds because |
//! |---|---|
//! | `cos(x)^n = √(((1 + cos 2x) ÷ 2)^n)` | the angles of this kind lie below a quarter turn, where the cosine is above zero |
//! | `√x √y = √(x y)`, `1 ÷ √x = √(1 ÷ x)`, `√(c x) √(c y) = c √(x y)` | only numbers above zero stand under a root |
//! | `x = ±√(x²)` | the sign is that of `x`, which its digits show |
//! | `1 ÷ (a + b√p) = (a − b√p) ÷ (a² − p b²)` | `a` and `b` are made of other roots, so `√p` is gone below, and nothing there is zero |
use super::angle::product_of_waves;
use super::exact::NoText;
use super::product::MOST_TERMS;
use super::{Base, Canon, Power, Term, ratio};
use crate::value::digits::real_of;
use crate::{Fuel, Int, Rat, Sign, Stop};
use alloc::vec::Vec;
use core::ops::RangeInclusive;

/// A number that is not seen to differ from zero with so many binary digits after the point stays as it is.
const DIGITS: i64 = 256;

/// With fewer binary digits, what is left of a number without its small factors is prime. With more it takes too long to look for them again.
const MAY_BE_PRODUCT: RangeInclusive<u64> = 27..=2048;

/// What the terms with the same functions beside their roots add up to.
struct Part {
    number: Canon,
    /// Whether a root of a sum of two is in every term of the number; otherwise there is none in any.
    is_nested: bool,
    beside: Vec<Power>,
}

impl Canon {
    /// The same number with its roots of sums put together. It has no text if some do not go together.
    pub(super) fn in_plain_roots(&self, fuel: &mut Fuel) -> Result<Canon, NoText> {
        // Two numbers can have a factor in common that is too large to be found in either.
        let is_open = |power: &Power| match &power.base {
            Base::Prime(number) => MAY_BE_PRODUCT.contains(&number.bits()),
            Base::Sum(_) | Base::Angle(..) => true,
            _ => false,
        };
        if !self.has(is_open) {
            return Ok(self.clone());
        }
        let mut result = Canon::whole(0);
        for Part { number, is_nested, beside } in self.parts(fuel)? {
            // A common factor stays in front, because a long one would have to be taken apart for the root.
            let (mut factor, mut number) = number.primitive(fuel)?;
            if is_nested
                && number.len() > 1
                && let Some(square) = number.plain_square(fuel)?
                && let Some(real) = real_of(&number)
                && let Some(sign) = real.sign_within(DIGITS, fuel)?
            {
                number = square.power_of_positive(&ratio(1, 2, fuel)?, fuel)?;
                if sign == Sign::Negative {
                    factor = factor.neg();
                }
            }
            result = result.add(&number.mul(&Term { factor: factor.into(), powers: beside }.into(), fuel)?, fuel)?;
        }
        Ok(result)
    }

    /// Whether nothing is left of the number once its roots are put together. If not, it may still be zero.
    pub(crate) fn is_zero_in_plain_roots(&self, fuel: &mut Fuel) -> bool {
        self.in_plain_roots(fuel).is_ok_and(|roots| roots.is_zero())
    }

    /// A sum that comes down to roots without a sum under them, such as `tan(π ÷ 8) + 1 = √2`, as what it is: what is made of it starts from there.
    /// If the budget ends in here there is none, but then nothing is left for the next step either.
    pub(super) fn as_plain_roots(&self, fuel: &mut Fuel) -> Option<Canon> {
        let is_other =
            |power: &Power| power.is_of_sum() || matches!(power.base, Base::Angle(..)) && power.exponent.signum() < 0;
        if self.len() < 2 || !self.has(is_other) {
            return None;
        }
        self.in_plain_roots(fuel).ok().filter(|roots| !roots.has(|power| !power.is_known_beside_roots()))
    }

    /// `self²`, if that is multiplied out a sum of one or two roots of whole numbers and nothing else.
    fn plain_square(&self, fuel: &mut Fuel) -> Result<Option<Canon>, Stop> {
        // One that is too long is only known as the square of this sum, or not at all.
        let Some(square) = self.power_multiplied_out(2, MOST_TERMS, fuel)? else { return Ok(None) };
        let Ok(parts) = square.parts(fuel) else { return Ok(None) };
        Ok(match parts.as_slice() {
            [Part { number, is_nested: _, beside }] if beside.is_empty() && number.is_plain() && number.len() <= 2 => {
                Some(number.clone())
            }
            _ => None,
        })
    }

    fn parts(&self, fuel: &mut Fuel) -> Result<Vec<Part>, NoText> {
        let mut parts: Vec<Part> = Vec::new();
        for term in self.terms() {
            let (mut under, mut number, mut beside) = (Canon::whole(1), Canon::from(term.factor), Vec::new());
            let whole = |times: &Rat| times.to_int().and_then(Int::to_i64);
            for power in term.powers {
                // The power is √(square^times).
                let (square, times) = match &power.base {
                    Base::Prime(prime) if power.is_root() => {
                        // Whole numbers come before sums. What two of them have in common is a square under one root.
                        let Some(before) = under.as_rat() else { return Err(NoText) };
                        let common = Canon::from(Rat::from(before.num().gcd(prime, fuel)?));
                        number = number.mul(&common, fuel)?;
                        (common.power(-2, fuel)?.scale(&Int::clone(prime).into(), fuel)?, Some(1))
                    }
                    Base::Sum(sum) => (sum.in_plain_roots(fuel)?, whole(&power.exponent.add(&power.exponent, fuel)?)),
                    base @ Base::Angle(..) => (product_of_waves(base, base, fuel)?, whole(&power.exponent)),
                    _ => (Canon::pi(), None),
                };
                match times {
                    Some(times) if square.is_plain() && (times % 2 == 0 || square.len() <= 2) => {
                        let (part, times) = if times % 2 == 0 {
                            (&mut number, times / 2)
                        } else {
                            // Two different roots do not go together, but what is there already may be a square.
                            if under.mul(&square, fuel)?.len() > 2
                                && let Some(root) = under.square_root(fuel)?
                            {
                                (number, under) = (number.mul(&root, fuel)?, Canon::whole(1));
                            }
                            (&mut under, times)
                        };
                        let base = if times < 0 { square.plain_inverse(fuel)? } else { square };
                        *part = part.mul(&base.power(times.checked_abs().ok_or(NoText)?, fuel)?, fuel)?;
                    }
                    _ if power.is_of_sum() => return Err(NoText),
                    _ => beside.push(power),
                }
            }
            if under.len() > 2 {
                return Err(NoText);
            }
            let root = under.power_of_positive(&ratio(1, 2, fuel)?, fuel)?;
            let is_nested = root.has(Power::is_of_sum);
            number = number.mul(&root, fuel)?;
            match parts.iter_mut().find(|part| part.is_nested == is_nested && part.beside == beside) {
                Some(part) => part.number = part.number.add(&number, fuel)?,
                None => parts.push(Part { number, is_nested, beside }),
            }
        }
        Ok(parts)
    }

    /// `1 ÷ self` for a sum of square roots of whole numbers, with none of them below the line. Every step takes one prime number out there. A
    /// product that gets too long is kept together and is no such sum any more, so there are few steps.
    fn plain_inverse(&self, fuel: &mut Fuel) -> Result<Canon, Stop> {
        let root = self.sum_terms().iter().find_map(|term| term.powers.first());
        let Some(root) = root.filter(|_| self.is_plain()) else { return self.inverse(fuel) };
        let mut conjugate = self.terms();
        for term in conjugate.iter_mut().filter(|term| term.powers.contains(root)) {
            term.factor = term.factor.neg().into();
        }
        let conjugate = Canon::from_sorted(conjugate);
        conjugate.mul(&self.mul(&conjugate, fuel)?.plain_inverse(fuel)?, fuel)
    }

    /// Whether there is nothing but fractions and square roots of whole numbers in it.
    pub(super) fn is_plain(&self) -> bool {
        !self.has(|power| !power.is_square_root())
    }

    pub(super) fn has(&self, is_wanted: fn(&Power) -> bool) -> bool {
        self.sum_terms().iter().flat_map(|term| &term.powers).any(is_wanted)
    }
}

impl Power {
    /// Whether the base is a root of a whole number, or stands for something that no rule here says more about.
    fn is_known_beside_roots(&self) -> bool {
        use Base::{Asin, Atan, Cos, Exp, Factorial, Ln, Log, Pi, Prime, Sin};
        matches!(
            self.base,
            Prime(_) | Pi | Log(_) | Exp(_) | Cos(_) | Sin(_) | Ln(_) | Atan(_) | Asin(_) | Factorial(_)
        )
    }

    pub(super) fn is_of_sum(&self) -> bool {
        matches!(self.base, Base::Sum(_))
    }

    /// Whether this is the square root of its base.
    pub(super) fn is_root(&self) -> bool {
        *self.exponent.num() == Int::ONE && *self.exponent.den() == Int::from_i64(2)
    }

    /// Whether this is the square root of a prime number.
    pub(super) fn is_square_root(&self) -> bool {
        matches!(self.base, Base::Prime(_)) && self.is_root()
    }
}
