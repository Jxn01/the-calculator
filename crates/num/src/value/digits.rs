//! Forms as digits.
use crate::canon::{Base, Canon, Term};
use crate::{Int, Rat, Real};
use alloc::rc::Rc;

/// Powers with a numerator and a denominator up to this size are worked out as products and roots.
const SMALL: u64 = 1 << 10;

/// The number that a form stands for; none if it contains one of which not even the digits are kept.
///
/// The recursion is as deep as forms may lie inside each other.
pub(crate) fn real_of(form: &Canon) -> Option<Real> {
    if let Some(value) = form.as_shared() {
        return Some(Real::from_rat(value.clone()));
    }
    let mut terms = form.sum_terms().iter().map(real_of_term);
    let first = terms.next()??;
    terms.try_fold(first, |sum, term| Some(sum.add(&term?)))
}

pub(crate) fn real_of_term(term: &Term) -> Option<Real> {
    let factor = Real::from_rat(term.factor.clone());
    term.powers
        .iter()
        .try_fold(factor, |product, part| Some(product.mul(&power(&real_of_base(&part.base)?, &part.exponent))))
}

pub(super) fn real_of_base(base: &Base) -> Option<Real> {
    let whole = |value: &Rc<Int>| Real::from_rat(Rat::from(Int::clone(value)));
    Some(match base {
        Base::Prime(prime) => whole(prime),
        Base::Angle(top, bottom) => Real::pi().mul(&whole(top)).mul(&whole(bottom).inv()).cos(),
        Base::Pi => Real::pi(),
        Base::Log(prime) => whole(prime).ln(),
        Base::Exp(x) => real_of(x)?.exp(),
        Base::Cos(x) => real_of(x)?.cos(),
        Base::Sin(x) => real_of(x)?.sin(),
        Base::Ln(x) => real_of(x)?.ln(),
        Base::Atan(x) => real_of(x)?.atan(),
        Base::Asin(x) => {
            let x = real_of(x)?;
            let square = Real::from_rat(Rat::from(Int::ONE)).add(&x.mul(&x).neg());
            x.mul(&square.root(2).inv()).atan()
        }
        Base::Sum(x) => real_of(x)?,
        Base::AlmostZero(_) => Real::almost_zero(),
        Base::Factorial(x) => x.digits.clone(),
        Base::Opaque(x) => x.digits()?.clone(),
    })
}

/// `base^exponent`. A negative exponent needs a base that is not zero, one that is not a whole number a base above zero.
pub(super) fn power(base: &Real, exponent: &Rc<Rat>) -> Real {
    let size = |part: &Int| part.to_i64().map(i64::unsigned_abs);
    match (size(exponent.num()), size(exponent.den())) {
        (Some(times), Some(index)) if index == 1 || times <= SMALL && index <= SMALL => {
            let base = if exponent.signum() < 0 { base.inv() } else { base.clone() };
            by_squaring(&base, times).root(index as u32)
        }
        _ => base.ln().mul(&Real::from_rat(exponent.clone())).exp(),
    }
}

fn by_squaring(base: &Real, times: u64) -> Real {
    let Some(highest) = times.checked_ilog2() else { return Real::from_rat(Rat::from(Int::ONE)) };
    (0..highest).rev().fold(base.clone(), |power, index| {
        let square = power.mul(&power);
        if times >> index & 1 == 1 { square.mul(base) } else { square }
    })
}
