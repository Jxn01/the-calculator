//! A number of either kind, and what an entry can do with it.
//!
//! Most numbers are a [`Value`]. A fraction that would take more than a million digits is a [`Huge`]. Where the two meet, a value that is a
//! fraction becomes huge too. With any other value the huge number is one as well, known by its logarithms: enough for its size and for whatever
//! comes out small, as `atan(9^9^9)` and `√2 · 9^9^9 ÷ 9^9^9` do.
use crate::huge::{Huge, is_long_power};
use crate::reply::Said;
use crate::show::MOST_BITS;
use core::cmp::Ordering;
use num::{Fuel, Int, Known, Outcome, Rat, Stop, Value};

pub enum Number {
    Value(Value),
    Huge(Huge),
}

/// Why there is no number.
#[derive(Debug)]
pub enum Failure {
    Said(Said),
    Stop(Stop),
}

type Answer<T> = Result<T, Failure>;

impl From<Stop> for Failure {
    fn from(stop: Stop) -> Failure {
        Failure::Stop(stop)
    }
}

impl From<Failure> for Said {
    fn from(failure: Failure) -> Said {
        match failure {
            Failure::Said(said) => said,
            Failure::Stop(Stop::Budget) => Said::Over,
            Failure::Stop(Stop::TooBig) => Said::Much,
        }
    }
}

impl From<Value> for Number {
    fn from(value: Value) -> Number {
        match value.as_shared() {
            Some(fraction) if !is_short(fraction) => Number::Huge(fraction.clone().into()),
            _ => Number::Value(value),
        }
    }
}

impl From<Huge> for Number {
    fn from(huge: Huge) -> Number {
        match huge.as_shared() {
            Some(fraction) if is_short(fraction) => Number::Value(fraction.clone().into()),
            _ => Number::Huge(huge),
        }
    }
}

impl From<Int> for Number {
    fn from(value: Int) -> Number {
        Value::from(value).into()
    }
}

fn is_short(value: &Rat) -> bool {
    let bits = value.num().bits().max(value.den().bits());
    (bits as i64) < MOST_BITS
}

fn number(outcome: Outcome) -> Answer<Number> {
    Err(Failure::Said(match outcome {
        Outcome::Val(value) => return Ok(value.into()),
        Outcome::Undefined => Said::No,
        Outcome::CantTell => Said::Cant,
        Outcome::NotReal | Outcome::NotBuilt => Said::NotYet,
    }))
}

/// A function of one value.
pub type Function = fn(&Value, &mut Fuel) -> Result<Outcome, Stop>;

impl Number {
    /// As a huge number, if it is a fraction.
    fn to_huge(&self, fuel: &mut Fuel) -> Result<Option<Huge>, Stop> {
        match self {
            Number::Value(value) => value.as_shared().map(|fraction| Huge::from_hand(fraction, fuel)).transpose(),
            Number::Huge(huge) => Ok(Some(huge.clone())),
        }
    }

    /// A long number is known by its logarithms then, and no digit of it is worked out before somebody asks.
    fn to_value(&self, fuel: &mut Fuel) -> Result<Value, Stop> {
        match self {
            Number::Value(value) => Ok(value.clone()),
            Number::Huge(huge) => huge.to_value(fuel),
        }
    }

    /// The whole number, if it is one and in hand.
    fn whole(&self, fuel: &mut Fuel) -> Answer<Option<Int>> {
        match self {
            Number::Huge(_) => Ok(None),
            Number::Value(value) => match in_hand(value, fuel)?.whole(fuel)? {
                Known::Yes(whole) => Ok(whole),
                Known::Unknown => Err(Failure::Said(Said::Cant)),
            },
        }
    }

    /// For what needs to know it.
    fn sign(&self, fuel: &mut Fuel) -> Answer<Ordering> {
        let sign = match self {
            Number::Huge(huge) => huge.sign(fuel)?,
            Number::Value(value) => match value.sign(fuel)? {
                Known::Yes(sign) => Some(sign),
                Known::Unknown => None,
            },
        };
        sign.ok_or(Failure::Said(Said::Cant))
    }

    /// Whether it is certain to be zero.
    pub fn is_zero(&self, fuel: &mut Fuel) -> Result<bool, Stop> {
        match self.sign(fuel) {
            Err(Failure::Stop(Stop::Budget)) => Err(Stop::Budget),
            sign => Ok(sign.is_ok_and(Ordering::is_eq)),
        }
    }

    pub fn neg(&self, fuel: &mut Fuel) -> Answer<Number> {
        Ok(match self {
            Number::Value(value) => Number::Value(value.minus_this(fuel)?),
            Number::Huge(huge) => Number::Huge(huge.neg(fuel)?),
        })
    }

