//! The sign of a number: by its digits as long as they show one, by the first terms of power series if something in it is tiny or long, and by
//! its form.
//!
//! | The form shows the sign of | when |
//! |---|---|
//! | a product | every factor has a sign that is known: it is above zero whatever it is, or an even power of a number that is not zero, or its sign is found in the same way |
//! | a sum | all terms have the same known sign |
//! | `x − y`, both of them products without the logarithm of anything but a whole number | `ln(x ÷ y)` has one, and it is the same |
//! | a sum of n such products | one is more than e^n times as large as any other, and it has the sign of that one |
//! | `atan x`, `asin x` | `x` has one, and it is the same |
//! | `ln x` | `x − 1` has one, and it is the same |
//! | `sin x` | `x` has one and lies between −3 and 3, and it is the same |
//!
//! None of this says that a number is zero, except that `x − y` is when `ln(x ÷ y)` is.
use super::digits::{real_of, real_of_base, real_of_term};
use super::zeros::{is_hidden_zero, with_powers_alike};
use super::{Known, LAST_LOOK};
use crate::bound::MOST_DIGITS;
use crate::canon::{Base, Canon, Power, Term};
use crate::real::FIRST_LOOK;
use crate::{CALL, Fuel, Int, Rat, Real, Sign, Stop};
use Known::{Unknown, Yes};
use alloc::vec::Vec;
use core::cmp::Ordering;

/// What it may cost to see that a number has digits at all.
const MOST_FOR_LOOK: u64 = CALL << 19;

/// What it may cost to find the first digit of a number whose sign is known without it.
pub(super) const MOST_FOR_DIGIT: u64 = 1 << 31;

/// What the search for a hidden zero may cost.
const MOST_FOR_ZEROS: u64 = CALL << 21;

/// What the first terms of power series may cost where nothing is set aside for them.
const MOST_FOR_SERIES: u64 = CALL << 20;

/// So many searches may lie inside each other. A question that leads back to itself, by whatever way, ends here; no answer has needed more
/// than three.
const DEEPEST: u8 = 8;

fn ordering(sign: Sign) -> Ordering {
    match sign {
        Sign::Negative => Ordering::Less,
        Sign::Positive => Ordering::Greater,
    }
}

/// The sign, if the first digits show it. Of e^(10^20) no digit can be had, and that is no reason to stop: it is above zero all the same.
fn at_first_look(real: &Real, fuel: &mut Fuel) -> Result<Option<Sign>, Stop> {
    match real.sign_at_first_look(fuel) {
        Err(Stop::TooBig) => Ok(None),
        sign => sign,
    }
}

/// The sign and closer digits by the first terms of series, where the first digits do not show it.
fn by_series(real: &Real, fuel: &mut Fuel) -> Result<Option<(Sign, Real)>, Stop> {
    let mut found = None;
    if at_first_look(real, fuel)?.is_none() {
        searched_aside(fuel, &mut |fuel| {
            found = real.by_series(fuel)?;
            Ok(found.is_some())
        })?;
    }
    Ok(found)
}

/// Digits that cost less, for a number that is much smaller than what it is made of.
pub(super) fn closer(form: &Canon, real: &Real, fuel: &mut Fuel) -> Result<Option<Real>, Stop> {
    if form.as_rat().is_some() {
        return Ok(None);
    }
    let has_digits = match real.sign_at_first_look(fuel) {
        Err(Stop::TooBig) => false,
        sign if sign?.is_some() => return Ok(None),
        _ => true,
    };
    if let Some((_, real)) = by_series(real, fuel)? {
        return Ok(Some(real));
    }
    if !has_digits {
        return Ok(None);
    }
    let Some((_, real)) = as_product(form, false, fuel)? else { return Ok(None) };
    // Of some powers no digit can be had.
    let has_digits = searched(MOST_FOR_LOOK, fuel, &mut |fuel| real.sign_at_first_look(fuel).map(|_| true))?;
    Ok(has_digits.then_some(real))
}

/// The side of zero on which a number with this form and these digits lies, for a decision: there may be no digit to follow the sign.
pub(super) fn side_of(form: &Canon, real: &Real, fuel: &mut Fuel) -> Result<Known<Ordering>, Stop> {
    sign(form, real, true, fuel)
}

/// The sign of a number with this form and these digits, or whether it is zero.
pub(super) fn sign_of(form: &Canon, real: &Real, fuel: &mut Fuel) -> Result<Known<Ordering>, Stop> {
    sign(form, real, false, fuel)
}

