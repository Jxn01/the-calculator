//! Powers, logarithms, the functions of angles and those built from them.
use super::Known::{Unknown, Yes};
use super::Outcome::{CantTell, NotReal, Undefined, Val};
use super::digits::{power, real_of};
use super::signs::sign_of;
use super::{LAST_LOOK, Outcome, Value, value};
use crate::canon::{angles_of_fraction, ratio};
use crate::real::FIRST_LOOK;
use crate::{Canon, Fuel, Int, Rat, Real, Sign, Stop};
use alloc::rc::Rc;
use core::cmp::Ordering;

/// Angles are looked for among the fractions of π with denominators up to this.
const MOST_PARTS: i64 = 120;

/// Above this exponent a power is worth a look at its base.
const LONG_POWER: i64 = 1 << 10;

/// A square of a square of a square is looked through so often.
const MOST_SQUARES: usize = 5;

impl Value {
    /// `self^exponent`. `0^0` is 1, and `(−8)^(1/3)` is −2: of all roots the real one.
    pub fn pow(&self, exponent: &Value, fuel: &mut Fuel) -> Result<Outcome, Stop> {
        // The exponent may be too large to be written out, and here it makes no difference.
        if self.as_rat().and_then(Rat::to_int) == Some(&Int::ONE) {
            fuel.spend(1)?;
            return Ok(Val(self.clone()));
        }
        if self.canon.is_zero() {
            return Value::power_of_zero(exponent, fuel);
        }
        let exact = match exponent.canon.as_shared() {
            Some(exact) => exact.clone(),
            // Whether so large a number is a whole one, and whether it is even, makes a difference for a base below zero only.
            None if exponent.real.msb(0, fuel)?.is_some_and(|place| place > 64) => {
                return match self.pow_by_logarithm(exponent, fuel)? {
                    CantTell if self.sign(fuel)? == Yes(Ordering::Less) => Err(Stop::TooBig),
                    outcome => Ok(outcome),
                };
            }
            None => match exponent.whole(fuel)? {
                Yes(Some(whole)) => Rat::from(whole).into(),
                _ => return self.pow_by_logarithm(exponent, fuel),
            },
        };
        fuel.spend(1)?;
        if exact.is_zero() {
            return Ok(Val(Value::from(Int::ONE)));
        }
        if let Some(n) = exact.to_int().and_then(Int::to_i64).filter(|&n| n > 0) {
            if n > LONG_POWER {
                // However much cancels in the base, its size is known then. What is unknown of it, the power has as many times.
                self.real.sign_within(LAST_LOOK, fuel)?;
            }
            match self.canon.power(n, fuel) {
                // Too long for this form, but there is another one for a base whose sign is known.
                Err(Stop::TooBig) if self.sign(fuel)? != Unknown => {}
                canon => return Value::new(canon, power(&self.real, &exact)).map(Val),
            }
        }
        Ok(match self.sign(fuel)? {
            Unknown => CantTell,
            Yes(Ordering::Equal) => Value::power_of_zero(exponent, fuel)?,
            Yes(Ordering::Greater) => Val(self.power_of_positive(&exact, fuel)?),
            Yes(Ordering::Less) if exact.den().is_even() => NotReal,
            Yes(Ordering::Less) => {
                let size = self.minus_this(fuel)?.power_of_positive(&exact, fuel)?;
                Val(if exact.num().is_even() { size } else { size.minus_this(fuel)? })
            }
        })
    }

    /// The square root of a number above zero.
    fn square_root(&self, fuel: &mut Fuel) -> Result<Value, Stop> {
        self.power_of_positive(&ratio(1, 2, fuel)?.into(), fuel)
    }

    /// `self^exponent` for a number above zero.
    fn power_of_positive(&self, exponent: &Rc<Rat>, fuel: &mut Fuel) -> Result<Value, Stop> {
        // A whole power needs no root, and what it is made of may cancel later.
        let base = if exponent.to_int().is_some() { Ok((self.canon.clone(), 1)) } else { self.without_squares(fuel) };
        let canon = base.and_then(|(base, times)| {
            let exponent = exponent.mul(&Int::from_i64(times).into(), fuel)?;
            match base.power_of_positive(&exponent, fuel) {
                Err(Stop::TooBig) => base.ln(fuel)?.scale(&exponent, fuel)?.exp(fuel),
                canon => canon,
            }
        });
        Value::new(canon, power(&self.real, exponent))
    }

