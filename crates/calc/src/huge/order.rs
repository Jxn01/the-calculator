//! Whether a number is above or below zero.
//!
//! With bounds that is plain. Where an exponent is so high that there are none, as in `9^9^9^9 − 8^9^9^9`, one term is shown to be larger
//! than all others together, and its sign is the answer. Two terms are compared by their logarithms, `ln(a · Π b^x) = ln a + Σ x · ln b`.
//! The difference of two of these is a sum of the same kind, but its exponents are one storey lower.
//!
//! Factors of sums like this are only known to lie in some range, which is enough:
//!
//! - The logarithm of `n!` lies between `n ln n − n` and `n ln n`.
//! - If one term of a sum is more than twice as large as all others together, the logarithm of the sum is less than 1 away from that of the
//!   term.
use super::size::real;
use super::{Base, Huge, Power, Product, Seen, Term, divided, one, ratio};
use alloc::rc::Rc;
use alloc::vec::Vec;
use core::cmp::Ordering;
use num::{CALL, Fuel, Int, Known, Rat, Real, Stop};

/// `Σ factor · product`.
#[derive(Default)]
struct Sum(Vec<Entry>);

struct Entry {
    /// The factor is at most `off` away from this.
    factor: Real,
    off: Rat,
    product: Rc<Product>,
}

/// How large a factor is: at most `most · 2^−bits`.
struct Size {
    most: Int,
    bits: i64,
    /// If it is known, the factor is also at least half as large as that.
    sign: Option<Ordering>,
}

/// So many binary digits of a factor are looked at.
const LOOK: i64 = 8;

/// A million decimal digits are more than three times as many binary ones.
const LONGEST_BESIDE: u64 = 1 << 20;

/// Products with no more binary digits than this together, five million decimal ones on either side of the line, are written out for the sign.
const LONGEST_WRITTEN: u64 = 1 << 25;

/// A factor below 2 to this power may as well be zero.
const LOWEST: i64 = -256;

impl Huge {
    /// Below, equal to or above zero. None if that cannot be told.
    pub fn sign(&self, fuel: &mut Fuel) -> Result<Option<Ordering>, Stop> {
        fuel.spend(CALL)?;
        // Products are above zero, so the factors decide if they agree.
        let mut signs = self.terms.iter().map(|term| &term.factor).chain([&self.rest]).filter(|value| !value.is_zero());
        let first = signs.next().map_or(0, |value| value.signum());
        if signs.all(|value| value.signum() == first) {
            return Ok(Some(first.cmp(&0)));
        }
        if let Some(range) = self.range(super::END, fuel)? {
            return Ok(range.sign());
        }
        if let Some((_, sign)) = Sum::of(self, fuel)?.leader(fuel)? {
            return Ok(Some(sign));
        }
        if self.is_written_with(LONGEST_WRITTEN, fuel)? {
            return Ok(Some(self.quotient(fuel)?.top.signum().cmp(&0)));
        }
        // What is left is the form: a power lies on the same side of 1 as its base. Of a number close to 1 no digits before the mark are needed.
        let Some(first) = self.terms.first() else { return Ok(None) };
        let first = Huge::from(Term { factor: one(), product: first.product.clone() });
        match self.div(&first, fuel).and_then(|part| part.to_value(fuel)?.sign(fuel)) {
            Ok(Known::Yes(sign)) => Ok(Some(sign)),
            Err(Stop::Budget) => Err(Stop::Budget),
            _ => Ok(None),
        }
    }

    /// The term that is more than twice as large as all others together.
    pub(super) fn largest(&self, fuel: &mut Fuel) -> Result<Huge, Stop> {
        let (place, _) = Sum::of(self, fuel)?.leader(fuel)?.ok_or(Stop::TooBig)?;
        // The entries of a sum stand in the order of the terms.
        Ok(self.terms.get(place).map_or(self.rest.clone().into(), |term| term.clone().into()))
    }
}

