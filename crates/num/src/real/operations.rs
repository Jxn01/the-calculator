//! What each operation asks of its operands, and why the result is then at most 1 unit off.
//!
//! In the comments a unit is one in the last place of the result, 2^-bits. An operand's error is what it adds to the result, in units.
use super::{Lead, Pause, Real, Sign, Work, functions};
use crate::bound::MOST_DIGITS;
use crate::{Fuel, Int, Rat, Stop, consts};
use alloc::rc::Rc;
use alloc::vec::Vec;
use core::mem;

pub(super) enum Operation {
    Rat(Rc<Rat>),
    Pi,
    E,
    Ln2,
    /// `Σ B(2k) ÷ (2k (2k − 1) n^(2k − 1))` for a whole number `n` above zero.
    Stirling(Rc<Int>),
    /// `n!`, the same by its logarithm, and as a product.
    Factorial(Rc<Int>, Real, Real),
    /// `1 · 2 · … · n`
    Product(Rc<Int>),
    /// Some number above zero and below any whose first digit can be reached.
    AlmostZero,
    Add(Real, Real),
    Neg(Real),
    Mul(Real, Real),
    Inv(Real),
    Root(Real, u32),
    Exp(Real),
    Ln(Real),
    Sin(Real),
    Cos(Real),
    Atan(Real),
    /// The last number, which is no more than 2 to this power away from the first one.
    Near(Real, i64, Real),
}

/// Beyond this, a root goes by logarithms: a whole number of `k` times the digits would take longer. Measured, the two are even
/// somewhere from 16 to 32.
const ROOT_BY_LOGARITHM: u32 = 20;

/// For so many binary digits a factorial is worked out by its logarithm, and beyond by the product if a proof may need all of it.
const MOST_BY_LOGARITHM: u64 = 1 << 12;

/// Exponents of e are at most 2 to this power in size.
const LARGEST_EXPONENT: i64 = 40;

/// The highest digit is seldom further below the bound on the size than this. Operands are asked for as many digits as that takes: asked
/// for too few, they would be worked out twice, and in a long chain each link as often as there are links above it.
const USUAL_GAP: i64 = 3;

impl Operation {
    pub(super) fn looseness(&self) -> u64 {
        match self {
            Operation::Add(a, b) if is_loose(a, b) => a.0.looseness + b.0.looseness,
            Operation::Add(..) => 2,
            Operation::Neg(x) => x.0.looseness,
            _ => 1,
        }
    }