    /// `(x, n)` with `x^n = self` and an `x` above zero, for a number above zero: `√(x²) = |x|`, if the sign of `x` is known.
    fn without_squares(&self, fuel: &mut Fuel) -> Result<(Canon, i64), Stop> {
        let (mut form, mut times) = (self.canon.clone(), 1);
        for _ in 0..MOST_SQUARES {
            let Some(root) = form.root_of_square(fuel)? else { break };
            let Some(real) = real_of(&root) else { break };
            form = match sign_of(&root, &real, fuel)? {
                Yes(Ordering::Greater) => root,
                Yes(Ordering::Less) => root.neg(fuel)?,
                _ => break,
            };
            times *= 2;
        }
        Ok((form, times))
    }

    /// For an exponent whose form is not a fraction.
    fn pow_by_logarithm(&self, exponent: &Value, fuel: &mut Fuel) -> Result<Outcome, Stop> {
        Ok(match self.sign(fuel)? {
            Unknown => CantTell,
            Yes(Ordering::Greater) => Val(self.ln_of_positive(fuel)?.times(exponent, fuel)?.e_to_this(fuel)?),
            Yes(Ordering::Equal) => Value::power_of_zero(exponent, fuel)?,
            // A fraction with an odd denominator would give a real number after all.
            Yes(Ordering::Less) if exponent.canon.is_surely_irrational() => NotReal,
            Yes(Ordering::Less) => CantTell,
        })
    }

    fn power_of_zero(exponent: &Value, fuel: &mut Fuel) -> Result<Outcome, Stop> {
        Ok(match exponent.sign(fuel)? {
            Unknown => CantTell,
            Yes(Ordering::Less) => Undefined,
            Yes(Ordering::Equal) => Val(Value::from(Int::ONE)),
            Yes(Ordering::Greater) => Val(Value::from(Int::ZERO)),
        })
    }

    /// `self^(1 ÷ index)`.
    pub fn root(&self, index: &Value, fuel: &mut Fuel) -> Result<Outcome, Stop> {
        let exponent = value!(Value::from(Int::ONE).div(index, fuel)?);
        self.pow(&exponent, fuel)
    }

    /// `e^self`.
    pub fn exp(&self, fuel: &mut Fuel) -> Result<Outcome, Stop> {
        self.e_to_this(fuel).map(Val)
    }

    fn e_to_this(&self, fuel: &mut Fuel) -> Result<Value, Stop> {
        Value::new(self.canon.exp(fuel), self.real.exp())
    }

    /// The natural logarithm.
    pub fn ln(&self, fuel: &mut Fuel) -> Result<Outcome, Stop> {
        Ok(match self.sign(fuel)? {
            Yes(Ordering::Greater) => Val(self.ln_of_positive(fuel)?),
            Yes(Ordering::Equal) => Undefined,
            Yes(Ordering::Less) => NotReal,
            Unknown => CantTell,
        })
    }

    fn ln_of_positive(&self, fuel: &mut Fuel) -> Result<Value, Stop> {
        let canon = self
            .without_squares(fuel)
            .and_then(|(base, times)| base.ln(fuel)?.scale(&Int::from_i64(times).into(), fuel));
        Value::new(canon, self.real.ln())?.closer(fuel)
    }

    /// The logarithm to any base above zero but 1.
    pub fn log(&self, base: &Value, fuel: &mut Fuel) -> Result<Outcome, Stop> {
        let (top, bottom) = (value!(self.ln(fuel)?), value!(base.ln(fuel)?));
        top.div(&bottom, fuel)
    }

    pub fn sin(&self, fuel: &mut Fuel) -> Result<Outcome, Stop> {
        Ok(Val(self.cos_and_sin(fuel)?.1))
    }