    pub fn add(&self, other: &Number, fuel: &mut Fuel) -> Answer<Number> {
        self.with(other, Huge::add, Value::add, fuel)
    }

    pub fn sub(&self, other: &Number, fuel: &mut Fuel) -> Answer<Number> {
        self.add(&other.neg(fuel)?, fuel)
    }

    pub fn mul(&self, other: &Number, fuel: &mut Fuel) -> Answer<Number> {
        self.with(other, Huge::mul, Value::mul, fuel)
    }

    pub fn div(&self, other: &Number, fuel: &mut Fuel) -> Answer<Number> {
        if matches!(other, Number::Huge(_)) && other.sign(fuel)? == Ordering::Equal {
            return Err(Failure::Said(Said::No));
        }
        if let Some((a, b)) = self.both_huge(other, fuel)? {
            match a.div(&b, fuel) {
                Err(Stop::TooBig) => {}
                quotient => return Ok(quotient?.in_short(fuel)?.into()),
            }
            // What the two have in common goes first: of a value nobody can tell that it is made of the same numbers.
            match a.div_with_rest(&b, fuel) {
                Err(Stop::TooBig) => {}
                parts => {
                    let (whole, rest) = parts?;
                    let part = number(rest.to_value(fuel)?.div(&b.to_value(fuel)?, fuel)?)?;
                    return Number::Value(whole.to_value(fuel)?).add(&part, fuel);
                }
            }
        }
        number(self.to_value(fuel)?.div(&other.to_value(fuel)?, fuel)?)
    }

    /// What comes out as a huge number, if both can be one and there is one that is the answer, and as a value otherwise.
    fn with(
        &self,
        other: &Number,
        huge: fn(&Huge, &Huge, &mut Fuel) -> Result<Huge, Stop>,
        value: fn(&Value, &Value, &mut Fuel) -> Result<Outcome, Stop>,
        fuel: &mut Fuel,
    ) -> Answer<Number> {
        if let Some((a, b)) = self.both_huge(other, fuel)? {
            match huge(&a, &b, fuel) {
                Err(Stop::TooBig) => {}
                answer => return Ok(answer?.in_short(fuel)?.into()),
            }
        }
        number(value(&self.to_value(fuel)?, &other.to_value(fuel)?, fuel)?)
    }

    /// Both as huge numbers, if one is and the other is a fraction.
    fn both_huge(&self, other: &Number, fuel: &mut Fuel) -> Result<Option<(Huge, Huge)>, Stop> {
        if let (Number::Value(_), Number::Value(_)) = (self, other) {
            return Ok(None);
        }
        Ok(self.to_huge(fuel)?.zip(other.to_huge(fuel)?))
    }

    /// `self − other · ⌊self ÷ other⌋`
    pub fn rem(&self, other: &Number, fuel: &mut Fuel) -> Answer<Number> {
        let Some((a, b)) = self.both_huge(other, fuel)? else {
            let (a, b) = (self.to_value(fuel)?, other.to_value(fuel)?);
            if let Outcome::Val(quotient) = a.div(&b, fuel)? {
                in_hand(&quotient, fuel)?;
            }
            return number(a.rem(&b, fuel)?);
        };
        match other.sign(fuel)? {
            Ordering::Equal => return Err(Failure::Said(Said::No)),
            // The quotient stays the same.
            Ordering::Less => return self.neg(fuel)?.rem(&other.neg(fuel)?, fuel)?.neg(fuel),
            Ordering::Greater => {}
        }
        if let Some(modulus) = b.to_rat() {
            match a.rem(modulus, fuel)? {
                Some(rest) => return Ok(Huge::from(rest).into()),
                // A small fraction is its own remainder. An exponent of which this much is not known tells nothing about the size either.
                None if a.is_written_with(u64::MAX, fuel)? => {}
                None => return Err(Stop::TooBig.into()),
            }
        }
        // The quotient is 0 or −1, or it is a whole number.
        for rest in [a.clone(), a.add(&b, fuel)?] {
            let is_between = rest.sign(fuel)?.is_some_and(Ordering::is_ge)
                && b.sub(&rest, fuel)?.sign(fuel)? == Some(Ordering::Greater);
            if is_between {
                return Ok(rest.into());
            }
        }
        if a.div(&b, fuel)?.is_whole(fuel)? { Ok(Int::ZERO.into()) } else { Err(Stop::TooBig.into()) }
    }