    /// An upper bound: the size is at most 2^top. The digits that `bits` of them will take from the operands are a guess here, as the sizes
    /// are not known yet; a wrong one only costs time.
    pub(super) fn top(&self, bits: i64) -> Result<i64, Pause<'_>> {
        Ok(match self {
            Operation::Rat(x) if x.is_zero() => -super::LIMIT,
            Operation::Rat(x) => length(x.num()) - length(x.den()) + 1,
            Operation::Pi | Operation::E => 2,
            Operation::Ln2 | Operation::Cos(_) => 0,
            // At most 1 ÷ 12n.
            Operation::Stirling(n) => -2 - length(n),
            Operation::Factorial(_, by_logarithm, _) => by_logarithm.first_top(bits)?,
            Operation::Product(n) => Int::bits_of_factorial(machine_word(n)?) as i64,
            Operation::AlmostZero => -1 << LARGEST_EXPONENT,
            Operation::Add(a, b) if is_loose(a, b) => {
                a.top_of_terms(bits)?.max(b.top_of_terms(bits)?) + super::loose_digits(a.0.looseness + b.0.looseness)
            }
            Operation::Add(a, b) => a.top(bits)?.max(b.top(bits)?) + 1,
            Operation::Neg(x) => x.first_top(bits)?,
            Operation::Mul(a, b) if a.is_same(b) => 2 * a.close_top_of_factor(bits + 5)?,
            Operation::Mul(a, b) => a.close_top(bits + 5)? + b.close_top(bits + 5)?,
            Operation::Inv(x) => -lead_of_divisor(x, bits)?.bit,
            Operation::Root(_, 0) => return Err(Stop::TooBig.into()),
            Operation::Root(x, k) => ceil_div(x.top(bits + 4)?, *k),
            Operation::Exp(x) => top_of_exp(x, bits)?,
            Operation::Ln(x) => {
                // With 2^bit ≤ x ≤ 2^top the logarithm to base 2 is no larger than the larger of these, and the natural one is smaller.
                let furthest = lead_for_ln(x, bits)?.abs().max(x.top(0)?.abs());
                i64::from(furthest.unsigned_abs().checked_ilog2().unwrap_or(0)) + 1
            }
            Operation::Sin(x) => x.top(bits + 3)?.min(0),
            Operation::Atan(x) => x.top(bits + 3)?.min(1),
            Operation::Near(x, rest, _) => x.top(bits + 3)?.max(*rest) + 1,
        })
    }

    /// The value times 2^bits, at most `looseness` off. `size` is `bits` and the first bound on the size together, and at least 1.
    pub(super) fn value(&self, bits: i64, size: u64, work: &mut Work) -> Result<Int, Pause<'_>> {
        match self {
            Operation::Rat(x) => Ok(fraction(x, bits, work.fuel)?),
            Operation::Pi => Ok(constant(consts::pi, bits, work.fuel)?),
            Operation::E => Ok(constant(consts::e, bits, work.fuel)?),
            Operation::Ln2 => Ok(constant(consts::ln2, bits, work.fuel)?),
            Operation::Stirling(n) => Ok(functions::stirling(n, bits as u64, work.fuel)?),
            Operation::Factorial(n, by_logarithm, product) => {
                let short = n.to_i64().map(i64::unsigned_abs).filter(|n| Int::bits_of_factorial(*n) <= MOST_DIGITS);
                if short.is_none() || size <= MOST_BY_LOGARITHM {
                    return by_logarithm.value(bits);
                }
                // Asked for down to the point it is there to the last digit.
                let product = product.value(0)?;
                Ok(if bits < 0 {
                    product.shr_rounded(bits.unsigned_abs())
                } else {
                    shifted(&product, bits, work.fuel)?
                })
            }
            Operation::Product(n) => Ok(shifted(&Int::factorial(machine_word(n)?, work.fuel)?, bits, work.fuel)?),
            Operation::AlmostZero => Err(Stop::TooBig.into()),
            // An eighth of a unit for the first one and one for how far away it is.
            Operation::Near(x, rest, _) if *rest <= -3 - bits => Ok(x.value(bits + 3)?.shr_nearest(3)),
            Operation::Near(_, _, x) => x.value(bits),
            Operation::Add(a, b) if is_loose(a, b) => Ok(a.loose_value(bits)?.add(&b.loose_value(bits)?)),
            Operation::Add(a, b) => Ok(a.value(bits)?.add(&b.value(bits)?)),
            Operation::Neg(x) => Ok(x.loose_value(bits)?.neg()),
            Operation::Mul(a, b) => product(a, b, bits, work.fuel),
            Operation::Inv(x) => inverse(x, bits, work.fuel),
            Operation::Root(x, k) => root(x, *k, bits, size, work),
            Operation::Exp(x) => {
                if beyond_limit(x)?.is_some() {
                    return Err(Stop::TooBig.into());
                }
                // e^x · 2^bits is at most 2^size, and an error of 2^-(size + 3) in x changes it by 1/8 of a unit.
                let scale = size + 3;
                let x = x.value(scale as i64)?;
                Ok(functions::exp(&x, scale, bits, work)?)
            }
            Operation::Ln(x) => {
                // An error in x counts divided by x, which is at least 2^bit: 1/16 of a unit, or little more as x itself may be less.
                let bit = lead_for_ln(x, bits)?;
                let scale = bits.max(0) + 4 - bit;
                Ok(functions::ln(&x.value(scale)?, scale, bits.max(0) as u64, work)?
                    .shr_nearest(bits.min(0).unsigned_abs()))
            }
            // These two change by no more than x does: 1/8 of a unit. As they are at most 1, `bits` is at least 1 here.
            Operation::Sin(x) if is_its_own(x, bits)? => Ok(x.value(bits + 2)?.shr_nearest(2)),
            Operation::Sin(x) => Ok(functions::sin(&x.value(bits + 3)?, bits as u64, work)?),
            Operation::Cos(x) => Ok(functions::cos(&x.value(bits + 3)?, bits as u64, work)?),
            Operation::Atan(x) if is_its_own(x, bits)? => Ok(x.value(bits + 2)?.shr_nearest(2)),
            Operation::Atan(x) => arctangent(x, bits, work),
        }
    }

    /// Moves the operands out and leaves a constant behind.
    pub(super) fn take_operands(&mut self, taken: &mut Vec<Real>) {
        use Operation::*;
        if let Rat(_) | Pi | E | Ln2 | Stirling(_) | AlmostZero = self {
            return;
        }
        match mem::replace(self, Pi) {
            Rat(_) | Pi | E | Ln2 | Stirling(_) | Product(_) | AlmostZero => {}
            Add(a, b) | Mul(a, b) | Factorial(_, a, b) | Near(a, _, b) => taken.extend([a, b]),
            Neg(x) | Inv(x) | Root(x, _) | Exp(x) | Ln(x) | Sin(x) | Cos(x) | Atan(x) => taken.push(x),
        }
    }
}