    pub fn cos(&self, fuel: &mut Fuel) -> Result<Outcome, Stop> {
        Ok(Val(self.cos_and_sin(fuel)?.0))
    }

    pub fn tan(&self, fuel: &mut Fuel) -> Result<Outcome, Stop> {
        let (cos, sin) = self.cos_and_sin(fuel)?;
        sin.div(&cos, fuel)
    }

    fn cos_and_sin(&self, fuel: &mut Fuel) -> Result<(Value, Value), Stop> {
        let (cos, sin) = match self.canon.direction(fuel) {
            Ok(direction) => (Ok(direction.cos), Ok(direction.sin)),
            Err(stop) => (Err(stop), Err(stop)),
        };
        Ok((Value::new(cos, self.real.cos())?, Value::new(sin, self.real.sin())?))
    }

    /// The angle between −π/2 and π/2 with this tangent.
    pub fn atan(&self, fuel: &mut Fuel) -> Result<Outcome, Stop> {
        let angle = self.real.atan();
        let known =
            match self.fraction_of_pi(&angle, |x, cos, sin, fuel| x.times(&cos, fuel)?.minus(&sin, fuel), fuel)? {
                Some(known) => Some(known),
                None => match self.canon.angle_with_tangent(fuel)? {
                    Some(form) => nearest_to_zero(form, fuel)?.map(|(form, _)| form),
                    None => None,
                },
            };
        let form = known.map_or_else(|| self.form_of_atan(fuel), Ok);
        let Some(quarters) = self.quarters_beyond_one(fuel)? else { return Value::new(form, angle).map(Val) };
        let quarter = Real::pi().mul(&Real::from_rat(ratio(quarters, 2, fuel)?));
        Value::new(form, quarter.add(&self.real.inv().atan().neg())).map(Val)
    }

    /// Of a number beyond ±1, the quarter turns that `atan(1 ÷ x)` is taken away from.
    fn quarters_beyond_one(&self, fuel: &mut Fuel) -> Result<Option<i64>, Stop> {
        for (one, sign, quarters) in [(-1, Sign::Positive, 1), (1, Sign::Negative, -1)] {
            let distance = self.real.add(&Real::from_rat(Rat::from(Int::from_i64(one))));
            if distance.sign_within(FIRST_LOOK, fuel)? == Some(sign) {
                return Ok(Some(quarters));
            }
        }
        Ok(None)
    }

    /// The same angle in other words has the same form, if it is the angle of a fraction. Otherwise only `x` and `1 ÷ x` share one:
    /// `atan x = ±π/2 − atan(1 ÷ x)` for an `x` beyond ±1.
    pub(crate) fn form_of_atan(&self, fuel: &mut Fuel) -> Result<Canon, Stop> {
        if let Some(x) = self.as_rat()
            && let Some(angles) = angles_of_fraction(x, fuel)?
            && let Some(sum) = real_of(&angles)
        {
            // What is missing is a whole multiple of π/4, so a few digits are enough to say which.
            let missing = half_turns(&self.real.atan().add(&sum.neg()), 10, fuel)?;
            let quarters = Rat::new(missing.shr_nearest(8), Int::from_i64(4), fuel)?.ok_or(Stop::TooBig)?;
            return angles.add(&times_pi(quarters, fuel)?, fuel);
        }
        let Some(quarters) = self.quarters_beyond_one(fuel)? else { return self.canon.atan(fuel) };
        times_pi(ratio(quarters, 2, fuel)?, fuel)?.sub(&self.canon.inverse(fuel)?.atan(fuel)?, fuel)
    }