    pub fn pow(&self, exponent: &Number, fuel: &mut Fuel) -> Answer<Number> {
        // A zero is no base for a huge number, but its powers are simple.
        if let (Number::Value(base), Number::Huge(_)) = (self, exponent)
            && base.as_rat().is_some_and(Rat::is_zero)
        {
            return match exponent.sign(fuel)? {
                Ordering::Less => Err(Failure::Said(Said::No)),
                _ => Ok(Int::ZERO.into()),
            };
        }
        let whole = match exponent {
            Number::Huge(huge) => huge.is_whole(fuel)?.then(|| huge.clone()),
            // Whether another form is a whole number is left to the value.
            Number::Value(value) => value.as_rat().and_then(Rat::to_int).cloned().map(Huge::from),
        };
        // The 10^9th power of √2 is one of 2, and that one can be described however long it is.
        let mut base = self.to_huge(fuel)?;
        let mut whole = whole;
        if let (Number::Value(root), Some(times)) = (self, &whole)
            && let Some((power, index)) = root.as_root(fuel)?
            && let Some(part) = Rat::new(Int::ONE, Int::from_i64(index), fuel)?
        {
            let times = times.mul(&part.into(), fuel)?;
            if times.is_whole(fuel)? {
                (base, whole) = (Some(power.into()), Some(times));
            }
        }
        if let (Some(base), Some(whole)) = (base, whole) {
            let is_long = match (base.to_rat(), whole.to_int()) {
                (Some(base), _) if base.is_zero() => false,
                (Some(base), Some(times)) => is_long_power(base, times, fuel)?,
                _ => true,
            };
            if is_long {
                match base.pow(&whole, fuel) {
                    // The power of a sum is no sum of products, but it has a size.
                    Err(Stop::TooBig) => {}
                    power => return Ok(power?.in_short(fuel)?.into()),
                }
            }
        }
        // Of a huge number the root may be whole, and then its power.
        if let (Number::Huge(base), Number::Value(value)) = (self, exponent)
            && let Some(exponent) = value.as_rat()
        {
            if exponent.den().is_even() && self.sign(fuel)? == Ordering::Less {
                return Err(Failure::Said(Said::NotYet));
            }
            if let Some(root) = base.root(exponent.den(), fuel)? {
                return Ok(root.pow(&exponent.num().clone().into(), fuel)?.in_short(fuel)?.into());
            }
        }
        number(self.to_value(fuel)?.pow(&exponent.to_value(fuel)?, fuel)?)
    }

    /// `self^(1 ÷ index)`
    pub fn root(&self, index: &Number, fuel: &mut Fuel) -> Answer<Number> {
        self.pow(&Number::from(Int::ONE).div(index, fuel)?, fuel)
    }

    /// `self!`
    pub fn factorial(&self, fuel: &mut Fuel) -> Answer<Number> {
        let whole = match self {
            Number::Huge(huge) if huge.is_whole(fuel)? => Some(huge.clone()),
            Number::Huge(_) => None,
            Number::Value(_) => self.whole(fuel)?.map(Huge::from),
        };
        let Some(whole) = whole else { return Err(Failure::Said(Said::NotYet)) };
        if Number::Huge(whole.clone()).sign(fuel)? == Ordering::Less {
            return Err(Failure::Said(Said::No));
        }
        Ok(whole.factorial(fuel)?.into())
    }

    pub fn abs(&self, fuel: &mut Fuel) -> Answer<Number> {
        match self {
            Number::Value(value) => number(value.abs(fuel)?),
            Number::Huge(_) if self.sign(fuel)? == Ordering::Less => self.neg(fuel),
            Number::Huge(huge) => Ok(Number::Huge(huge.clone())),
        }
    }

    pub fn ln(&self, fuel: &mut Fuel) -> Answer<Number> {
        let Number::Huge(huge) = self else { return self.apply(Value::ln, fuel) };
        match self.sign(fuel)? {
            Ordering::Greater => Ok(huge.ln(fuel)?.into()),
            Ordering::Equal => Err(Failure::Said(Said::No)),
            Ordering::Less => Err(Failure::Said(Said::NotYet)),
        }
    }

    /// The logarithm of `self` to this base.
    pub fn log(&self, base: &Number, fuel: &mut Fuel) -> Answer<Number> {
        // Where one of the two logarithms does not exist, or where 0 is divided by, it does not matter what the other one is.
        if self.is_zero(fuel)? || base.is_zero(fuel)? || base.sub(&Int::ONE.into(), fuel)?.is_zero(fuel)? {
            return Err(Failure::Said(Said::No));
        }
        if let Some((x, base_of_x)) = self.both_huge(base, fuel)?
            && self.sign(fuel)? == Ordering::Greater
            && base.sign(fuel)? == Ordering::Greater
            && let Some(exponent) = x.log(&base_of_x, fuel)?
        {
            return Ok(exponent.into());
        }
        match (self, base) {
            (Number::Value(x), Number::Value(base)) => number(x.log(base, fuel)?),
            _ => self.ln(fuel)?.div(&base.ln(fuel)?, fuel),
        }
    }