impl Operation {
    pub(super) fn operands(&self) -> [Option<&Real>; 2] {
        use Operation::*;
        match self {
            Add(a, b) | Mul(a, b) => [Some(a), Some(b).filter(|b| !a.is_same(b))],
            Near(_, _, x) | Neg(x) | Inv(x) | Root(x, _) | Exp(x) | Ln(x) | Sin(x) | Cos(x) | Atan(x) => {
                [Some(x), None]
            }
            _ => [None, None],
        }
    }
}

/// Whether a sum takes its two operands as they are remembered, or rounded because they would be too loose together.
fn is_loose(a: &Real, b: &Real) -> bool {
    a.0.looseness + b.0.looseness <= super::MOST_LOOSENESS
}

fn machine_word(n: &Int) -> Result<u64, Stop> {
    n.to_i64().map(i64::unsigned_abs).ok_or(Stop::TooBig)
}

fn length(x: &Int) -> i64 {
    x.bits() as i64
}

fn ceil_div(a: i64, k: u32) -> i64 {
    -(-a).div_euclid(k.into())
}

/// `x · 2^by`, rounded down.
pub(super) fn shifted(x: &Int, by: i64, fuel: &mut Fuel) -> Result<Int, Stop> {
    if by < 0 { Ok(x.shr(by.unsigned_abs())) } else { x.shl(by.unsigned_abs(), fuel) }
}

/// Rounded down at half a unit first, and then to the nearest unit: half a unit off at most.
fn fraction(x: &Rat, bits: i64, fuel: &mut Fuel) -> Result<Int, Stop> {
    if x.to_int().is_some() {
        // The digits dropped are not paid for, so they are not read.
        return if bits < 0 { Ok(x.num().shr_rounded(bits.unsigned_abs())) } else { shifted(x.num(), bits, fuel) };
    }
    let halves = bits + 1;
    let num = if halves > 0 { &shifted(x.num(), halves, fuel)? } else { x.num() };
    let den = if halves < 0 { &shifted(x.den(), -halves, fuel)? } else { x.den() };
    Ok(num.divide_down(den, fuel)?.0.shr_nearest(1))
}

type Constant = fn(u64, &mut Fuel) -> Result<Int, Stop>;

