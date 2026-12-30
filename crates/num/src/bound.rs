//! How close an algebraic number can come to zero without being zero.
//!
//! The separation bound of Burnikel, Funke, Mehlhorn, Schirra and Schmitt ("A Separation Bound for Real Algebraic Expressions", 2001). An
//! algebraic number is written as a quotient `x = β ÷ γ` of two algebraic integers, and two sizes are carried along: `u` is at least as
//! large as `β` and everything conjugate to it, `l` the same for `γ`.
//!
//! | Number | `u` | `l` |
//! |---|---|---|
//! | whole number `n` | `abs(n)` | 1 |
//! | `x ± y` | `u(x) l(y) + l(x) u(y)` | `l(x) l(y)` |
//! | `x · y` | `u(x) u(y)` | `l(x) l(y)` |
//! | `x ÷ y` | `u(x) l(y)` | `l(x) u(y)` |
//! | `k`-th root of `x`, if `u(x) ≥ l(x)` | `(u(x) l(x)^(k−1))^(1/k)` | `l(x)` |
//! | `k`-th root of `x` otherwise | `u(x)` | `(u(x)^(k−1) l(x))^(1/k)` |
//! | `2cos(a π ÷ b)`, whose conjugates are cosines too | 2 | 1 |
//!
//! The conjugates of `β` multiply to a whole number that is not zero, and there are at most `D` of them, so `abs(β) ≥ u^(1−D)` and
//! `abs(x) ≥ 1 ÷ (l · u^(D−1))`. `D` is the degree of a field that holds all roots and cosines: every root multiplies it by its index, but
//! roots of the same number share one, and all cosines together lie in a field of degree `φ(2b) ÷ 2` for the common denominator `b` of
//! their angles.
//!
//! Roots of whole numbers often come only multiplied with each other, as in `√(2 · 3 · 5) − 5`. The field of that needs no `√2`: with `k` as
//! the least number for which `R^k` is a fraction, a product `R` of roots multiplies the degree by `k` at most. The products are counted, or
//! the roots in them, whichever gives less.
use crate::canon::{Base, Canon, Factorial, Power, least_multiple};
use crate::factor::factor;
use crate::{Fuel, Int, Nat, Rat, Stop, root};
use alloc::vec::Vec;

/// A proof that a number is not zero, or that it is, looks at no more binary digits than this. They are worth five million decimal ones: twice as
/// many as are empty in `2 − √(4 − 1 ÷ n)` for an `n` of two and a half million digits.
pub(crate) const MOST_DIGITS: u64 = 1 << 24;

/// Sizes are kept as logarithms to base 2, in units of 2^−16 and never too small. The largest number stands for all that are larger.
const DIGIT: u64 = 1 << 16;

/// The sizes `u` and `l`.
#[derive(Clone, Copy)]
struct Sizes {
    above: u64,
    below: u64,
}

