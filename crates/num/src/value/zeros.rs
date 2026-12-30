//! Zeros that a form does not show at first, because one number stands in it in two ways.
//!
//! | The number is zero if | because |
//! |---|---|
//! | the form is, once all its denominators and all powers in it are multiplied out | nothing it is multiplied by is zero |
//! | it is with `f(x)` for `f(y)`, where `y − x` is zero | they are the same number |
//! | it is with the cosine or sine of `x + q π` for that of `y`, where `y − x − q π` is zero | they are the same number |
//! | `e` to its power is 1 | only `e^0` is |
//! | it is `x − y`, both have the same sign, and `ln(x ÷ y)` is zero | only `ln 1` is |
//! | nothing is left once its roots are put together | that is the same number |
use super::digits::real_of;
use super::functions::simple_part_of_pi;
use super::signs::sign_of;
use super::{LAST_LOOK, Yes};
use crate::canon::{Base, Canon, Power, Term};
use crate::{Fuel, Int, Rat, Sign, Stop};
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;

/// So many times a form is changed before the search for a zero ends.
const MOST_ROUNDS: usize = 12;

/// Terms whose quotient has more binary digits than this are of such different size that nothing cancels.
const LONGEST_RATIO: i64 = 1 << 12;

/// Whether the number is found to be zero. If not, it may still be.
pub(crate) fn is_hidden_zero(number: &Canon, fuel: &mut Fuel) -> Result<bool, Stop> {
    let mut form = number.cleared(fuel)?;
    for _ in 0..MOST_ROUNDS {
        if form.is_zero() {
            return Ok(true);
        }
        let has = |is_one: fn(&Base) -> bool| form.sum_terms().iter().any(|term| term.only_base().is_some_and(is_one));
        let next = if let Some(next) = with_one_for_two(&form, fuel)? {
            next
        } else if has(|base| matches!(base, Base::Ln(_))) {
            form.primitive(fuel)?.1.exp(fuel)?.sub(&Canon::whole(1), fuel)?
        } else if let Some(next) = logarithm_of_quotient(&form, fuel)? {
            next
        } else {
            // Logarithms of whole numbers can also cancel if two of the numbers have a factor in common that is too large to be found.
            let is_one =
                has(|base| matches!(base, Base::Log(_))) && form.primitive(fuel)?.1.exp(fuel)? == Canon::whole(1);
            return Ok(is_one || number.is_zero_in_plain_roots(fuel));
        };
        form = next.cleared(fuel)?;
    }
    Ok(false)
}

/// The form with one argument written like another one, if the two differ in nothing that matters.
fn with_one_for_two(form: &Canon, fuel: &mut Fuel) -> Result<Option<Canon>, Stop> {
    let mut arguments = vec![Canon::whole(0)];
    for Power { base, .. } in form.sum_terms().iter().flat_map(|term| &term.powers) {
        let (Base::Exp(y) | Base::Cos(y) | Base::Sin(y) | Base::Atan(y) | Base::Asin(y)) = base else { continue };
        if arguments.contains(y) {
            continue;
        }
        for x in &arguments {
            let (mut x, mut difference) = (x.clone(), y.sub(x, fuel)?);
            let Some(real) = real_of(&difference) else { continue };
            if matches!(base, Base::Cos(_) | Base::Sin(_))
                && let Some(turn) = simple_part_of_pi(&real, fuel)?
            {
                difference = difference.sub(&turn, fuel)?;
                x = x.add(&turn, fuel)?;
            }
            if is_zero(&difference, fuel)? {
                let new = match base {
                    Base::Exp(_) => x.exp(fuel)?,
                    Base::Atan(_) => x.atan(fuel)?,
                    Base::Asin(_) => x.asin(fuel)?,
                    Base::Cos(_) => x.direction(fuel)?.cos,
                    _ => x.direction(fuel)?.sin,
                };
                return replaced(form, base, &new, fuel).map(Some);
            }
        }
        arguments.extend([y.clone(), y.neg(fuel)?]);
    }
    Ok(None)
}

