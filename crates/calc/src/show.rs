//! A number as digits: cut and never rounded, and none that is not certain.
//!
//! The digits of a fraction come from long division. Those of any other number come from a value that may be one unit off, so they are
//! certain only when both ends of that range have them in common. Next to a round number the ends differ, as in `0.4999…` and `0.5000…`. Then
//! more digits are looked at, up to a thousand, and [`Value::visible_sign`] is asked on which side the number lies. If nobody can tell, there is
//! nothing to show. Only where a function, π or e is involved the round number is shown then, and that there is more to come: for most of these
//! numbers no proof exists.
//!
//! Zero is such a round number too: a number of which nobody knows the sign, or whose first digit is too far down to be found for a fixed price,
//! is shown as zeros, without a sign, until it is asked for so many digits that the first one is seen. Digits are made only from the size of a
//! number whose sign is known, so there is never one of the two without the other.
#[cfg(test)]
mod tests;

use crate::reply::Written;
use alloc::boxed::Box;
use alloc::string::String;
use core::cmp::Ordering;
use num::{CALL, Fuel, Int, Known, Nat, Outcome, Rat, Real, Sign, Stop, Value};

/// No more digits than this are written before the mark, and as many after it.
pub const MOST_DIGITS: u32 = 1_000_000;

/// A whole number with more binary digits has more decimal digits than that.
pub const MOST_BITS: i64 = 3_321_929;

/// The page reads numbers exactly up to here.
pub const LARGEST_EXPONENT: i64 = 1 << 53;

/// The first non-zero digit may stand at this place after the mark; from the next one on the number is scientific.
const LAST_PLAIN_PLACE: i64 = 12;

/// 2 to this power is above the least number that is written plainly, and half of it below.
const SURELY_PLAIN: i64 = -39;

/// log10(2) · 2^64.
const LOG10_OF_2: i128 = 0x4d10_4d42_7de7_fbcc;

/// A number on its way to the page. What was worked out stays, so that more digits go on from there.
pub struct Shown {
    negative: bool,
    source: Source,
    digits: Digits,
    exact: Option<String>,
}

/// The first digits of a number: `int.frac × 10^e`.
#[derive(Default)]
struct Digits {
    /// Empty as long as nothing was worked out.
    int: String,
    frac: String,
    e: i64,
    /// Whether these are all. The last one after the mark is then not a zero.
    is_all: bool,
}

/// Where the digits of a number above zero come from.
enum Source {
    Division(Division),
    /// The number is this one divided by 10^tens.
    Cut {
        number: Box<dyn Cut>,
        tens: i64,
    },
    NearZero(NearZero),
}

/// A number from zero up that can be cut anywhere.
pub trait Cut {
    /// `⌊x · 10^places⌋`, and whether that is all of `x`.
    fn cut(&self, places: u32, fuel: &mut Fuel) -> Result<(Nat, bool), Stop>;
}

impl Shown {
    /// Refuses a number with too many digits before the mark. For one that was made without a function, everything shown is proven.
    pub fn new(value: &Value, has_function: bool, fuel: &mut Fuel) -> Result<Shown, Stop> {
        if let Some(value) = value.as_rat() {
            return Shown::fraction(value, fuel);
        }
        match value.visible_sign(fuel)? {
            Known::Yes(Ordering::Equal) => Shown::fraction(&Int::ZERO.into(), fuel),
            Known::Yes(sign) if value.is_in_sight(fuel)? => {
                Ok(Approximate::new(value, sign.is_lt(), has_function, fuel)?.shown(sign.is_lt(), value))
            }
            _ => Ok(Shown {
                negative: false,
                source: Source::NearZero(NearZero { value: value.clone(), has_function }),
                digits: Digits::default(),
                exact: exact(value),
            }),
        }
    }

    fn fraction(value: &Rat, fuel: &mut Fuel) -> Result<Shown, Stop> {
        let (division, digits) = Division::new(value, fuel)?;
        let exact = exact(&value.clone().into());
        Ok(Shown { negative: value.signum() < 0, source: Source::Division(division), digits, exact })
    }

