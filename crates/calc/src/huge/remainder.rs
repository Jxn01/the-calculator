//! What is left when a number that nobody can write is divided by one that somebody can.
//!
//! An exponent `x` too long for repeated squaring is replaced by a short one, after Euler: with `φ = φ(m)`,
//!
//! > `b^x ≡ b^((x mod φ) + φ)  (mod m)` for every `b` and `m`, common factors or not, if `x` is at least the highest exponent `v` with which
//! > a prime divides `m`.
//!
//! It is enough to see this for each prime power `p^v` in `m`. If `p` does not divide `b`, then `b^φ(p^v) ≡ 1`, and `φ(p^v)` divides `φ`. If it
//! does, `b^y` is a multiple of `p^v` for every `y ≥ v`, and both exponents are: `x` by the condition, the other because
//! `φ ≥ φ(p^v) = p^(v−1) (p − 1) ≥ v`. As `2^v ≤ p^v ≤ m`, the length of `m` in binary digits is never less than `v`. That is what is checked.
use super::{Base, Huge, Power, Product, divide_out, fraction, quotient};
use alloc::rc::Rc;
use alloc::vec::Vec;
use core::cmp::Ordering;
use num::{CALL, Fuel, Int, Rat, Stop};

/// Exponents with more binary digits are made shorter first.
const LONGEST_SQUARING: u64 = 1 << 14;

/// Products with their remainders. In a tower the same ones are asked for on every level, by every base.
type Remainders = Vec<(Rc<Product>, Int, Int)>;

impl Huge {
    /// `self − modulus · ⌊self ÷ modulus⌋`, for a modulus above zero. None if that cannot be found out.
    pub fn rem(&self, modulus: &Rat, fuel: &mut Fuel) -> Result<Option<Rat>, Stop> {
        self.rem_with(modulus, &mut Remainders::new(), fuel)
    }

    fn rem_with(&self, modulus: &Rat, known: &mut Remainders, fuel: &mut Fuel) -> Result<Option<Rat>, Stop> {
        // Counted in parts of this size, the modulus and all factors are whole numbers.
        let mut parts = modulus.den().clone();
        for value in self.terms.iter().map(|term| &term.factor).chain([&self.rest]) {
            let common = parts.gcd(value.den(), fuel)?;
            parts = fraction(parts, common, fuel)?.num().mul(value.den(), fuel)?;
        }
        let parts = Rat::from(parts);
        let whole_modulus = modulus.mul(&parts, fuel)?;
        let mut sum = self.rest.mul(&parts, fuel)?.num().clone();
        for term in &self.terms {
            let Some(rest) = product_mod(&term.product, whole_modulus.num(), known, fuel)? else { return Ok(None) };
            sum = sum.add(&term.factor.mul(&parts, fuel)?.num().mul(&rest, fuel)?);
        }
        let Some((_, rest)) = sum.div_rem_floor(whole_modulus.num(), fuel)? else { return Ok(None) };
        fraction(rest, parts.num().clone(), fuel).map(Some)
    }
}

/// The remainder of a product. None if it is not certain to be a whole number.
fn product_mod(product: &Rc<Product>, m: &Int, known: &mut Remainders, fuel: &mut Fuel) -> Result<Option<Int>, Stop> {
    fuel.spend(CALL + known.len() as u64)?;
    if let Some((_, _, rest)) = known.iter().find(|(seen, by, _)| Rc::ptr_eq(seen, product) && by == m) {
        return Ok(Some(rest.clone()));
    }
    let mut all = Int::ONE;
    for power in &**product {
        let Some(rest) = power_mod(power, m, known, fuel)? else { return Ok(None) };
        let Some((_, rest)) = all.mul(&rest, fuel)?.div_rem(m, fuel)? else { return Ok(None) };
        all = rest;
    }
    known.push((product.clone(), m.clone(), all.clone()));
    Ok(Some(all))
}

