//! Numbers with everything that is known about them: an exact form and a way to any number of digits.
//!
//! **A value is called zero only when that is proven, and not zero only when its digits show it.** [`Value::sign`] asks in this order:
//!
//! 1. The exact form is a fraction: that settles it.
//! 2. The digits exclude zero: that settles it too.
//! 3. The form shows a sign, which it does for a product of numbers whose signs are known, however small they are.
//! 4. The form times its denominators is zero.
//! 5. The number is algebraic, built from fractions by roots and by the cosines of fractions of π: then it is either zero or not smaller
//!    than a bound that can be worked out, and digits beyond that bound settle it.
//! 6. A thousand digits exclude zero, counted from the point, or from the largest term if that is smaller than one. If they do not, the
//!    answer is [`Known::Unknown`].
//!
//! Every operation that needs an answer first (a division, a root, a logarithm) gives [`Outcome::CantTell`] when there is none.
pub(crate) mod digits;
pub(crate) mod functions;
mod signs;
pub(crate) mod zeros;

use crate::canon::{Base, Factorial, pay_for};
use crate::{CALL, Canon, ExactForm, Fuel, Int, Rat, Real, Stop};
use alloc::rc::Rc;
use core::cmp::Ordering;

/// A real number.
#[derive(Clone)]
pub struct Value {
    /// Two values with equal forms are equal.
    pub canon: Canon,
    /// The same number as digits.
    pub real: Real,
}

/// The answer to a question that cannot always be settled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Known<T> {
    Yes(T),
    Unknown,
}

/// What an operation comes to.
#[derive(Clone)]
pub enum Outcome {
    Val(Value),
    /// There is no such number, not even a complex one: `1 ÷ 0`, `ln 0`, `tan(π/2)`.
    Undefined,
    /// There may be a value or not, and nothing here can find out: `1 ÷ x` where `x` may be zero.
    CantTell,
    /// The result is not a real number: `√(−1)`, `ln(−1)`, `asin 2`.
    NotReal,
    /// There is a value, but no way to it here: `(1/2)!`.
    NotBuilt,
}
use Known::{Unknown, Yes};
use Outcome::{CantTell, Undefined, Val};

/// Goes on with the value, or gives back whatever else it is.
macro_rules! value {
    ($outcome:expr) => {
        match $outcome {
            Outcome::Val(value) => value,
            other => return Ok(other),
        }
    };
}
use value;

/// As many as a thousand decimal digits take: 2^(1 − LAST_LOOK) is below 10^−1000.
const LAST_LOOK: i64 = 3323;

impl From<Rat> for Value {
    fn from(value: Rat) -> Value {
        Rc::new(value).into()
    }
}

impl From<Rc<Rat>> for Value {
    fn from(value: Rc<Rat>) -> Value {
        Value { canon: value.clone().into(), real: Real::from_rat(value) }
    }
}

impl From<Int> for Value {
    fn from(value: Int) -> Value {
        Rat::from(value).into()
    }
}

/// A number without a form, of which only the digits say anything. The caller vouches that it exists and is real: nothing in it is divided by
/// zero, and no root or logarithm is taken of a number below zero.
///
/// The missing form proves nothing. Such a number may be a fraction after all, so a power of a negative number to it is
/// [`Outcome::CantTell`], and it is known to be equal to its own copies only.
impl From<Real> for Value {
    fn from(real: Real) -> Value {
        Value { canon: Canon::opaque(Some(real.clone())), real }
    }
}

#[cfg(test)]
std::thread_local! {
    /// The comparison takes time, so a test that measures time does without it.
    pub(crate) static IS_COMPARED: core::cell::Cell<bool> = const { core::cell::Cell::new(true) };
}

/// Whether the form agrees with the digits as far as that is cheap to see. Where it does not, the form proves things about another number.
pub(crate) fn is_one_number(form: &Canon, real: &Real) -> bool {
    const DIGITS: i64 = 300;
    const SMALLEST: i64 = 1 << 12;
    #[cfg(test)]
    if !IS_COMPARED.get() {
        return true;
    }
    Real::without_trace(&mut Fuel::new(4096 * CALL), |fuel| {
        let Some(own) = digits::real_of(form) else { return true };
        let Ok(Some(highest)) = own.msb(-SMALLEST, fuel) else { return true };
        !matches!(own.add(&real.neg()).sign_within(DIGITS - highest, fuel), Ok(Some(_)))
    })
}

impl Value {
    pub fn pi() -> Value {
        Value { canon: Canon::pi(), real: Real::pi() }
    }

    /// Puts both halves together. A form too large to be written out is no reason to stop: the digits remain.
    fn new(canon: Result<Canon, Stop>, real: Real) -> Result<Value, Stop> {
        let canon = match canon {
            Err(Stop::TooBig) => return Ok(real.into()),
            other => other?,
        };
        Ok(if canon.is_lost() { real.into() } else { Value::of(canon, real) })
    }