    /// The angle between −π/2 and π/2 with this sine.
    pub fn asin(&self, fuel: &mut Fuel) -> Result<Outcome, Stop> {
        let one = Value::from(Int::ONE);
        let (below, above) = (one.minus(self, fuel)?, one.plus(self, fuel)?);
        for (distance, quarters) in [(&below, 1), (&above, -1)] {
            match distance.sign(fuel)? {
                Yes(Ordering::Greater) => {}
                Yes(Ordering::Equal) => return Value::pi().scaled(quarters, 2, fuel).map(Val),
                Yes(Ordering::Less) => return Ok(NotReal),
                Unknown => return Ok(CantTell),
            }
        }
        // Between −1 and 1 it is atan(x ÷ √(1 − x²)).
        let cosine = below.times(&above, fuel)?.square_root(fuel)?;
        let tangent = self.over(&cosine, fuel)?;
        let angle = tangent.real.atan();
        let known = match self.fraction_of_pi(&angle, |x, _, sin, fuel| x.minus(&sin, fuel), fuel)? {
            Some(known) => Some(known),
            None => match self.canon.angle_with_sine(fuel)? {
                // sin(x − k π) = ± sin x
                Some(form) => match nearest_to_zero(form, fuel)? {
                    Some((form, true)) => Some(form.neg(fuel)?),
                    other => other.map(|(form, _)| form),
                },
                None => None,
            },
        };
        let form = match known {
            Some(known) => Ok(known),
            // One form for all angles with an algebraic sine or tangent.
            None if self.canon.separation(fuel)?.is_some() => tangent.form_of_atan(fuel),
            None => self.canon.asin(fuel),
        };
        Value::new(form, angle).map(Val)
    }

    /// The angle between 0 and π with this cosine.
    pub fn acos(&self, fuel: &mut Fuel) -> Result<Outcome, Stop> {
        let angle = value!(self.asin(fuel)?);
        Value::pi().scaled(1, 2, fuel)?.minus(&angle, fuel).map(Val)
    }

    /// The form of `angle`, which belongs to the algebraic number `self`, if it is a simple fraction of π. The digits suggest one, and
    /// `difference` of `self` and the cosine and sine of that has to be zero.
    fn fraction_of_pi(
        &self,
        angle: &Real,
        difference: fn(&Value, Value, Value, &mut Fuel) -> Result<Value, Stop>,
        fuel: &mut Fuel,
    ) -> Result<Option<Canon>, Stop> {
        if self.canon.separation(fuel)?.is_none() {
            return Ok(None);
        }
        let Some(candidate) = simple_part_of_pi(angle, fuel)? else { return Ok(None) };
        // With the digits of `angle` it would agree with `self` in all of them, whatever the two are.
        let Some(real) = real_of(&candidate) else { return Ok(None) };
        let (cos, sin) = Value::new(Ok(candidate.clone()), real)?.cos_and_sin(fuel)?;
        let is_right = difference(self, cos, sin, fuel)?.is_zero(fuel)? == Yes(true);
        Ok(is_right.then_some(candidate))
    }

    pub fn sinh(&self, fuel: &mut Fuel) -> Result<Outcome, Stop> {
        let (power, inverse) = (self.e_to_this(fuel)?, self.minus_this(fuel)?.e_to_this(fuel)?);
        power.minus(&inverse, fuel)?.scaled(1, 2, fuel).map(Val)
    }

    pub fn cosh(&self, fuel: &mut Fuel) -> Result<Outcome, Stop> {
        let (power, inverse) = (self.e_to_this(fuel)?, self.minus_this(fuel)?.e_to_this(fuel)?);
        power.plus(&inverse, fuel)?.scaled(1, 2, fuel).map(Val)
    }

    pub fn tanh(&self, fuel: &mut Fuel) -> Result<Outcome, Stop> {
        let one = Value::from(Int::ONE);
        match self.sign(fuel)? {
            Yes(Ordering::Less) => value!(self.minus_this(fuel)?.tanh(fuel)?).minus_this(fuel).map(Val),
            // 1 − 2q ÷ (1 + q) with q = e^−2x, which is at most 1 however large x is.
            Yes(_) => {
                let power = self.scaled(-2, 1, fuel)?.e_to_this(fuel)?;
                one.minus(&power.scaled(2, 1, fuel)?.over(&power.plus(&one, fuel)?, fuel)?, fuel).map(Val)
            }
            Unknown => {
                // The same with 1 ÷ q.
                let bottom = self.scaled(2, 1, fuel)?.e_to_this(fuel)?.plus(&one, fuel)?;
                one.minus(&Value::from(Int::from_i64(2)).over(&bottom, fuel)?, fuel).map(Val)
            }
        }
    }

