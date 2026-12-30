//! Sums taken as polynomials in the pieces they are made of.
//!
//! What is found here is found by calculating with forms, so it is true whatever numbers the pieces are. An order of the products of pieces
//! only says where to look: without a good one less is found, and nothing wrong.
use super::power::raise;
use super::product::{MOST_LONG_TERMS, MOST_TERMS, multiply};
use super::{Base, Canon, Power, Term, collect, one, sorted};
use crate::{Fuel, Int, Rat, Stop};
use alloc::rc::Rc;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::slice;

/// So many times a form is multiplied out again.
const MOST_ROUNDS: usize = 16;

/// A long division may take so many steps.
const MOST_STEPS: usize = 64;

/// A root of a sum is looked for up to so many terms.
const MOST_TERMS_OF_ROOT: usize = 16;

/// Between longer numbers a common divisor takes far longer to find than a product, so sums are made without fractions.
const LONG: u64 = 1 << 12;

/// `1 + 1/x^n` is taken for `(x^n + 1) ÷ x^n` up to this `n`, and a sum of more than `n` terms always is: a power of a quotient may have been
/// multiplied out above the line, and what it is divided by has to go as well.
const LARGEST_EXPONENT: usize = 32;

impl Canon {
    /// `x` with `x · by = self`, if long division finds it. It is true even if `by` is zero.
    ///
    /// The sum of the steps times `by` has been taken away from `self`, and zero was left.
    pub(crate) fn quotient(&self, by: &Canon, fuel: &mut Fuel) -> Result<Option<Canon>, Stop> {
        fuel.spend(1)?;
        let (Some((highest, lowest)), Some((_, end))) = (by.ends(fuel)?, self.ends(fuel)?) else { return Ok(None) };
        // The factors of `by` are whole numbers without a common divisor. So those of a quotient are not longer than all numbers in `self`
        // together: its denominators divide the product of those, and its numerators stay below it for so few steps. The steps 1 + c x + c² x² and
        // so on of 1 ÷ (1 − c x) have no end.
        let longest = self.digits();
        let mut rest = self.clone();
        let mut steps = Vec::new();
        while let Some((first, _)) = rest.ends(fuel)? {
            let Some(step) = first.over(&highest, fuel)? else { return Ok(None) };
            // The lowest term of a product is the product of the lowest terms.
            let last = multiply(&step, &lowest, MOST_TERMS, fuel)?;
            if steps.len() == MOST_STEPS
                || step.factor.num().bits().max(step.factor.den().bits()) > longest
                || last.single_term().is_none_or(|last| compare(&last, &end, fuel) == Ok(Ordering::Less))
            {
                return Ok(None);
            }
            let mut terms = rest.terms();
            for term in by.terms() {
                terms.extend(multiply(&step, &term, MOST_TERMS, fuel)?.neg(fuel)?.terms());
            }
            rest = Canon::from_terms(terms, fuel)?;
            steps.push(step);
        }
        Canon::from_terms(steps, fuel).map(Some)
    }

    /// `x` with `x^k = self`, if a sum has such a root and finding it term by term works. For an even `k` it may be of either sign.
    ///
    /// The power of what is returned has been multiplied out and was equal to `self`.
    pub(super) fn exact_root(&self, k: u32, fuel: &mut Fuel) -> Result<Option<Canon>, Stop> {
        // Whatever the terms of a sum are, its k-th power has more than k of them.
        if self.len() <= k as usize || !self.may_be_power() {
            return Ok(None);
        }
        let Some((highest, lowest)) = self.ends(fuel)? else { return Ok(None) };
        let mut root = |term: Term| Ok(term.root(k, fuel)?.and_then(|root| root.single_term()));
        let (Some(first), Some(last)) = (root(highest)?, root(lowest)?) else { return Ok(None) };
        // (x + y)^k begins with x^k + k x^(k − 1) y.
        let before = Canon::from_sorted(vec![first.clone()]).power(i64::from(k) - 1, fuel)?;
        let Some(slope) = before.scale(&Int::from_i64(i64::from(k)).into(), fuel)?.single_term() else {
            return Ok(None);
        };
        let mut root = Canon::from_sorted(vec![first]);
        for _ in 1..MOST_TERMS_OF_ROOT {
            let Some(power) = root.power_multiplied_out(u64::from(k), MOST_TERMS, fuel)? else { return Ok(None) };
            let rest = self.plus(&power.neg(fuel)?, fuel)?;
            let Some((next, _)) = rest.ends(fuel)? else { return Ok(Some(root)) };
            let Some(next) = next.over(&slope, fuel)? else { return Ok(None) };
            if compare(&next, &last, fuel)? == Ordering::Less {
                return Ok(None);
            }
            root = root.plus(&Canon::from_sorted(vec![next]), fuel)?;
        }
        Ok(None)
    }