    /// A fraction is its own digits.
    pub(crate) fn of(canon: Canon, real: Real) -> Value {
        match canon.as_shared() {
            Some(value) => Value::from(value.clone()),
            None => {
                debug_assert!(is_one_number(&canon, &real), "the form and the digits are two numbers");
                Value { canon, real }
            }
        }
    }

    /// The value, if its form is a fraction. A number without one may still be equal to a fraction, which [`Value::is_zero`] of the
    /// difference finds out.
    pub fn as_rat(&self) -> Option<&Rat> {
        self.canon.as_rat()
    }

    /// The same, to be shared: a copy of it costs next to nothing.
    pub fn as_shared(&self) -> Option<&Rc<Rat>> {
        self.canon.as_shared()
    }

    /// `n!` for an `n` from zero up, which is not multiplied out before a proof needs all its digits. [`Value::fact`] does so at once.
    pub fn long_factorial(n: &Int, fuel: &mut Fuel) -> Result<Value, Stop> {
        const LARGEST_IN_HAND: i64 = 1 << 16;
        fuel.spend(1 + n.bits() / 32)?;
        match n.to_i64() {
            Some(n) if n < 0 => Err(Stop::TooBig),
            Some(n) if n <= LARGEST_IN_HAND => Ok(Int::factorial(n.unsigned_abs(), fuel)?.into()),
            _ if n.signum() < 0 => Err(Stop::TooBig),
            _ => {
                let n = Rc::new(n.clone());
                let real = Real::factorial(n.clone());
                Ok(Value { canon: Base::Factorial(Factorial { n, digits: real.clone() }).into(), real })
            }
        }
    }

    /// Some number above zero and below 2^−(2^40), of which nothing else is known. Every call gives another one.
    pub fn almost_zero() -> Value {
        Value { canon: Canon::almost_zero(), real: Real::almost_zero() }
    }

    /// The fraction `q` and the least `k` with `self^k = q`, if the form is a product of roots, like that of `3√2`, and no fraction itself.
    pub fn as_root(&self, fuel: &mut Fuel) -> Result<Option<(Rc<Rat>, i64)>, Stop> {
        let root = self.canon.as_root(fuel)?;
        Ok(root.and_then(|(power, index)| Some((power.as_shared()?.clone(), index))))
    }

    /// The exact form as text, if it is short and has a notation.
    pub fn exact(&self) -> Option<ExactForm> {
        self.canon.exact()
    }

    /// Below, equal to or above zero.
    pub fn sign(&self, fuel: &mut Fuel) -> Result<Known<Ordering>, Stop> {
        signs::side_of(&self.canon, &self.real, fuel)
    }

    /// The same for someone who wants to see digits too: next to zero the sign of a logarithm can be known without any.
    pub fn visible_sign(&self, fuel: &mut Fuel) -> Result<Known<Ordering>, Stop> {
        signs::sign_of(&self.canon, &self.real, fuel)
    }

    /// Whether the first digit of a number that is not zero can be found for a price that is worth it, or it is known soon that there is none.
    pub fn is_in_sight(&self, fuel: &mut Fuel) -> Result<bool, Stop> {
        signs::searched(signs::MOST_FOR_DIGIT, fuel, &mut |fuel| Ok(self.real.msb(i64::MIN, fuel) != Err(Stop::Budget)))
    }

    pub fn is_zero(&self, fuel: &mut Fuel) -> Result<Known<bool>, Stop> {
        Ok(match self.sign(fuel)? {
            Yes(sign) => Yes(sign == Ordering::Equal),
            Unknown => Unknown,
        })
    }

    /// The whole number that this is equal to, if there is one.
    pub fn whole(&self, fuel: &mut Fuel) -> Result<Known<Option<Int>>, Stop> {
        if let Some(value) = self.as_rat() {
            pay_for(value, fuel)?;
            return Ok(Yes(value.to_int().cloned()));
        }
        let nearest = self.nearest_whole(fuel)?;
        Ok(match self.minus(&Value::from(nearest.clone()), fuel)?.is_zero(fuel)? {
            Yes(is_whole) => Yes(is_whole.then_some(nearest)),
            Unknown => Unknown,
        })
    }

    /// The nearest whole number, or one that is less than 1 away.
    fn nearest_whole(&self, fuel: &mut Fuel) -> Result<Int, Stop> {
        Ok(self.real.approx(3, fuel)?.add(&Int::from_i64(4)).shr(3))
    }

    pub fn neg(&self) -> Value {
        Value::of(self.canon.negated(), self.real.neg())
    }

    /// [`Value::neg`], and the copy is paid for.
    pub fn minus_this(&self, fuel: &mut Fuel) -> Result<Value, Stop> {
        Value::new(self.canon.neg(fuel), self.real.neg())
    }