/// Digits left of the point are cut off a value with four more: 1/16 of a unit, and half a unit for rounding.
fn constant(constant: Constant, bits: i64, fuel: &mut Fuel) -> Result<Int, Stop> {
    match u64::try_from(bits) {
        Ok(bits) => constant(bits, fuel),
        Err(_) => Ok(constant(4, fuel)?.shr_nearest(4 + bits.unsigned_abs())),
    }
}

/// With a = A + α and b = B + β, a·b is off by α·b + β·a − α·β. Each of the first two is at most 1/8 of a unit by the choice of digits,
/// the last at most 1/128, and rounding takes half a unit.
fn product<'a>(a: &'a Real, b: &'a Real, bits: i64, fuel: &mut Fuel) -> Result<Int, Pause<'a>> {
    let (a_bits, b_bits) = (bits + b.top(bits)? + 3, bits + a.top(bits)? + 3);
    let dropped = a_bits + b_bits - bits;
    if dropped <= 6 {
        // The bounds have become better since the first one, and by them the product is at most one unit.
        return Ok(Int::ZERO);
    }
    let left = a.value(a_bits)?;
    // The same number twice takes a square, which is less work.
    let whole = if a.is_same(b) { left.mul(&left, fuel)? } else { left.mul(&b.value(b_bits)?, fuel)? };
    Ok(whole.shr_nearest(dropped.unsigned_abs()))
}

/// With |x| ≥ 2^bit, an error of 2^-scale in x changes 1/x by at most 2 · 2^-scale ÷ x²: with this scale, 1/4 of a unit.
fn inverse<'a>(x: &'a Real, bits: i64, fuel: &mut Fuel) -> Result<Int, Pause<'a>> {
    let scale = scale_of_divisor(lead_of_divisor(x, bits)?.bit, bits);
    let divisor = x.value(scale)?;
    let one = shifted(&Int::ONE, bits + scale + 1, fuel)?;
    let halves = one.div_floor(&divisor, fuel)?.ok_or(Stop::TooBig)?;
    Ok(halves.shr_nearest(1))
}

fn scale_of_divisor(bit: i64, bits: i64) -> i64 {
    bits + 3 - 2 * bit
}

/// The first look is already as deep as the inverse to `bits` digits will need. Of a very large inverse so many are seldom wanted: who asks for
/// its size cannot say how few would do.
fn lead_of_divisor(x: &Real, bits: i64) -> Result<Lead, Pause<'_>> {
    let likely = x.top(bits + 7)? - USUAL_GAP;
    if likely < -super::MOST_EXPECTED {
        return x.lead(super::MOST_EXPECTED - likely, i64::MAX)?.ok_or(Pause::Stop(Stop::TooBig));
    }
    // Zero is not allowed here. Its digits are looked for until the budget or the size limit ends it.
    x.lead(scale_of_divisor(likely, bits), i64::MAX)?.ok_or(Pause::Stop(Stop::TooBig))
}

/// The highest digit of the argument of a logarithm, which has to be above zero.
fn lead_for_ln(x: &Real, bits: i64) -> Result<i64, Pause<'_>> {
    let likely = x.top(bits.max(0) + 7)? - USUAL_GAP;
    match x.lead(bits.max(0) + 4 - likely, i64::MAX)? {
        Some(Lead { bit, sign: Sign::Positive }) => Ok(bit),
        _ => Err(Stop::TooBig.into()),
    }
}