    pub fn apply(&self, function: Function, fuel: &mut Fuel) -> Answer<Number> {
        number(function(&self.to_value(fuel)?, fuel)?)
    }

    /// A function of an angle, for which every digit before the mark counts.
    pub fn apply_to_angle(&self, function: Function, fuel: &mut Fuel) -> Answer<Number> {
        number(function(in_hand(&self.to_value(fuel)?, fuel)?, fuel)?)
    }

    pub fn atan(&self, fuel: &mut Fuel) -> Answer<Number> {
        // Before the end is less than 1 ÷ x.
        let quarter = Value::pi().div(&Int::from_i64(2).into(), fuel)?;
        self.apply_up_to(Value::atan, &number(quarter)?, fuel)
    }

    pub fn tanh(&self, fuel: &mut Fuel) -> Answer<Number> {
        // Before the end is less than 2 ÷ e^2x.
        self.apply_up_to(Value::tanh, &Int::ONE.into(), fuel)
    }

    /// An odd function that never reaches `end`, and of an `x` above 2^(2^40) is less than 1 ÷ x before it. The digits of `x` can be had for longer
    /// than those of the function. As long as the function has one it is taken as it is, for it knows what it is equal to: what is only a little
    /// before the end is another number every time.
    fn apply_up_to(&self, function: Function, end: &Number, fuel: &mut Fuel) -> Answer<Number> {
        const FAR: i64 = 1 << 40;
        if let Number::Value(x) = self {
            match x.real.msb(0, fuel) {
                Err(Stop::TooBig) => {}
                Ok(Some(place)) if place >= FAR => {}
                place => return place.map_err(Failure::from).and_then(|_| self.apply(function, fuel)),
            }
        }
        if matches!(self.sign(fuel), Ok(Ordering::Less)) {
            return self.neg(fuel)?.apply_up_to(function, end, fuel)?.neg(fuel);
        }
        if let Ok(Number::Value(value)) = self.apply(function, fuel)
            && let Ok(Some(_)) = value.real.msb(-8, fuel)
        {
            return Ok(value.into());
        }
        let far = Huge::from(Int::from_i64(2)).pow(&Int::from_i64(FAR).into(), fuel)?;
        match self.sub(&far.into(), fuel)?.sign(fuel) {
            Ok(Ordering::Greater) => end.sub(&Value::almost_zero().into(), fuel),
            _ => self.apply(function, fuel),
        }
    }

    /// How it compares to another number. None if it is only certain that they are not equal.
    pub fn compare(&self, other: &Number, fuel: &mut Fuel) -> Answer<Option<Ordering>> {
        if let Some((a, b)) = self.both_huge(other, fuel)? {
            let difference = a.sub(&b, fuel)?;
            let sign = difference.sign(fuel)?;
            return if sign.is_some() || leaves_a_rest(&difference, fuel)? {
                Ok(sign)
            } else {
                Err(Failure::Said(Said::Cant))
            };
        }
        match self.sub(other, fuel).and_then(|difference| difference.sign(fuel)) {
            Err(Failure::Stop(Stop::TooBig)) => {}
            sign => return sign.map(Some),
        }
        // What is too long even for its logarithms is compared with the fractions next to the other number.
        for (huge, value, is_turned) in [(self, other, false), (other, self, true)] {
            if let (Number::Huge(huge), Number::Value(value)) = (huge, value) {
                let near = in_hand(value, fuel)?.real.approx(0, fuel)?;
                for (bound, side) in [(near.add(&Int::ONE), Ordering::Greater), (near.sub(&Int::ONE), Ordering::Less)] {
                    if huge.sub(&bound.into(), fuel)?.sign(fuel)? == Some(side) {
                        return Ok(Some(if is_turned { side.reverse() } else { side }));
                    }
                }
            }
        }
        Err(Stop::TooBig.into())
    }
}

/// The same value, if it has no more digits before the mark than can be written. It is too much otherwise, and that is known at once.
fn in_hand<'a>(value: &'a Value, fuel: &mut Fuel) -> Result<&'a Value, Stop> {
    let is_long = value.as_rat().is_none() && value.real.msb(0, fuel)?.is_some_and(|place| place >= MOST_BITS);
    if is_long { Err(Stop::TooBig) } else { Ok(value) }
}

/// Whether dividing by one of a few numbers leaves a rest, so that this cannot be zero.
fn leaves_a_rest(number: &Huge, fuel: &mut Fuel) -> Result<bool, Stop> {
    for modulus in [10_i64.pow(18), 1_000_000_007] {
        if number.rem(&Int::from_i64(modulus).into(), fuel)?.is_some_and(|rest| !rest.is_zero()) {
            return Ok(true);
        }
    }
    Ok(false)
}