    /// `(x, n)` with `x^n = self` for an `n` as large as these indices make it. If they are odd, `x` has the sign of `self`.
    pub(super) fn roots(&self, indices: &[u32], fuel: &mut Fuel) -> Result<(Canon, i64), Stop> {
        let (mut root, mut times) = (self.clone(), 1);
        for &k in indices {
            loop {
                match root.exact_root(k, fuel) {
                    Ok(Some(next)) => (root, times) = (next, times * i64::from(k)),
                    // Then nobody sees whether there is one.
                    Ok(None) | Err(Stop::TooBig) => break,
                    Err(stop) => return Err(stop),
                }
            }
        }
        Ok((root, times))
    }

    /// `(t, x)` with `t · x = self` for a sum: a term `t` above zero and a sum `x` whose factors are whole numbers without a common divisor,
    /// and whose terms have no base in common that is above zero whatever the number is.
    pub(crate) fn split(&self, fuel: &mut Fuel) -> Result<(Term, Canon), Stop> {
        let (factor, mut sum) = self.primitive(fuel)?;
        let mut common = sum.common(|power| power.base.is_positive(), fuel)?;
        if !common.powers.is_empty() {
            sum = sum.over(&common, MOST_TERMS, fuel)?;
        }
        common.factor = factor.into();
        Ok((common, sum))
    }

    /// What all terms have in common of the powers that are wanted.
    fn common(&self, is_wanted: fn(&Power) -> bool, fuel: &mut Fuel) -> Result<Term, Stop> {
        let mut common: Option<Vec<Power>> = None;
        let most = LARGEST_EXPONENT.max(self.sum_terms().len());
        for term in self.sum_terms() {
            let powers: Vec<Power> = term.powers.iter().filter(|power| is_wanted(power)).cloned().collect();
            common = Some(match common {
                None => powers,
                Some(common) => lower_powers(&common, &powers, most, fuel)?,
            });
        }
        Ok(Term { factor: one(), powers: common.unwrap_or_default() })
    }

    /// `self ÷ divisor`, term by term.
    fn over(&self, divisor: &Term, most: usize, fuel: &mut Fuel) -> Result<Canon, Stop> {
        let inverse = divisor.inverse(fuel)?;
        let mut terms = Vec::new();
        for term in self.terms() {
            terms.extend(multiply(&term, &inverse, most, fuel)?.terms());
        }
        Ok(Canon::up_to(most.max(super::MOST_TERMS), collect(terms, fuel)?).unwrap_or_else(|| Canon::opaque(None)))
    }

    /// The form multiplied out, times its denominators and without what all its terms have in common and is not zero. It is zero only if the
    /// number itself is.
    pub(crate) fn cleared(&self, fuel: &mut Fuel) -> Result<Canon, Stop> {
        self.cleared_of(&mut Vec::new(), fuel)
    }

    /// The same. The number is what comes out times everything that is added to `factors`, none of which is zero.
    pub(crate) fn cleared_of(&self, factors: &mut Vec<Term>, fuel: &mut Fuel) -> Result<Canon, Stop> {
        let mut form = self.clone();
        // Multiplying out can bring up denominators from deeper down.
        for _ in 0..MOST_ROUNDS {
            fuel.spend(1)?;
            let mut common = form.common(|power| power.exponent.signum() < 0 || power.is_positive(), fuel)?;
            if let Some(term) = form.sum_terms().iter().find(|term| term.factor.den().bits() > LONG) {
                common.factor = Rat::from(term.factor.den().clone()).pow(-1, fuel)?.ok_or(Stop::TooBig)?.into();
            }
            let next = form.over(&common, MOST_LONG_TERMS, fuel)?;
            if next == form {
                break;
            }
            form = next;
            factors.push(common);
        }
        Ok(form)
    }

    /// The highest and the lowest term; none for zero.
    fn ends(&self, fuel: &mut Fuel) -> Result<Option<(Term, Term)>, Stop> {
        let terms = self.terms();
        let Some(first) = terms.first() else { return Ok(None) };
        let (mut highest, mut lowest) = (first, first);
        for term in &terms {
            if compare(term, highest, fuel)? == Ordering::Greater {
                highest = term;
            }
            if compare(term, lowest, fuel)? == Ordering::Less {
                lowest = term;
            }
        }
        Ok(Some((highest.clone(), lowest.clone())))
    }

    /// The only term, where a fraction is one too.
    fn single_term(&self) -> Option<Term> {
        let mut terms = self.terms();
        if terms.len() == 1 { terms.pop() } else { None }
    }
}

impl Term {
    /// `1 ÷ self`, where no base may be zero unless it cancels.
    fn inverse(&self, fuel: &mut Fuel) -> Result<Term, Stop> {
        let factor = self.factor.pow(-1, fuel)?.ok_or(Stop::TooBig)?;
        Ok(Term { factor: factor.into(), powers: raise(self.powers.clone(), &Int::from_i64(-1).into(), fuel)? })
    }