    /// The number is `number` divided by 10^tens. If `tens` is not 0, `number` is at least 1.
    pub fn cut(negative: bool, number: Box<dyn Cut>, tens: i64, exact: Option<String>) -> Shown {
        Shown { negative, source: Source::Cut { number, tens }, digits: Digits::default(), exact }
    }

    /// The number with at most `wanted` digits after the mark, the same ones whatever was asked before.
    pub fn write(&mut self, wanted: u32, fuel: &mut Fuel) -> Result<Written, Stop> {
        Real::without_trace(fuel, |fuel| self.written(wanted.min(MOST_DIGITS), fuel))
    }

    fn written(&mut self, wanted: u32, fuel: &mut Fuel) -> Result<Written, Stop> {
        let digits = &mut self.digits;
        match &mut self.source {
            Source::Division(division) if digits.frac.len() < wanted as usize => {
                division.go_on(digits, wanted, fuel)?
            }
            Source::Cut { number, tens } if !digits.answer(wanted) => {
                *digits = Digits::cut(&**number, *tens, wanted, fuel)?;
            }
            Source::NearZero(number) if !digits.answer(wanted) => match number.seen_with(wanted, fuel)? {
                Some(mut shown) => return shown.written(wanted, fuel),
                None => *digits = Digits { int: "0".into(), frac: "0".repeat(wanted as usize), e: 0, is_all: false },
            },
            _ => {}
        }
        let shown = digits.frac.get(..wanted as usize).unwrap_or(&digits.frac);
        let more = !digits.is_all || shown.len() < digits.frac.len();
        Ok(Written {
            negative: self.negative,
            int: digits.int.clone(),
            frac: shown.into(),
            more,
            e: digits.e,
            exact: self.exact.clone().filter(|_| more),
        })
    }
}

fn exact(value: &Value) -> Option<String> {
    value.exact().map(|form| form.as_str().into())
}

/// A number that is as good as zero as far as [`Value::sign`] looks.
struct NearZero {
    value: Value,
    has_function: bool,
}

impl NearZero {
    /// The number with its sign, if the first digit is no more than a thousand places behind these.
    fn seen_with(&self, digits: u32, fuel: &mut Fuel) -> Result<Option<Shown>, Stop> {
        let places = (places_in_binary(digits) + LAST_SPARE) as i64;
        let Some(sign) = self.value.real.sign_within(places + 2, fuel)? else { return Ok(None) };
        let is_negative = sign == Sign::Negative;
        // Where the first digit stands may be read off the round number.
        let mut number = Approximate::new(&self.value, is_negative, true, fuel)?;
        let place = Digits::cut(&number, number.tens, 0, fuel)?.e.saturating_neg();
        number.has_function = self.has_function;
        Ok((place - PLACES_BEHIND <= digits.into()).then(|| number.shown(is_negative, &self.value)))
    }
}

impl Digits {
    /// Whether these are the digits that would be found if only so many were wanted.
    fn answer(&self, wanted: u32) -> bool {
        let Some(behind) = self.frac.as_bytes().get(wanted as usize..) else { return self.is_all };
        // Before a long row of nines it would be the round number, and before one of zeros perhaps none.
        self.is_all
            || !self.int.is_empty()
                && (behind.is_empty() || behind.iter().take(MOST_NINES).any(|digit| !b"09".contains(digit)))
    }

    fn cut(number: &dyn Cut, tens: i64, wanted: u32, fuel: &mut Fuel) -> Result<Digits, Stop> {
        let (units, is_all) = number.cut(wanted, fuel)?;
        let mut text = units.to_decimal(fuel)?;
        // The number is `text` divided by 10^scale.
        let scale = tens.saturating_add(wanted.into());
        let e = text.len() as i64 - 1 - scale;
        let is_scientific = tens > 0 && e < -LAST_PLAIN_PLACE;
        let after_mark = if is_scientific { text.len() - 1 } else { scale as usize };
        let zeros = (after_mark + 1).saturating_sub(text.len());
        text.insert_str(0, &"0".repeat(zeros));
        let mut frac = text.split_off(text.len() - after_mark);
        if text.len() > MOST_DIGITS as usize {
            return Err(Stop::TooBig);
        }
        if is_all {
            frac.truncate(frac.trim_end_matches('0').len());
        }
        Ok(Digits { int: text, frac, e: if is_scientific { e } else { 0 }, is_all })
    }
}