/// The recursion is as deep as forms may lie inside each other.
fn sign(form: &Canon, real: &Real, is_enough: bool, fuel: &mut Fuel) -> Result<Known<Ordering>, Stop> {
    fuel.spend(1)?;
    if let Some(value) = form.as_rat() {
        return Ok(Yes(value.signum().cmp(&0)));
    }
    if let Some(sign) = at_first_look(real, fuel)? {
        return Ok(Yes(ordering(sign)));
    }
    let terms = form.sum_terms();
    if !(terms.len() == 1 && is_product_of_seen(&terms[0], fuel)?)
        && let Some((sign, _)) = by_series(real, fuel)?
    {
        return Ok(Yes(ordering(sign)));
    }
    let signs = signs_of(terms, fuel)?;
    if let Some([first, others @ ..]) = signs.as_deref()
        && others.iter().all(|sign| sign == first)
    {
        return Ok(Yes(ordering(*first)));
    }
    // `e^x − 1` is on the same side as `x`. Where `x` is a sum of logarithms there is no root in it, and no power of a sum that is not needed;
    // often it is a fraction.
    let is_logarithm = |power: &Power| matches!(power.base, Base::Ln(_) | Base::Log(_));
    if is_enough
        && form.sum_terms().iter().flat_map(|term| &term.powers).any(is_logarithm)
        && let Some((sign, _)) = as_product(form, true, fuel)?
    {
        return Ok(Yes(sign));
    }
    // Two powers of e are compared by their exponents, and a fraction is itself times e^0.
    let is_exponential = |term: &Term| term.powers.is_empty() || matches!(term.only_base(), Some(Base::Exp(_)));
    if terms.len() == 2
        && terms.iter().all(is_exponential)
        && let Some(sign) = sign_of_powers(terms, signs.as_deref(), fuel)?
    {
        return Ok(Yes(sign));
    }
    if let Some((sign, _)) = as_product(form, false, fuel)? {
        return Ok(Yes(sign));
    }
    let shown = |bits, fuel: &mut Fuel| -> Result<_, Stop> { Ok(real.sign_within(bits, fuel)?.map(ordering)) };
    let first = match shown(FIRST_LOOK, fuel) {
        // Two powers may be too long for any digit, and yet one is seen to be larger than the other.
        Err(Stop::TooBig) => Some(sign_of_powers(terms, signs.as_deref(), fuel)?.ok_or(Stop::TooBig)?),
        sign => sign?,
    };
    if let Some(sign) = first {
        return Ok(Yes(sign));
    }
    if let Some(bits) = form.separation(fuel)?
        && bits < MOST_DIGITS
    {
        // Without a sign the size is at most 2^(1 − (bits + 2)), which is below the bound of 2^−bits.
        return Ok(Yes(shown(bits as i64 + 2, fuel)?.unwrap_or(Ordering::Equal)));
    }
    if let Some(sign) = shown(LAST_LOOK, fuel)? {
        return Ok(Yes(sign));
    }
    // This finds zeros only, so it comes when digits have found nothing else. Whoever looks for a zero around this one has no more to spend than
    // one such search, and the logarithms of sums can cost all of it.
    if searched(MOST_FOR_ZEROS, fuel, &mut |fuel| is_hidden_zero(form, fuel))? {
        return Ok(Yes(Ordering::Equal));
    }
    Ok(sign_of_powers(terms, signs.as_deref(), fuel)?.map_or(Unknown, Yes))
}

/// The sign of a number and its digits, if what is left of it times its denominators has a sign that is easy to see.
///
/// Whatever is on both sides cancels in that: of `A ÷ B − p ÷ q` remains `q A − p B`. And nothing cancels in the product of what remains and one
/// over the denominators, so its digits cost next to nothing however small the number is, unless a denominator is itself such a difference.
///
/// For a form that `is_logarithm` this is said of `e^x − 1`, where `x` is the form without what all its terms have in common, as π is in
/// `π ln x − π ln y`.
pub(super) fn as_product(form: &Canon, is_logarithm: bool, fuel: &mut Fuel) -> Result<Option<(Ordering, Real)>, Stop> {
    let mut product = None;
    searched(MOST_FOR_ZEROS, fuel, &mut |fuel| {
        let power;
        let form = if is_logarithm {
            power = form.split(fuel)?.1.exp(fuel)?.sub(&Canon::whole(1), fuel)?;
            &power
        } else {
            form
        };
        product = multiplied_out(form, is_logarithm, fuel)?;
        Ok(product.is_some())
    })?;
    Ok(product)
}