/// The same number, where two terms that could cancel have the same power of `e`: `3 e^(n ln 3)` is `e^((n + 1) ln 3)`, and what is multiplied out
/// in one factor may be in the exponent of the other term.
pub(super) fn with_powers_alike(mut form: Canon, fuel: &mut Fuel) -> Result<Canon, Stop> {
    loop {
        let mut known: Vec<Term> = Vec::new();
        let mut terms = Vec::new();
        for term in form.terms() {
            let mut others = known.iter();
            loop {
                let Some(other) = others.next() else {
                    known.push(term.clone());
                    terms.push(term);
                    break;
                };
                let x = argument_of_e(&term).sub(&argument_of_e(other), fuel)?;
                if let Some(ratio) = quotient_of_powers(&x, &term.factor, &other.factor, fuel)? {
                    if x.is_zero() {
                        terms.push(term);
                    } else {
                        let power = Canon::from(Base::Exp(x.neg(fuel)?)).scale(&ratio, fuel)?;
                        terms.extend(power.mul(&term.into(), fuel)?.terms());
                    }
                    break;
                }
            }
        }
        let next = Canon::from_terms(terms, fuel)?;
        // What is left of two terms can cancel with a third one.
        if next.len() >= form.len() {
            return Ok(next);
        }
        form = next;
    }
}

/// `x` for the power `e^x` in a term, or 0. A term has no more than one of these, and its exponent is always 1.
fn argument_of_e(term: &Term) -> Canon {
    let argument = |power: &Power| if let Base::Exp(x) = &power.base { Some(x.clone()) } else { None };
    term.powers.iter().find_map(argument).unwrap_or_else(|| Canon::whole(0))
}

/// `e^x`, if it is a fraction and `a e^x` can have something in common with `b`. For that they must be of about the same size, and `e^x` is no
/// longer than both together.
fn quotient_of_powers(x: &Canon, a: &Rat, b: &Rat, fuel: &mut Fuel) -> Result<Option<Rat>, Stop> {
    let mut product = Rat::from(Int::ONE);
    let (mut size, mut left) = (0, LONGEST_RATIO);
    for (whole, sign) in [(a.num(), 1), (a.den(), -1), (b.num(), -1), (b.den(), 1)] {
        size += sign * whole.bits() as i64;
        left += whole.bits() as i64;
    }
    for term in x.terms() {
        let (Some(Base::Log(prime)), Some(times)) = (term.only_base(), term.factor.to_int().and_then(Int::to_i64))
        else {
            return Ok(None);
        };
        let bits = i64::try_from(prime.bits_of_power(times.unsigned_abs(), fuel)?).unwrap_or(i64::MAX);
        if bits > left {
            return Ok(None);
        }
        left -= bits;
        size += bits * times.signum();
        product = product.mul(&Rat::from(Int::clone(prime)).pow(times, fuel)?.ok_or(Stop::TooBig)?, fuel)?;
    }
    Ok((size.abs() <= LONGEST_RATIO).then_some(product))
}

fn is_zero(form: &Canon, fuel: &mut Fuel) -> Result<bool, Stop> {
    let Some(real) = real_of(form) else { return Ok(false) };
    Ok(matches!(sign_of(form, &real, fuel)?, Yes(Ordering::Equal)))
}

/// The form with `new` for `old`.
fn replaced(form: &Canon, old: &Base, new: &Canon, fuel: &mut Fuel) -> Result<Canon, Stop> {
    let mut result = Canon::whole(0);
    for mut term in form.terms() {
        let power = match term.powers.iter().position(|power| power.base == *old) {
            Some(place) => new.power_of_positive(&term.powers.remove(place).exponent, fuel)?,
            None => Canon::whole(1),
        };
        result = result.add(&power.mul(&term.into(), fuel)?, fuel)?;
    }
    Ok(result)
}

/// `ln(x ÷ y)` for a form `x − y`, where all terms of `x` have the same root or the same power of `e`.
fn logarithm_of_quotient(form: &Canon, fuel: &mut Fuel) -> Result<Option<Canon>, Stop> {
    let powers = form.sum_terms().iter().flat_map(|term| &term.powers);
    let wanted = powers.filter(|power| matches!(power.base, Base::Exp(_)) || power.exponent.to_int().is_none());
    // The longest one is the one that is something shorter in other words.
    let Some(common) = wanted.max_by_key(|power| power.base.inner().map_or(0, Canon::cost)) else { return Ok(None) };
    let mut x = Canon::whole(0);
    for term in form.terms().into_iter().filter(|term| term.powers.contains(common)) {
        x = x.add(&term.into(), fuel)?;
    }
    let y = x.sub(form, fuel)?;
    let (Some(a), Some(b)) = (real_of(&x), real_of(&y)) else { return Ok(None) };
    if a.mul(&b).sign_within(LAST_LOOK, fuel)? != Some(Sign::Positive) {
        return Ok(None);
    }
    x.mul(&y.inverse(fuel)?, fuel)?.ln(fuel).map(Some)
}