/// Long division, which goes on where it stopped.
struct Division {
    rest: Int,
    by: Int,
}

/// So many digits come from one step of the division.
const STEP: u32 = 18;
const STEP_FACTOR: i64 = 10_i64.pow(STEP);

impl Division {
    /// For the size of the value, with the digits before the mark.
    fn new(value: &Rat, fuel: &mut Fuel) -> Result<(Division, Digits), Stop> {
        let (mut rest, by) = (value.num().abs(), value.den().clone());
        let mut e = 0;
        let is_small = !rest.is_zero()
            && rest.bits() < by.bits()
            && rest.mul(&power_of_ten(LAST_PLAIN_PLACE.unsigned_abs(), fuel)?, fuel)? < by;
        if is_small {
            // The value is below 2^(1 − shift), so it has at least so many zeros after the mark.
            let shift = by.bits() as i64 - rest.bits() as i64;
            let zeros = decimal(shift - 1);
            rest = rest.mul(&power_of_ten(zeros.unsigned_abs(), fuel)?, fuel)?;
            e = -zeros;
            while rest < by {
                rest = rest.mul(&Int::from_i64(10), fuel)?;
                e -= 1;
            }
        }
        let (whole, rest) = rest.div_rem(&by, fuel)?.ok_or(Stop::TooBig)?;
        if whole.bits() as i64 > MOST_BITS {
            return Err(Stop::TooBig);
        }
        let int = whole.to_decimal(fuel)?;
        if int.len() > MOST_DIGITS as usize {
            return Err(Stop::TooBig);
        }
        let digits = Digits { int, frac: String::new(), e, is_all: rest.is_zero() };
        Ok((Division { rest, by }, digits))
    }

    fn go_on(&mut self, digits: &mut Digits, wanted: u32, fuel: &mut Fuel) -> Result<(), Stop> {
        while digits.frac.len() < wanted as usize && !digits.is_all {
            fuel.spend(CALL)?;
            let raised = self.rest.mul(&Int::from_i64(STEP_FACTOR), fuel)?;
            let (next, rest) = raised.div_rem(&self.by, fuel)?.ok_or(Stop::TooBig)?;
            // The rest is less than the divisor, so the quotient has no more digits than a step.
            let next = next.to_i64().unwrap_or(0);
            digits.frac.extend((0..STEP).rev().map(|place| char::from(b'0' + (next / 10_i64.pow(place) % 10) as u8)));
            digits.is_all = rest.is_zero();
            self.rest = rest;
        }
        if digits.is_all {
            digits.frac.truncate(digits.frac.trim_end_matches('0').len());
        }
        Ok(())
    }
}

/// A number above zero of which only approximations are at hand.
struct Approximate {
    digits: Real,
    /// The number is this one times 10^tens.
    size: Value,
    tens: i64,
    has_function: bool,
}

/// Binary digits beyond those that are shown. The first of these are nearly always enough.
const SPARE: [u64; 3] = [40, 200, 700];

/// The last digits that are looked at are so many places behind those that are shown.
const PLACES_BEHIND: i64 = 1000;

/// As many binary digits as these take.
const LAST_SPARE: u64 = 3323;

/// With fewer nines or zeros behind the last digit that digit is certain.
const MOST_NINES: usize = 900;

/// What an approximation says about the digits.
enum Look {
    Certain(Int),
    /// The number is next to a multiple of the last place, this one, and may lie on either side.
    Beside(Int),
}