/// What every part of a number adds to the degree of the field.
struct Field<'a> {
    /// Every product of roots of whole numbers that there is, without what is a fraction in it.
    products: Vec<Vec<(&'a Base, Rat)>>,
    /// Other numbers under roots, with the common multiple of the indices.
    roots: Vec<(&'a Base, Int)>,
    /// The common denominator of all angles, in half turns.
    angles: Int,
}

impl Canon {
    /// A number of binary digits `b` such that the number is zero or at least 2^−b in size. None if it is not known to be algebraic.
    pub(crate) fn separation(&self, fuel: &mut Fuel) -> Result<Option<u64>, Stop> {
        let mut field = Field { products: Vec::new(), roots: Vec::new(), angles: Int::ONE };
        let Some(sizes) = field.sizes(self, fuel)? else { return Ok(None) };
        let others = field.degree(fuel)?.saturating_sub(1);
        Ok(Some(others.saturating_mul(sizes.above).saturating_add(sizes.below).div_ceil(DIGIT)))
    }
}

impl<'a> Field<'a> {
    fn sizes(&mut self, form: &'a Canon, fuel: &mut Fuel) -> Result<Option<Sizes>, Stop> {
        fuel.spend(form.cost())?;
        if let Some(value) = form.as_rat() {
            let above = if value.is_zero() { 0 } else { log2(value.num(), fuel)? };
            return Ok(Some(Sizes { above, below: log2(value.den(), fuel)? }));
        }
        let mut sum: Option<Sizes> = None;
        // The fractions get one common denominator, which is smaller than their product.
        let mut denominator = Int::ONE;
        let mut parts = Vec::new();
        for term in form.sum_terms() {
            self.add_products(&term.powers, fuel)?;
            let mut factor = Rat::clone(&term.factor);
            let mut sizes = Sizes { above: 0, below: 0 };
            for power in &term.powers {
                let Some(of_power) = self.sizes_of_power(power, &mut factor, fuel)? else { return Ok(None) };
                sizes.above = sizes.above.saturating_add(of_power.above);
                sizes.below = sizes.below.saturating_add(of_power.below);
            }
            denominator = least_multiple(&denominator, factor.den(), fuel)?;
            parts.push((factor, sizes));
        }
        for (factor, mut sizes) in parts {
            let whole = factor.mul(&denominator.clone().into(), fuel)?;
            sizes.above = sizes.above.saturating_add(log2(whole.num(), fuel)?);
            sum = Some(match sum {
                None => sizes,
                Some(before) => Sizes {
                    above: log2_of_sum(
                        before.above.saturating_add(sizes.below),
                        before.below.saturating_add(sizes.above),
                    ),
                    below: before.below.saturating_add(sizes.below),
                },
            });
        }
        let sum = sum.unwrap_or(Sizes { above: 0, below: 0 });
        Ok(Some(Sizes { below: sum.below.saturating_add(log2(&denominator, fuel)?), ..sum }))
    }

    /// What is a fraction goes into `factor`.
    fn sizes_of_power(&mut self, power: &'a Power, factor: &mut Rat, fuel: &mut Fuel) -> Result<Option<Sizes>, Stop> {
        let mut base = match &power.base {
            Base::Prime(prime) => Sizes { above: log2(prime, fuel)?, below: 0 },
            Base::Factorial(Factorial { n, .. }) => {
                let bits = n.to_i64().map_or(u64::MAX, |n| Int::bits_of_factorial(n.unsigned_abs()));
                Sizes { above: bits.saturating_mul(DIGIT), below: 0 }
            }
            Base::Angle(_, bottom) => {
                self.angles = least_multiple(&self.angles, bottom, fuel)?;
                Sizes { above: DIGIT, below: 0 }
            }
            Base::Sum(sum) => match self.sizes(sum, fuel)? {
                Some(sizes) => sizes,
                None => return Ok(None),
            },
            _ => return Ok(None),
        };
        if let Base::Angle(..) = power.base {
            // cos x = 2cos x ÷ 2
            match power.exponent.to_int().and_then(Int::to_i64) {
                Some(n) => {
                    *factor = factor.mul(&Rat::from(Int::from_i64(2)).pow(-n, fuel)?.ok_or(Stop::TooBig)?, fuel)?
                }
                None => base.below = DIGIT,
            }
        }
        if power.exponent.signum() < 0 {
            base = Sizes { above: base.below, below: base.above };
        }
        let (Some(times), Some(index)) = (power.exponent.num().to_i64(), power.exponent.den().to_i64()) else {
            return Ok(None);
        };
        let (times, index) = (times.unsigned_abs(), index.unsigned_abs());
        let Sizes { above, below } = base;
        let (above, below) = (above.saturating_mul(times), below.saturating_mul(times));
        if index == 1 {
            return Ok(Some(Sizes { above, below }));
        }
        if !matches!(power.base, Base::Prime(_)) {
            add_root(&mut self.roots, &power.base, power.exponent.den(), fuel)?;
        }
        let mean = |once: u64, others: u64| match (once, others) {
            // Too large to be known, and a part of that is no smaller.
            (u64::MAX, _) | (_, u64::MAX) => u64::MAX,
            _ => {
                let sum = u128::from(others) * u128::from(index - 1) + u128::from(once);
                sum.div_ceil(index.into()).try_into().unwrap_or(u64::MAX)
            }
        };
        Ok(Some(if above >= below {
            Sizes { above: mean(above, below), below }
        } else {
            Sizes { above, below: mean(below, above) }
        }))
    }

    /// What is above the line and what is below it are numbers of their own for the bound, so the field has to hold both.
    fn add_products(&mut self, powers: &'a [Power], fuel: &mut Fuel) -> Result<(), Stop> {
        for is_above in [true, false] {
            let mut product = Vec::new();
            for Power { base, exponent } in powers {
                if matches!(base, Base::Prime(_)) && exponent.to_int().is_none() && (exponent.signum() > 0) == is_above
                {
                    let whole = Rat::from(exponent.abs().floor(fuel)?);
                    product.push((base, exponent.abs().sub(&whole, fuel)?));
                }
            }
            fuel.spend((self.products.len() * product.len()) as u64)?;
            if !product.is_empty() && !self.products.contains(&product) {
                self.products.push(product);
            }
        }
        Ok(())
    }

    /// Not below the true degree, which may well be smaller.
    fn degree(&self, fuel: &mut Fuel) -> Result<u64, Stop> {
        let (mut by_products, mut roots) = (1_u64, Vec::new());
        for product in &self.products {
            let mut index = Int::ONE;
            for (base, exponent) in product {
                index = least_multiple(&index, exponent.den(), fuel)?;
                add_root(&mut roots, base, exponent.den(), fuel)?;
            }
            by_products = by_products.saturating_mul(to_u64(&index));
        }
        let by_roots = |roots: &[(&Base, Int)]| {
            roots.iter().fold(1_u64, |degree, (_, index)| degree.saturating_mul(to_u64(index)))
        };
        let degree = by_products.min(by_roots(&roots)).saturating_mul(by_roots(&self.roots));
        // φ(2b) ÷ 2; the field of the angles π ÷ 1 and π ÷ 2 is that of the fractions.
        let mut units = 1_u64;
        for (base, times) in factor(&self.angles.add(&self.angles).magnitude(), fuel)? {
            // Of the numbers below a power of the base at least its multiples do not count, whether the base is a prime or not.
            let units_of_base = base.pow(times, fuel)?.sub(&base.pow(times - 1, fuel)?);
            units = units.saturating_mul(to_u64(&units_of_base));
        }
        Ok(degree.saturating_mul(units.div_ceil(2)))
    }
}

fn add_root<'a>(roots: &mut Vec<(&'a Base, Int)>, base: &'a Base, index: &Int, fuel: &mut Fuel) -> Result<(), Stop> {
    match roots.iter_mut().find(|(known, _)| *known == base) {
        Some((_, common)) => *common = least_multiple(common, index, fuel)?,
        None => roots.push((base, index.clone())),
    }
    Ok(())
}

fn to_u64(value: &Int) -> u64 {
    value.magnitude().to_u64().unwrap_or(u64::MAX)
}

/// The logarithm of the size of a whole number that is not zero, rounded up.
fn log2(value: &Int, fuel: &mut Fuel) -> Result<u64, Stop> {
    fuel.spend(16 + value.bits() / 32)?;
    let size = value.magnitude();
    // The logarithm is given in units of 2^−32, a few of them too small.
    Ok(if size.bits() <= 1 { 0 } else { (root::log2(&size) >> 16) + 1 })
}

/// `log2(2^a + 2^b)`, rounded up.
pub(crate) fn log2_of_sum(a: u64, b: u64) -> u64 {
    let (larger, difference) = (a.max(b), a.abs_diff(b));
    let (whole, part) = (difference / DIGIT, difference % DIGIT);
    if whole > 16 {
        return larger.saturating_add(1);
    }
    // 2^−part lies below the straight line from 1 to 1/2. In units of 2^−32:
    let ratio = (((1 << 32) - (part << 15)) >> whole) + 1;
    let log = root::log2(&Nat::from_u64((1 << 32) + ratio)) - (32 << 32);
    larger.saturating_add((log >> 16) + 1)
}