fn multiplied_out(form: &Canon, is_logarithm: bool, fuel: &mut Fuel) -> Result<Option<(Ordering, Real)>, Stop> {
    let mut factors = Vec::new();
    let form = with_powers_alike(form.cleared_of(&mut factors, fuel)?, fuel)?;
    let Some(mut product) = real_of(&form) else { return Ok(None) };
    if form.is_zero() {
        return Ok(Some((Ordering::Equal, product)));
    }
    let signs = signs_of(&form.terms(), fuel)?.unwrap_or_default();
    let sign = match signs.first() {
        Some(first) if signs.iter().all(|sign| sign == first) => Some(ordering(*first)),
        _ => match product.sign_at_first_look(fuel) {
            // A term too close to zero for any digit may be seen to weigh less than another one. For a logarithm this would go round in circles.
            Err(Stop::TooBig) if !is_logarithm => sign_of_powers(&form.terms(), Some(&signs), fuel)?,
            Err(Stop::TooBig) => None,
            sign => sign?.map(ordering),
        },
    };
    let Some(mut sign) = sign else { return Ok(None) };
    for factor in &factors {
        let (Some(other), Some(real)) = (sign_of_term(factor, fuel)?, real_of_term(factor)) else { return Ok(None) };
        if other == Sign::Negative {
            sign = sign.reverse();
        }
        product = product.mul(&real);
    }
    Ok(Some((sign, product)))
}

/// Whether a search finds something with no more than `most`. That is the same for every budget: where less is left and the search needs all of
/// it, there is no answer but that the budget is too small.
pub(super) fn searched(
    most: u64,
    fuel: &mut Fuel,
    search: &mut dyn FnMut(&mut Fuel) -> Result<bool, Stop>,
) -> Result<bool, Stop> {
    if fuel.depth() == DEEPEST {
        return Ok(false);
    }
    let mut part = fuel.part(most);
    let given = part.left();
    let found = search(&mut part);
    fuel.spend(given - part.left())?;
    if given < most && found == Err(Stop::Budget) { Err(Stop::Budget) } else { Ok(found == Ok(true)) }
}

/// The same for a search that may take all that is set aside, once for all of a piece of work.
fn searched_aside(fuel: &mut Fuel, search: &mut dyn FnMut(&mut Fuel) -> Result<bool, Stop>) -> Result<bool, Stop> {
    let Some(trail) = fuel.trail() else { return searched(MOST_FOR_SERIES, fuel, search) };
    // Another one inside this one gets nothing.
    let (aside, before) = (trail.aside.replace(0), fuel.left());
    let found = searched(aside, fuel, search);
    trail.aside.set(aside.saturating_sub(before - fuel.left()));
    found
}

/// The sign of n terms without the logarithm of anything but a whole number, if there are two of them, however close to each other they are, or if
/// one is more than e^n times as large as any other, and so larger than all others together.
fn sign_of_powers(terms: &[Term], signs: Option<&[Sign]>, fuel: &mut Fuel) -> Result<Option<Ordering>, Stop> {
    if let [first, second] = terms
        && first.powers.is_empty()
        && first.factor.abs() == second.factor.abs()
        && let Some(Base::Cos(_) | Base::Sin(_) | Base::Atan(_) | Base::Asin(_)) = second.only_base()
    {
        // The sign of `ln x` is that of `x − 1`, which is what is asked.
        return Ok(None);
    }
    let signed = || terms.iter().zip(signs.unwrap_or_default());
    let Some((mut largest, sign)) = signed().next() else { return Ok(None) };
    let mut found = ordering(*sign);
    // The difference of two logarithms may be searched twice in vain, for a product and for a zero, before its own logarithms are asked.
    let is_known = searched(3 * MOST_FOR_ZEROS, fuel, &mut |fuel| {
        // The signs of two are different, so the larger one has that of their sum. Of more, the largest one is looked for first, and then
        // whether it is far enough from the others.
        for distance in [0, terms.len() as i64].into_iter().take(terms.len() - 1) {
            for (term, sign) in signed() {
                if core::ptr::eq(term, largest) {
                    continue;
                }
                let quotient = logarithm_of(largest, fuel)?.sub(&logarithm_of(term, fuel)?, fuel)?;
                match sign_of_form(&quotient.sub(&Canon::whole(distance), fuel)?, fuel)? {
                    Yes(Ordering::Greater) => {}
                    Yes(Ordering::Less) if distance == 0 => (largest, found) = (term, ordering(*sign)),
                    Yes(Ordering::Equal) if terms.len() == 2 => found = Ordering::Equal,
                    _ => return Ok(false),
                }
            }
        }
        Ok(true)
    })?;
    Ok(is_known.then_some(found))
}

/// The sign of a number of which only the form is there, such as the logarithm of a quotient.
fn sign_of_form(form: &Canon, fuel: &mut Fuel) -> Result<Known<Ordering>, Stop> {
    // The closer a quotient is to 1, the smaller is the factor that all terms of its logarithm have in common.
    let (_, form) = form.primitive(fuel)?;
    let Some(real) = real_of(&form) else { return Ok(Unknown) };
    Ok(match side_of(&form, &real, fuel)? {
        // It is hardly ever closer to zero than its numbers are long.
        Unknown => {
            real.sign_within(LAST_LOOK + form.digits() as i64, fuel)?.map_or(Unknown, |sign| Yes(ordering(sign)))
        }
        sign => sign,
    })
}