    pub fn asinh(&self, fuel: &mut Fuel) -> Result<Outcome, Stop> {
        // An odd function; for a number below zero x + √(x² + 1) would be a small difference of large numbers.
        if self.sign(fuel)? == Yes(Ordering::Less) {
            return value!(self.minus_this(fuel)?.asinh(fuel)?).minus_this(fuel).map(Val);
        }
        let square = self.times(self, fuel)?.plus(&Value::from(Int::ONE), fuel)?;
        let root = square.square_root(fuel)?;
        self.plus(&root, fuel)?.ln_of_positive(fuel).map(Val)
    }

    pub fn acosh(&self, fuel: &mut Fuel) -> Result<Outcome, Stop> {
        let one = Value::from(Int::ONE);
        let (below, above) = (self.minus(&one, fuel)?, self.plus(&one, fuel)?);
        Ok(match below.sign(fuel)? {
            Yes(Ordering::Greater) => {
                let root = below.times(&above, fuel)?.square_root(fuel)?;
                Val(self.plus(&root, fuel)?.ln_of_positive(fuel)?)
            }
            Yes(Ordering::Equal) => Val(Value::from(Int::ZERO)),
            Yes(Ordering::Less) => NotReal,
            Unknown => CantTell,
        })
    }

    pub fn atanh(&self, fuel: &mut Fuel) -> Result<Outcome, Stop> {
        let one = Value::from(Int::ONE);
        let (below, above) = (one.minus(self, fuel)?, one.plus(self, fuel)?);
        for distance in [&below, &above] {
            match distance.sign(fuel)? {
                Yes(Ordering::Greater) => {}
                Yes(Ordering::Equal) => return Ok(Undefined),
                Yes(Ordering::Less) => return Ok(NotReal),
                Unknown => return Ok(CantTell),
            }
        }
        above.over(&below, fuel)?.ln_of_positive(fuel)?.scaled(1, 2, fuel).map(Val)
    }
}

/// The first digits of `angle ÷ π`.
fn half_turns(angle: &Real, bits: u64, fuel: &mut Fuel) -> Result<Int, Stop> {
    angle.mul(&Real::pi().inv()).approx(bits as i64, fuel)
}

fn times_pi(factor: Rat, fuel: &mut Fuel) -> Result<Canon, Stop> {
    Canon::pi().mul(&factor.into(), fuel)
}

/// The simple multiple of π that has the first digits of `angle`, if there is one.
pub(super) fn simple_part_of_pi(angle: &Real, fuel: &mut Fuel) -> Result<Option<Canon>, Stop> {
    const BITS: u64 = 60;
    let turn = half_turns(angle, BITS, fuel)?;
    for parts in 1..=MOST_PARTS {
        let times = turn.mul(&Int::from_i64(parts), fuel)?;
        let nearest = times.shr_nearest(BITS);
        if times.sub(&nearest.shl(BITS, fuel)?).to_i64().is_some_and(|distance| distance.abs() <= parts) {
            let turn = Rat::new(nearest, Int::from_i64(parts), fuel)?.ok_or(Stop::TooBig)?;
            return times_pi(turn, fuel).map(Some);
        }
    }
    Ok(None)
}

/// `angle − k π` between −π/2 and π/2, and whether `k` is odd. None if the digits do not show clearly that it lies there.
fn nearest_to_zero(angle: Canon, fuel: &mut Fuel) -> Result<Option<(Canon, bool)>, Stop> {
    let Some(real) = real_of(&angle) else { return Ok(None) };
    let turns = half_turns(&real, 32, fuel)?.shr_nearest(32);
    let back = times_pi(turns.neg().into(), fuel)?;
    let near = angle.add(&back, fuel)?;
    let Some(real) = real_of(&near) else { return Ok(None) };
    let quarter = Real::pi().mul(&Real::from_rat(ratio(1, 2, fuel)?));
    for distance in [quarter.add(&real), quarter.add(&real.neg())] {
        if distance.sign_within(FIRST_LOOK, fuel)? != Some(Sign::Positive) {
            return Ok(None);
        }
    }
    Ok(Some((near, !turns.is_even())))
}