    /// The digits of a sum that is much smaller than its parts do not come from them, if the form shows what is left when they cancel.
    pub fn add(&self, other: &Value, fuel: &mut Fuel) -> Result<Outcome, Stop> {
        self.plus(other, fuel).map(Val)
    }

    /// The same number with digits that cost less, if it is much smaller than what it is made of.
    fn closer(self, fuel: &mut Fuel) -> Result<Value, Stop> {
        let Some(real) = signs::closer(&self.canon, &self.real, fuel)? else { return Ok(self) };
        debug_assert!(is_one_number(&self.canon, &real), "the form and the digits are two numbers");
        Ok(Value { real, ..self })
    }

    pub fn sub(&self, other: &Value, fuel: &mut Fuel) -> Result<Outcome, Stop> {
        self.add(&other.minus_this(fuel)?, fuel)
    }

    pub fn mul(&self, other: &Value, fuel: &mut Fuel) -> Result<Outcome, Stop> {
        self.times(other, fuel).map(Val)
    }

    pub fn div(&self, other: &Value, fuel: &mut Fuel) -> Result<Outcome, Stop> {
        Ok(match other.is_zero(fuel)? {
            Yes(true) => Undefined,
            Yes(false) => Val(self.over(other, fuel)?),
            Unknown => CantTell,
        })
    }

    fn plus(&self, other: &Value, fuel: &mut Fuel) -> Result<Value, Stop> {
        let sum = Value::new(self.canon.add(&other.canon, fuel), self.real.add(&other.real))?;
        if let Some(real) = signs::closer(&sum.canon, &sum.real, fuel)? {
            debug_assert!(is_one_number(&sum.canon, &real), "the form and the digits are two numbers");
            return Ok(Value { real, ..sum });
        }
        // Terms have cancelled each other. What is left may be tiny, and its digits need not come from below those of the terms.
        if sum.canon.len() < self.canon.len().max(other.canon.len())
            && let Some(real) = digits::real_of(&sum.canon)
        {
            debug_assert!(is_one_number(&sum.canon, &sum.real), "the form and the digits are two numbers");
            return Value::of(sum.canon, real).closer(fuel);
        }
        Ok(sum)
    }

    fn minus(&self, other: &Value, fuel: &mut Fuel) -> Result<Value, Stop> {
        self.plus(&other.minus_this(fuel)?, fuel)
    }

    fn times(&self, other: &Value, fuel: &mut Fuel) -> Result<Value, Stop> {
        Value::new(self.canon.mul(&other.canon, fuel), self.real.mul(&other.real))
    }

    /// `self ÷ other`, for an `other` that is not zero.
    fn over(&self, other: &Value, fuel: &mut Fuel) -> Result<Value, Stop> {
        let inverse = Value::new(other.canon.inverse(fuel), other.real.inv())?;
        self.times(&inverse, fuel)
    }

    /// `self · top ÷ bottom`, where `bottom` is not zero.
    fn scaled(&self, top: i64, bottom: i64, fuel: &mut Fuel) -> Result<Value, Stop> {
        self.times(&Value::from(crate::canon::ratio(top, bottom, fuel)?), fuel)
    }

    pub fn abs(&self, fuel: &mut Fuel) -> Result<Outcome, Stop> {
        Ok(Val(match self.sign(fuel)? {
            Yes(Ordering::Less) => self.minus_this(fuel)?,
            Yes(_) => self.clone(),
            // The value is there all the same.
            Unknown => self.real.mul(&self.real).root(2).into(),
        }))
    }

    /// `self − other · floor(self ÷ other)`: what is left has the sign of `other`.
    pub fn rem(&self, other: &Value, fuel: &mut Fuel) -> Result<Outcome, Stop> {
        let quotient = value!(self.div(other, fuel)?);
        let floor = match quotient.as_rat() {
            Some(quotient) => quotient.floor(fuel)?,
            None => {
                let nearest = quotient.nearest_whole(fuel)?;
                match quotient.minus(&Value::from(nearest.clone()), fuel)?.sign(fuel)? {
                    Yes(Ordering::Less) => nearest.sub(&Int::ONE),
                    Yes(_) => nearest,
                    Unknown => return Ok(CantTell),
                }
            }
        };
        self.minus(&other.times(&Value::from(floor), fuel)?, fuel).map(Val)
    }

    /// `1 · 2 · … · self`.
    pub fn fact(&self, fuel: &mut Fuel) -> Result<Outcome, Stop> {
        let n = match self.whole(fuel)? {
            Yes(Some(n)) => n,
            Yes(None) => return Ok(Outcome::NotBuilt),
            Unknown => return Ok(CantTell),
        };
        if n.signum() < 0 {
            return Ok(Undefined);
        }
        let n = n.to_i64().ok_or(Stop::TooBig)?.unsigned_abs();
        Ok(Val(Value::from(Int::factorial(n, fuel)?)))
    }
}