fn power_mod(power: &Power, m: &Int, known: &mut Remainders, fuel: &mut Fuel) -> Result<Option<Int>, Stop> {
    if power.exponent.sign(fuel)? != Some(Ordering::Greater) {
        return Ok(None);
    }
    if *m == Int::ONE {
        return Ok(Some(Int::ZERO));
    }
    let base = match &power.base {
        Base::Number(base) => Int::clone(base),
        Base::Factorial(n) => match factorial_mod(n, m, fuel)? {
            Some(rest) => rest,
            None => return Ok(None),
        },
    };
    let exponent = match power.exponent.to_int() {
        Some(exponent) if exponent.bits() <= LONGEST_SQUARING => exponent.clone(),
        _ => {
            let least = Huge::from(Int::from_i64(m.bits() as i64));
            if power.exponent.sub(&least, fuel)?.sign(fuel)? != Some(Ordering::Greater) {
                return Ok(None);
            }
            let phi = totient(m, fuel)?;
            let rest = power.exponent.rem_with(&phi.clone().into(), known, fuel)?;
            let Some(rest) = rest.as_ref().and_then(Rat::to_int) else { return Ok(None) };
            rest.add(&phi)
        }
    };
    Ok(base.mod_pow(&exponent.magnitude(), &m.magnitude(), fuel)?.map(Int::from))
}

/// The remainder of `n!`: a loop up to `n`, which ends as soon as every factor of `m` was met. From `m` on it is always 0.
fn factorial_mod(n: &Huge, m: &Int, fuel: &mut Fuel) -> Result<Option<Int>, Stop> {
    match n.sub(&m.clone().into(), fuel)?.sign(fuel)? {
        Some(Ordering::Less) => {}
        Some(_) => return Ok(Some(Int::ZERO)),
        None => return Ok(None),
    }
    // For a longer one only the factors of `m` can end the loop: no budget lets it get this far.
    let n = n.to_int().and_then(Int::to_i64).unwrap_or(i64::MAX);
    let Some((_, mut product)) = Int::ONE.div_rem(m, fuel)? else { return Ok(None) };
    let mut k = 1;
    if let Some(m) = m.to_i64().and_then(|m| u32::try_from(m).ok()).map(u64::from) {
        let mut short = product.to_i64().map_or(0, i64::unsigned_abs);
        while k < n && short != 0 {
            fuel.spend(6)?;
            k += 1;
            short = short * (k as u64 % m) % m;
        }
        return Ok(Some(Int::from_i64(short as i64)));
    }
    while k < n && !product.is_zero() {
        k += 1;
        let Some((_, rest)) = product.mul(&Int::from_i64(k), fuel)?.div_rem(m, fuel)? else { return Ok(None) };
        product = rest;
    }
    Ok(Some(product))
}

/// How many of the numbers from 1 to `m` have no factor in common with `m`: `m` with `(p − 1) ÷ p` for every prime `p` in it.
pub(super) fn totient(m: &Int, fuel: &mut Fuel) -> Result<Int, Stop> {
    let mut phi = m.clone();
    let mut rest = m.clone();
    let leave_out = |p: i64, phi: &mut Int, rest: &mut Int, fuel: &mut Fuel| -> Result<(), Stop> {
        let p = Int::from_i64(p);
        if let Some((less, _)) = divide_out(rest, &p, fuel)?
            && let Some(part) = quotient(phi, &p, fuel)?
        {
            (*rest, *phi) = (less, phi.sub(&part));
        }
        Ok(())
    };
    leave_out(2, &mut phi, &mut rest, fuel)?;
    let mut p = 3;
    loop {
        match rest.to_i64() {
            Some(short) if p > short / p => {
                // What is left has no factor below its root: it is 1 or a prime.
                if short > 1 {
                    leave_out(short, &mut phi, &mut rest, fuel)?;
                }
                return Ok(phi);
            }
            Some(short) if short % p != 0 => fuel.spend(6)?,
            _ => {
                leave_out(p, &mut phi, &mut rest, fuel)?;
            }
        }
        p += 2;
    }
}