impl Sum {
    fn of(number: &Huge, fuel: &mut Fuel) -> Result<Sum, Stop> {
        let mut sum = Sum::default();
        sum.add(&real(Int::ONE), &Int::ZERO.into(), number, fuel)?;
        Ok(sum)
    }

    /// Adds `factor · number`, where the factor may be `off` by so much.
    fn add(&mut self, factor: &Real, off: &Rat, number: &Huge, fuel: &mut Fuel) -> Result<(), Stop> {
        for term in &number.terms {
            self.add_term(factor, off, &term.factor, &term.product, fuel)?;
        }
        if number.rest.is_zero() { Ok(()) } else { self.add_term(factor, off, &number.rest, &Rc::default(), fuel) }
    }

    fn add_term(
        &mut self,
        factor: &Real,
        off: &Rat,
        times: &Rat,
        product: &Rc<Product>,
        fuel: &mut Fuel,
    ) -> Result<(), Stop> {
        fuel.spend(CALL)?;
        let scaled = |times: &Rat, fuel: &mut Fuel| -> Result<_, Stop> {
            Ok((factor.mul(&Real::from_rat(times.clone())), off.mul(&times.abs(), fuel)?))
        };
        for entry in &mut self.0 {
            if let Some(ratio) = ratio(product, &entry.product, super::length(times), &mut Seen::new(), fuel)? {
                let (factor, off) = scaled(&times.mul(&ratio, fuel)?, fuel)?;
                entry.factor = entry.factor.add(&factor);
                entry.off = entry.off.add(&off, fuel)?;
                return Ok(());
            }
        }
        let (factor, off) = scaled(times, fuel)?;
        self.0.push(Entry { factor, off, product: product.clone() });
        Ok(())
    }

    /// Adds `times · ln Π powers`. False if there is nothing to be said about it.
    fn add_ln(&mut self, times: &Huge, powers: &[Power], fuel: &mut Fuel) -> Result<bool, Stop> {
        let zero = Int::ZERO.into();
        for power in powers {
            let times = times.mul(&power.exponent, fuel)?;
            match &power.base {
                Base::Number(base) => self.add(&real(Int::clone(base)).ln(), &zero, &times, fuel)?,
                Base::Factorial(n) => {
                    // From −1 to 0, times n.
                    let half = super::fraction(Int::ONE, Int::from_i64(2), fuel)?;
                    let times = times.mul(n, fuel)?;
                    self.add(&Real::from_rat(half.neg()), &half, &times, fuel)?;
                    if !self.add_ln_of(&times, n, fuel)? {
                        return Ok(false);
                    }
                }
            }
        }
        Ok(true)
    }

    /// Adds `times · ln n` for an `n` above zero.
    fn add_ln_of(&mut self, times: &Huge, n: &Huge, fuel: &mut Fuel) -> Result<bool, Stop> {
        let zero = Int::ZERO.into();
        if let Some(n) = n.to_rat() {
            self.add(&Real::from_rat(n.clone()).ln(), &zero, times, fuel)?;
            return Ok(true);
        }
        let leader = if n.single().is_some() {
            0
        } else {
            self.add(&real(Int::ZERO), &Int::ONE.into(), times, fuel)?;
            match Sum::of(n, fuel)?.leader(fuel)? {
                Some((leader, _)) => leader,
                None => return Ok(false),
            }
        };
        // The entries of a sum stand in the order of the terms.
        let Some(term) = n.terms.get(leader) else { return Ok(false) };
        self.add(&Real::from_rat(term.factor.abs()).ln(), &zero, times, fuel)?;
        self.add_ln(times, &term.product, fuel)
    }

    /// The entry that is more than twice as large as all others together, and its sign.
    fn leader(&self, fuel: &mut Fuel) -> Result<Option<(usize, Ordering)>, Stop> {
        let mut sizes = Vec::with_capacity(self.0.len());
        for entry in &self.0 {
            sizes.push((entry.size(fuel)?, &entry.product));
        }
        let Some(mut leader) = sizes.first() else { return Ok(None) };
        let mut place = 0;
        for (index, next) in sizes.iter().enumerate().skip(1) {
            match compare(next, leader, sizes.len(), fuel)? {
                Some(Ordering::Greater) => (leader, place) = (next, index),
                Some(_) => {}
                None => return Ok(None),
            }
        }
        Ok(leader.0.sign.map(|sign| (place, sign)))
    }
}