/// The logarithm of the size of a term. It is too much if a base may be on either side of zero, or has no logarithm. To ask for the logarithm of
/// a logarithm would go round in circles.
fn logarithm_of(term: &Term, fuel: &mut Fuel) -> Result<Canon, Stop> {
    let mut sum = Canon::from(term.factor.abs()).ln(fuel)?;
    for Power { base, exponent } in &term.powers {
        if matches!(base, Base::Ln(_) | Base::AlmostZero(_) | Base::Opaque(_)) {
            return Err(Stop::TooBig);
        }
        let mut size = Canon::from(base.clone());
        if !base.is_positive() && sign_of_base(base, fuel)?.ok_or(Stop::TooBig)? == Sign::Negative {
            size = size.neg(fuel)?;
        }
        sum = sum.add(&size.ln(fuel)?.scale(exponent, fuel)?, fuel)?;
    }
    Ok(sum)
}

/// The signs of all terms, if they are all known.
fn signs_of(terms: &[Term], fuel: &mut Fuel) -> Result<Option<Vec<Sign>>, Stop> {
    let mut signs = Vec::with_capacity(terms.len());
    for term in terms {
        let Some(sign) = sign_of_term(term, fuel)? else { return Ok(None) };
        signs.push(sign);
    }
    Ok(Some(signs))
}

/// The sign of a term that is certainly not zero; none if that is not known.
fn sign_of_term(term: &Term, fuel: &mut Fuel) -> Result<Option<Sign>, Stop> {
    let mut is_negative = term.factor.signum() < 0;
    for power in &term.powers {
        let is_even = power.exponent.to_int().is_some_and(Int::is_even);
        // A negative exponent is given only to what is not zero.
        if power.is_positive() || is_even && power.exponent.signum() < 0 {
            continue;
        }
        let Some(sign) = sign_of_base(&power.base, fuel)? else { return Ok(None) };
        is_negative ^= sign == Sign::Negative && !is_even;
    }
    Ok(Some(if is_negative { Sign::Negative } else { Sign::Positive }))
}

/// Whether the sign of a term costs next to nothing.
fn is_product_of_seen(term: &Term, fuel: &mut Fuel) -> Result<bool, Stop> {
    for power in term.powers.iter().filter(|power| !power.is_positive()) {
        let Some(real) = real_of_base(&power.base) else { return Ok(false) };
        if at_first_look(&real, fuel)?.is_none() {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The same for a base that can be of either sign.
fn sign_of_base(base: &Base, fuel: &mut Fuel) -> Result<Option<Sign>, Stop> {
    let Some(real) = real_of_base(base) else { return Ok(None) };
    if let Some(sign) = at_first_look(&real, fuel)? {
        return Ok(Some(sign));
    }
    let argument = match base {
        Base::Sum(x) | Base::Atan(x) | Base::Asin(x) => Some(x.clone()),
        Base::Ln(x) => Some(x.sub(&Canon::whole(1), fuel)?),
        Base::Sin(x) if is_within_three(x, fuel)? => Some(x.clone()),
        _ => None,
    };
    if let Some(argument) = argument
        && let Some(real) = real_of(&argument)
    {
        match sign_of(&argument, &real, fuel)? {
            Yes(Ordering::Less) => return Ok(Some(Sign::Negative)),
            Yes(Ordering::Greater) => return Ok(Some(Sign::Positive)),
            Yes(Ordering::Equal) => return Ok(None),
            Unknown => {}
        }
    }
    // As far as for a number that stands alone.
    real.sign_within(LAST_LOOK, fuel)
}

fn is_within_three(x: &Canon, fuel: &mut Fuel) -> Result<bool, Stop> {
    let Some(real) = real_of(x) else { return Ok(false) };
    let three = Real::from_rat(Rat::from(Int::from_i64(3)));
    Ok(three.add(&real).sign_within(FIRST_LOOK, fuel)? == Some(Sign::Positive)
        && three.add(&real.neg()).sign_within(FIRST_LOOK, fuel)? == Some(Sign::Positive))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_that_leads_back_to_itself_has_an_end() {
        fn ask(asked: &mut u32, fuel: &mut Fuel) -> Result<bool, Stop> {
            searched(MOST_FOR_ZEROS, fuel, &mut |fuel| {
                *asked += 1;
                ask(asked, fuel)
            })
        }
        for mut fuel in [Fuel::unlimited(), Fuel::new(1000)] {
            let mut asked = 0;
            assert_eq!(ask(&mut asked, &mut fuel), Ok(false));
            assert_eq!(asked, u32::from(DEEPEST));
        }
    }
}