impl Cut for Approximate {
    fn cut(&self, places: u32, fuel: &mut Fuel) -> Result<(Nat, bool), Stop> {
        let fives = Int::from_i64(5).pow(places.into(), fuel)?;
        let mut round = Int::ZERO;
        for spare in SPARE {
            match self.look(places, &fives, spare, fuel)? {
                Look::Certain(units) => return Ok((size(&units)?, false)),
                Look::Beside(units) => round = units,
            }
        }
        let place = Rat::new(round.clone(), fives.shl(places.into(), fuel)?, fuel)?.ok_or(Stop::TooBig)?;
        let number = times_power_of_ten(&self.size, self.tens, fuel)?;
        let Outcome::Val(difference) = number.sub(&place.into(), fuel)? else { return Err(Stop::TooBig) };
        let (units, is_all) = match difference.visible_sign(fuel)? {
            Known::Yes(Ordering::Equal) => (round, true),
            Known::Yes(Ordering::Greater) => (round, false),
            Known::Yes(Ordering::Less) => (round.sub(&Int::ONE), false),
            Known::Unknown => match self.look(places, &fives, LAST_SPARE, fuel)? {
                Look::Certain(units) => (units, false),
                Look::Beside(units) if self.has_function => (units, false),
                Look::Beside(_) => return Err(Stop::TooBig),
            },
        };
        Ok((size(&units)?, is_all))
    }
}

impl Approximate {
    /// For a number that is certainly not zero, and whose sign is known.
    fn new(value: &Value, negative: bool, has_function: bool, fuel: &mut Fuel) -> Result<Approximate, Stop> {
        let size = if negative { value.minus_this(fuel)? } else { value.clone() };
        // The number is at least 2^lead.
        let lead = size.real.msb(i64::MIN, fuel)?.ok_or(Stop::TooBig)?;
        let tens = if lead < SURELY_PLAIN { decimal(lead.saturating_neg()) + 1 } else { 0 };
        if lead >= MOST_BITS || tens > LARGEST_EXPONENT {
            return Err(Stop::TooBig);
        }
        let digits = if tens > LARGEST_EXACT {
            let whole = |value| Real::from_rat(Rat::from(Int::from_i64(value)));
            size.real.mul(&whole(10).ln().mul(&whole(tens)).exp())
        } else {
            times_power_of_ten(&size, tens, fuel)?.real
        };
        Ok(Approximate { digits, size, tens, has_function })
    }

    fn shown(self, negative: bool, value: &Value) -> Shown {
        let tens = self.tens;
        Shown::cut(negative, Box::new(self), tens, exact(value))
    }

    fn look(&self, places: u32, fives: &Int, spare: u64, fuel: &mut Fuel) -> Result<Look, Stop> {
        let bits = places_in_binary(places) + spare;
        let value = self.digits.approx(bits as i64, fuel)?.mul(fives, fuel)?;
        // With value = v · 5^places, x · 10^places · 2^below lies from value − fives to value + fives.
        let below = bits - u64::from(places);
        // The lower end counts as outside: a number that is exactly round is always found beside its place.
        let low = value.sub(fives).sub(&Int::ONE).shr(below);
        let high = value.add(fives).shr(below);
        Ok(if low == high { Look::Certain(low) } else { Look::Beside(value.shr_nearest(below)) })
    }
}

/// The digits of a number from zero up. Nobody asks for others.
pub fn size(units: &Int) -> Result<Nat, Stop> {
    if units.signum() < 0 { Err(Stop::TooBig) } else { Ok(units.magnitude()) }
}

/// So many binary digits are worth at least as much as these decimal ones.
pub fn places_in_binary(places: u32) -> u64 {
    // 3322 ÷ 1000 is a little more than log2(10).
    (u64::from(places) * 3322).div_ceil(1000)
}

/// So many decimal digits are worth at most as much as these binary ones, and one more is worth more.
pub fn decimal(bits: i64) -> i64 {
    ((i128::from(bits) * LOG10_OF_2) >> 64) as i64
}

pub fn power_of_ten(exponent: u64, fuel: &mut Fuel) -> Result<Int, Stop> {
    Int::from_i64(10).pow(exponent, fuel)
}

/// Beyond this exponent the digits come from the logarithm of the power of ten, and the power itself is made only where they do not tell.
const LARGEST_EXACT: i64 = 5000;

fn times_power_of_ten(x: &Value, tens: i64, fuel: &mut Fuel) -> Result<Value, Stop> {
    let whole = |value| Value::from(Int::from_i64(value));
    let Outcome::Val(power) = whole(10).pow(&whole(tens), fuel)? else { return Err(Stop::TooBig) };
    match x.mul(&power, fuel)? {
        Outcome::Val(value) => Ok(value),
        _ => Err(Stop::TooBig),
    }
}