/// Which of two entries is larger, if it is by so much that it is also more than `2 · count` times as large when its factor is only half of what
/// it may be.
fn compare(
    a: &(Size, &Rc<Product>),
    b: &(Size, &Rc<Product>),
    count: usize,
    fuel: &mut Fuel,
) -> Result<Option<Ordering>, Stop> {
    let ((a, a_product), (b, b_product)) = (a, b);
    // What the products have in common goes first: of a factorial it is not known well enough to cancel later.
    let quotient = divided(a_product, b_product, &mut Seen::new(), fuel)?;
    if let Some(order) = plain_order(&quotient) {
        return Ok(Some(order));
    }
    // More than ln(4 · count).
    let margin = Int::from_i64((4 * count as i64).ilog2().into()).add(&Int::ONE);
    let ln_two = real(Int::from_i64(2)).ln();
    let constant = real(a.most.clone()).ln().add(&real(b.most.clone()).ln().neg());
    let constant = constant.add(&ln_two.mul(&real(Int::from_i64(b.bits).sub(&Int::from_i64(a.bits)))));
    let mut difference = Sum::default();
    let one = Int::ONE.into();
    difference.add(&constant, &margin.into(), &one, fuel)?;
    if !difference.add_ln(&one, &quotient, fuel)? {
        return Ok(None);
    }
    Ok(difference.leader(fuel)?.map(|(_, sign)| sign))
}

/// How a product compares to 1 if there is an `n!` in it for an `n` that is not in hand.
///
/// The logarithm of `n!` is above `n`, which has more than a million digits. The rest has a logarithm of far fewer digits if its numbers have
/// fewer, and so has whatever is known about the factors. Without this shortcut a factorial of a factorial of a factorial … would take twice as
/// long with every step.
fn plain_order(product: &[Power]) -> Option<Ordering> {
    let is_short = |number: &Int| number.bits() <= LONGEST_BESIDE;
    let mut order = None;
    for power in product {
        let exponent = power.exponent.to_int().filter(|exponent| is_short(exponent))?;
        match &power.base {
            Base::Factorial(n) if n.to_rat().is_none() => {
                let of_this = exponent.signum().cmp(&0);
                if order.is_some_and(|order| order != of_this) {
                    return None;
                }
                order = Some(of_this);
            }
            Base::Factorial(n) if !n.to_int().is_some_and(is_short) => return None,
            _ => {}
        }
    }
    order
}

impl Entry {
    fn size(&self, fuel: &mut Fuel) -> Result<Size, Stop> {
        let of_factor = self.factor.msb(LOWEST, fuel)?.unwrap_or(LOWEST);
        let of_off = self.off.num().bits() as i64 - self.off.den().bits() as i64;
        let highest = if self.off.is_zero() { of_factor } else { of_factor.max(of_off) };
        let bits = LOOK - highest;
        let factor = self.factor.approx(bits, fuel)?;
        let shifted = |value: &Int, is_up: bool, fuel: &mut Fuel| {
            if is_up { value.shl(bits.unsigned_abs(), fuel) } else { Ok(value.clone()) }
        };
        let off =
            shifted(self.off.num(), bits > 0, fuel)?.div_floor(&shifted(self.off.den(), bits < 0, fuel)?, fuel)?;
        let off = off.ok_or(Stop::TooBig)?.add(&Int::from_i64(2));
        let (most, least) = (factor.abs().add(&off), factor.abs().sub(&off));
        let is_known = least.signum() > 0 && most <= least.add(&least);
        Ok(Size { most, bits, sign: is_known.then(|| factor.signum().cmp(&0)) })
    }
}