/// With x ≥ 2^bit, an error of 2^-scale in x changes the root by at most 2^-scale · 2^(bit/k − bit): with this scale, 1/4 of a unit.
fn root<'a>(x: &'a Real, k: u32, bits: i64, size: u64, work: &mut Work) -> Result<Int, Pause<'a>> {
    let scale_for = |bit: i64| (bits + 2 - bit + ceil_div(bit, k)).max(3 - bit);
    // A number of at most 2^(−k · bits) has a root of at most one unit.
    let limit = i64::from(k).saturating_mul(bits).saturating_add(1);
    let Some(lead) = x.lead(scale_for(x.top(bits)? - USUAL_GAP), limit)? else { return Ok(Int::ZERO) };
    if lead.sign == Sign::Negative {
        return Err(Stop::TooBig.into());
    }
    let scale = scale_for(lead.bit);
    let x = x.value(scale)?;
    if k > ROOT_BY_LOGARITHM {
        // The root is at most 2^size units, so the logarithm needs 5 digits more than that: 1/16 of a unit with the error of dividing.
        let digits = size + 5;
        let ln = functions::ln(&x, scale, digits, work)?.divide(&Int::from_i64(k.into()), work.fuel)?.0;
        return Ok(functions::exp(&ln, digits, bits, work)?);
    }
    // Rounded down at half a unit first: the root of a whole number rounded down does not see what is cut off behind the point.
    let power = shifted(&x, i64::from(k) * (bits + 1) - scale, work.fuel)?;
    let (halves, _) = power.root(k, work.fuel)?.ok_or(Stop::TooBig)?;
    Ok(halves.shr_nearest(1))
}

/// e^x ≤ 2^top, for an x known to 8 binary digits.
fn top_of_exp(x: &Real, bits: i64) -> Result<i64, Pause<'_>> {
    let expected = bits.max(0) + 8;
    x.top(expected)?;
    match beyond_limit(x)? {
        Some(Sign::Negative) => return Ok(-1 << LARGEST_EXPONENT),
        Some(Sign::Positive) => return Err(Stop::TooBig.into()),
        None => {}
    }
    // For results that are not large, this is all that `bits` digits of them need.
    x.prepare(expected)?;
    let above = x.value(8)?.add(&Int::ONE).to_i64().ok_or(Stop::TooBig)?;
    Ok(functions::exponent_of_two_above(above, 8))
}

/// The sign of an exponent above the limit in size. The number itself decides and not the bound on its size, as that depends on how the
/// number was made. Only for a number that is less than 2^-62 above the limit may the answer be either.
pub(super) fn beyond_limit(x: &Real) -> Result<Option<Sign>, Pause<'_>> {
    const DIGITS: i64 = 64;
    let top = x.top(DIGITS)?;
    if top <= LARGEST_EXPONENT {
        return Ok(None);
    }
    // A number that is far above the limit shows it by its first digits.
    let Some(lead) = x.lead(8 - top, 0)? else { return Ok(None) };
    let is_beyond = lead.bit > LARGEST_EXPONENT || {
        // At the limit itself the value is at most 1 more than the limit, so 2 more are certain.
        let less = x.value(DIGITS)?.abs().sub(&Int::from_i64(2));
        less.bits() as i64 > LARGEST_EXPONENT + DIGITS
    };
    Ok(is_beyond.then_some(lead.sign))
}

/// Whether the sine and the arctangent of `x` are nearer to it than 1/8 of a unit: they differ from it by less than x³ ÷ 2. All the digits of a
/// tiny number are zeros at first, and its own ones need not be worked out from as many.
fn is_its_own(x: &Real, bits: i64) -> Result<bool, Pause<'_>> {
    Ok(x.top(bits + 3)? < -bits / 3 - 1)
}

/// The arctangent changes by at most 1/(1 + x²) of what x does: 1/8 of a unit for a small x, much less for x ≥ 2^bit.
fn arctangent<'a>(x: &'a Real, bits: i64, work: &mut Work) -> Result<Int, Pause<'a>> {
    let scale_for = |bit: i64| (bits + 5 - 2 * bit).max(3 - bit);
    let top = x.top(bits)?;
    let scale = match top {
        ..=4 => bits + 3,
        _ => match x.lead(scale_for(top - USUAL_GAP), 1)? {
            Some(lead) if lead.bit > 0 => scale_for(lead.bit),
            _ => bits + 3,
        },
    };
    // The arctangent is below 2, so `bits` is not negative here.
    Ok(functions::atan(&x.value(scale)?, scale, bits.unsigned_abs(), work)?)
}