    /// `self ÷ other`, if that is one term. It has no new negative exponents but for bases that are certainly not zero.
    fn over(&self, other: &Term, fuel: &mut Fuel) -> Result<Option<Term>, Stop> {
        let Some(quotient) = multiply(self, &other.inverse(fuel)?, MOST_TERMS, fuel)?.single_term() else {
            return Ok(None);
        };
        let is_known = |power: &Power| {
            power.base.is_positive() || power.exponent.signum() > 0 || {
                let same = self.powers.iter().find(|own| own.base == power.base);
                same.is_some_and(|own| own.exponent.signum() < 0)
            }
        };
        Ok(quotient.powers.iter().all(is_known).then_some(quotient))
    }
}

/// What two products have in common. A base that one of them lacks has the exponent 0 there, and is left alone from the exponent `most` on.
fn lower_powers(a: &[Power], b: &[Power], most: usize, fuel: &mut Fuel) -> Result<Vec<Power>, Stop> {
    let mut lower = Vec::new();
    for (own, others, is_first) in [(a, b, true), (b, a, false)] {
        for power in own {
            let is_same = |other: &&Power| match (&power.base, &other.base) {
                (Base::Exp(_), Base::Exp(_)) => true,
                (base, other) => base == other,
            };
            let other = others.iter().find(is_same);
            let order = compare_powers(slice::from_ref(power), other.map_or(&[], slice::from_ref), fuel)?;
            let is_lower = match other {
                Some(_) => order == Ordering::Less || is_first && order == Ordering::Equal,
                None => order == Ordering::Less && power.is_near_one(most, fuel)?,
            };
            if is_lower {
                lower.push(power.clone());
            }
        }
    }
    Ok(sorted(lower, Power::cmp))
}

impl Power {
    /// Whether the exponent is below `most`. `ln(1 + e^(−3000))` is known to be above zero, but `ln(e^3000 + 1) − 3000` is not.
    fn is_near_one(&self, most: usize, fuel: &mut Fuel) -> Result<bool, Stop> {
        let exponent = match &self.base {
            Base::Exp(x) => x.as_rat(),
            _ => Some(&*self.exponent),
        };
        let Some(exponent) = exponent else { return Ok(false) };
        Ok(exponent.abs().floor(fuel)?.to_i64().is_some_and(|size| size < most as i64))
    }
}

/// An order of products that stays the same when both are multiplied by a third one. The exponent of the first base in which they differ
/// decides, and for `e^x` and `e^y` the first term in which `x` and `y` differ.
///
/// Roots and angles come last: `√2 · √2` is a fraction, and then nothing is left of them to compare.
fn compare(a: &Term, b: &Term, fuel: &mut Fuel) -> Result<Ordering, Stop> {
    let split =
        |term: &Term| term.powers.partition_point(|power| matches!(power.base, Base::Prime(_) | Base::Angle(..)));
    let ((first, rest), (second, other)) = (a.powers.split_at(split(a)), b.powers.split_at(split(b)));
    Ok(compare_powers(rest, other, fuel)?.then(compare_powers(first, second, fuel)?))
}

fn compare_powers(a: &[Power], b: &[Power], fuel: &mut Fuel) -> Result<Ordering, Stop> {
    let zero = Rc::new(Int::ZERO.into());
    let (mut left, mut right) = (a.iter().peekable(), b.iter().peekable());
    loop {
        fuel.spend(1)?;
        let base = match (left.peek(), right.peek()) {
            (None, None) => return Ok(Ordering::Equal),
            (Some(x), None) | (None, Some(x)) => &x.base,
            (Some(x), Some(y)) => (&x.base).min(&y.base),
        };
        let order = if let Base::Exp(_) = base {
            let exponent = |power: Option<&Power>| match power {
                Some(Power { base: Base::Exp(x), .. }) => x.clone(),
                _ => Canon::whole(0),
            };
            let is_exp = |power: &&Power| matches!(power.base, Base::Exp(_));
            let (x, y) = (exponent(left.next_if(is_exp)), exponent(right.next_if(is_exp)));
            let difference = x.sub(&y, fuel)?;
            match difference.is_zero() {
                true => Ordering::Equal,
                false if difference.starts_negative() => Ordering::Less,
                false => Ordering::Greater,
            }
        } else {
            let is_this = |power: &&Power| power.base == *base;
            let (x, y) = (left.next_if(is_this), right.next_if(is_this));
            let exponent = |power: Option<&Power>| power.map_or(&zero, |power| &power.exponent).clone();
            exponent(x).sub(&exponent(y), fuel)?.signum().cmp(&0)
        };
        if order != Ordering::Equal {
            return Ok(order);
        }
    }
}
