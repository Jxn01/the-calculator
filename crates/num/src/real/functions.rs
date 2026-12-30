//! Functions of whole numbers that stand for fractions: `x` at a scale `s` means x/2^s, taken as exact.
//!
//! In the comments a unit is one in the last place at the scale that the sentence is about. What is worked out with more digits than
//! asked for is rounded once at the end, which takes half a unit of the result.
use super::Work;
use super::operations::shifted;
use crate::root::log2;
use crate::{Fuel, Int, Stop, consts};
use alloc::vec::Vec;

/// log2(e) · 2^60, rounded down.
const LOG2_OF_E: i128 = 1_663_314_137_230_540_311;

/// π and ln 2 with the most digits that one evaluation has needed so far.
#[derive(Default)]
pub(super) struct Constants {
    pi: Option<(u64, Int)>,
    ln2: Option<(u64, Int)>,
}

impl Work<'_> {
    /// π · 2^bits, at most 1 off.
    fn pi(&mut self, bits: u64) -> Result<Int, Stop> {
        remembered(&mut self.constants.pi, consts::pi, bits, self.fuel)
    }

    /// ln 2 · 2^bits, at most 1 off.
    fn ln2(&mut self, bits: u64) -> Result<Int, Stop> {
        remembered(&mut self.constants.ln2, consts::ln2, bits, self.fuel)
    }
}

fn remembered(
    place: &mut Option<(u64, Int)>,
    constant: fn(u64, &mut Fuel) -> Result<Int, Stop>,
    bits: u64,
    fuel: &mut Fuel,
) -> Result<Int, Stop> {
    if let Some((most, value)) = place
        && *most >= bits
    {
        fuel.spend(bits / 32)?;
        return Ok(value.shr_nearest(*most - bits));
    }
    let value = constant(bits, fuel)?;
    *place = Some((bits, value.clone()));
    Ok(value)
}

/// The least whole n with e^x ≤ 2^n, or one more, for x at a scale of at most 60.
pub(super) fn exponent_of_two_above(x: i64, scale: u32) -> i64 {
    let factor = if x > 0 { LOG2_OF_E + 1 } else { LOG2_OF_E };
    -((-(i128::from(x) * factor)) >> (60 + scale)) as i64
}

/// e^x · 2^bits for x at a `scale` of at least s + 3, where 2^s is a bound for the result. At most 5/8 of a unit off.
pub(super) fn exp(x: &Int, scale: u64, bits: i64, work: &mut Work) -> Result<Int, Stop> {
    // e^x = 2^k · e^r with k the whole number next to x ÷ ln 2, so |r| ≤ ln 2 ÷ 2 and a little.
    let coarse = shifted(x, 16 - scale as i64, work.fuel)?.to_i64().ok_or(Stop::TooBig)?;
    let k = ((i128::from(coarse) * LOG2_OF_E + (1 << 75)) >> 76) as i64;
    // Relative to the result, ln 2 taken k times is off by less than 2^-(s + 7), and the power of e by less than that.
    let wide = scale + 4 + length(k);
    let x = x.shl(wide - scale, work.fuel)?;
    let r = if k == 0 { x } else { x.sub(&work.ln2(wide)?.mul(&Int::from_i64(k), work.fuel)?) };
    let power = exp_near_zero(&r, wide, work.fuel)?;
    let dropped = u64::try_from(wide as i64 - k - bits).map_err(|_| Stop::TooBig)?;
    Ok(power.shr_nearest(dropped))
}

/// ln x · 2^bits for an x above zero at any scale, also a negative one. At most 3/4 of a unit off.
pub(super) fn ln(x: &Int, scale: i64, bits: u64, work: &mut Work) -> Result<Int, Stop> {
    // x = f · 2^k with f from 1/2 to 1.
    let length_of_x = x.bits() as i64;
    let k = length_of_x - scale;
    // ln 2 taken k times is off by up to 2^length(k) units, f by 1 when digits are cut off, and its logarithm then by 2 and 1 of its own.
    let wide = bits + 4 + length(k);
    let part = ln_from_half(&shifted(x, wide as i64 - length_of_x, work.fuel)?, wide, work)?;
    let sum = if k == 0 { part } else { work.ln2(wide)?.mul(&Int::from_i64(k), work.fuel)?.add(&part) };
    Ok(sum.shr_nearest(wide - bits))
}

/// Stirling's series is not taken further than this.
const MOST_OF_SERIES: u64 = 1000;

/// `Σ B(2k) ÷ (2k (2k − 1) n^(2k − 1)) · 2^bits` for an `n` above zero, less than 1 unit off. What is left out is never larger than the first
/// term that is left out.
pub(super) fn stirling(n: &Int, bits: u64, fuel: &mut Fuel) -> Result<Int, Stop> {
    // Term `k` is at most 4 · (2k − 2)! ÷ (6^2k · n^(2k − 1)): so many binary digits after the mark are empty.
    let empty = |k: u64| {
        let lowered = (2 * k - 1) * (n.bits() - 1) + 5 * k;
        let raised = (2 * k - 2) * u64::from((2 * k - 2).bit_width()) + 2;
        lowered.saturating_sub(raised)
    };
    // All that is left out is at most a quarter of a unit.
    let terms = (0..MOST_OF_SERIES).find(|terms| empty(terms + 1) >= bits + 2).ok_or(Stop::TooBig)?;
    // Counted in units so small that rounding every term down costs no more than that.
    let unit = bits + 12;
    let mut sum = Int::ZERO;
    let mut power = n.clone();
    let square = n.mul(n, fuel)?;
    for (k, tangent) in (1..).zip(tangents(terms, fuel)?) {
        // B(2k) ÷ 2k = ± tangent ÷ (4^k (4^k − 1))
        let four = Int::ONE.shl(2 * k, fuel)?;
        let below =
            four.mul(&four.sub(&Int::ONE), fuel)?.mul(&Int::from_i64(2 * k as i64 - 1), fuel)?.mul(&power, fuel)?;
        let term = tangent.shl(unit, fuel)?.div_floor(&below, fuel)?.ok_or(Stop::TooBig)?;
        sum = if k % 2 == 1 { sum.add(&term) } else { sum.sub(&term) };
        power = power.mul(&square, fuel)?;
    }
    Ok(sum.shr_nearest(unit - bits))
}

/// The first tangent numbers, 1, 2, 16, 272, …, which are the Bernoulli numbers without their fractions.
///
/// Brent and Harvey, "Fast computation of Bernoulli, Tangent and Secant numbers", algorithm 1.
fn tangents(count: u64, fuel: &mut Fuel) -> Result<Vec<Int>, Stop> {
    let mut numbers = Vec::new();
    let mut factorial = Int::ONE;
    for k in 1..=count as i64 {
        numbers.push(factorial.clone());
        factorial = factorial.mul(&Int::from_i64(k), fuel)?;
    }
    for k in 1..count as usize {
        let mut before = Int::ZERO;
        for (j, number) in (0..).zip(numbers.iter_mut().skip(k)) {
            let kept = number.mul(&Int::from_i64(j + 2), fuel)?;
            let moved = if j == 0 { Int::ZERO } else { before.mul(&Int::from_i64(j), fuel)? };
            *number = kept.add(&moved);
            before = number.clone();
        }
    }
    Ok(numbers)
}

/// sin x · 2^bits for x at the scale `bits` + 3. At most 3/4 of a unit off.
pub(super) fn sin(x: &Int, bits: u64, work: &mut Work) -> Result<Int, Stop> {
    // The sine is the cosine of x − π/2.
    cos_from(x, bits, true, work)
}

/// cos x · 2^bits for x at the scale `bits` + 3. At most 3/4 of a unit off.
pub(super) fn cos(x: &Int, bits: u64, work: &mut Work) -> Result<Int, Stop> {
    cos_from(x, bits, false, work)
}

fn cos_from(x: &Int, bits: u64, quarter_turn: bool, work: &mut Work) -> Result<Int, Stop> {
    let scale = bits + 3;
    let digits = bits + 4;
    // Taking π away as often as it goes makes its error as many times larger, which is less than 2^whole times.
    let whole = x.bits().saturating_sub(scale);
    let wide = digits + 2 + whole;
    let pi = work.pi(wide)?;
    let (half_turns, mut rest) = x.shl(wide - scale, work.fuel)?.divide_down(&pi, work.fuel)?;
    if quarter_turn {
        rest = rest.sub(&pi.shr(1));
    }
    // With π, the digits cut off here and the cosine itself, less than 3 of 16 units.
    let cos = cos_near_zero(&rest.shr(wide - digits), digits, work.fuel)?;
    let cos = if half_turns.is_even() { cos } else { cos.neg() };
    Ok(cos.shr_nearest(digits - bits))
}

/// arctan x · 2^bits for x at any scale, also a negative one. At most 5/8 of a unit off.
pub(super) fn atan(x: &Int, scale: i64, bits: u64, work: &mut Work) -> Result<Int, Stop> {
    // At most 1 of 32 units each for the argument, the arctangent and π/2.
    let wide = bits + 5;
    let size = x.abs();
    let angle = if size.is_zero() || size.bits() as i64 <= scale {
        atan_to_one(&shifted(&size, wide as i64 - scale, work.fuel)?, wide, work)?
    } else {
        // For x ≥ 1 it is π/2 less the arctangent of 1/x.
        let inverse = shifted(&Int::ONE, wide as i64 + scale, work.fuel)?.div_floor(&size, work.fuel)?;
        let rest = atan_to_one(&inverse.ok_or(Stop::TooBig)?, wide, work)?;
        work.pi(wide)?.shr(1).sub(&rest)
    };
    let angle = if x.signum() < 0 { angle.neg() } else { angle };
    Ok(angle.shr_nearest(wide - bits))
}

fn length(k: i64) -> u64 {
    k.unsigned_abs().bit_width().into()
}

/// How far a function's argument is halved before its series: many halvings save terms, few save squarings.
fn halvings(argument: &Int, scale: u64) -> u64 {
    // Twice the cube root of the number of digits is about the best. It is at least 2, so the argument ends up below 1/4.
    let wanted = 2 * (1_u64..).take_while(|root| root * root * root < scale.max(2)).count() as u64;
    // An argument below 2^-n already needs n halvings less.
    (wanted + argument.bits()).saturating_sub(scale)
}

/// Σ z^i ÷ (d(1) · … · d(i)) from i = 0, for |z| ≤ 1/2 and whole numbers d(1) ≥ 1, d(i) ≥ 2. At most 16 units off, also if z is 1 off.
pub(super) fn series(z: &Int, scale: u64, divisor: impl Fn(u64) -> u64, fuel: &mut Fuel) -> Result<Int, Stop> {
    // The first term left out is less than half a unit, and all after it together are no more than that one.
    let gain = scale.saturating_sub(z.bits());
    let (mut terms, mut smaller) = (0, 0);
    while smaller <= scale {
        fuel.spend(1)?;
        terms += 1;
        smaller += gain + u64::from(divisor(terms).ilog2());
    }
    // The terms are taken in groups with common powers of z, so that there are about 2·√terms long multiplications (Smith's method).
    let group = terms.isqrt().max(1);
    let mut powers = alloc::vec![Int::ONE.shl(scale, fuel)?];
    for _ in 0..group {
        let Some(last) = powers.last() else { break };
        let next = last.mul(z, fuel)?.shr(scale);
        powers.push(next);
    }
    let top_power = powers.pop().unwrap_or(Int::ZERO);
    // Every step divides the error so far by d, so the few units that it adds never pile up.
    let mut sum = Int::ZERO;
    for i in (0..terms).rev() {
        sum = sum.divide(&Int::from_i64(divisor(i + 1) as i64), fuel)?.0;
        if (i + 1) % group == 0 {
            sum = sum.mul(&top_power, fuel)?.shr(scale);
        }
        if let Some(power) = powers.get((i % group) as usize) {
            sum = sum.add(power);
        }
    }
    Ok(sum)
}

/// e^x for |x| ≤ 1, at most 1 unit off.
pub(super) fn exp_near_zero(x: &Int, scale: u64, fuel: &mut Fuel) -> Result<Int, Stop> {
    let halvings = halvings(x, scale);
    // Squaring doubles the relative error. The series is 16 units off, and e and the roundings on the way make less than 3 times that.
    let wide = scale + halvings + 8;
    // x halved so often, at the wide scale: both shifts together.
    let mut power = series(&x.shl(8, fuel)?, wide, |i| i, fuel)?;
    for _ in 0..halvings {
        power = power.mul(&power, fuel)?.shr(wide);
    }
    Ok(power.shr_nearest(wide - scale))
}

/// cos x for |x| ≤ 4, at most 1 unit off.
pub(super) fn cos_near_zero(x: &Int, scale: u64, fuel: &mut Fuel) -> Result<Int, Stop> {
    let halvings = halvings(x, scale);
    // With v(x) = 2 − 2·cos x, v(2x) = v(x)·(4 − v(x)): every doubling makes the error at most 4 times as large and adds 1 unit.
    // It starts with 32 units, and the cosine has half the error of v.
    let wide = scale + 2 * halvings + 6;
    let x = x.shl(halvings + 6, fuel)?;
    let square = x.mul(&x, fuel)?.shr(wide);
    let one = Int::ONE.shl(wide, fuel)?;
    let mut v = one.sub(&series(&square.neg(), wide, |i| (2 * i - 1) * (2 * i), fuel)?).shl(1, fuel)?;
    for _ in 0..halvings {
        v = v.shl(2, fuel)?.sub(&v.mul(&v, fuel)?.shr(wide));
    }
    Ok(one.shl(1, fuel)?.sub(&v).shr_nearest(wide - scale + 1))
}

/// ln x for x from 1/2 to 1, at most 1 unit off.
pub(super) fn ln_from_half(x: &Int, scale: u64, work: &mut Work) -> Result<Int, Stop> {
    // ln 2 · 2^31, for the estimate from the logarithm to base 2, which comes times 2^32.
    const LN2: i64 = 1_488_522_236;
    let estimate = ((log2(&x.magnitude()) as i64 - ((scale as i64) << 32)) * LN2) >> 31;
    // ln x = y + 2·artanh((x − e^y) ÷ (x + e^y)), and with u twice that fraction the last part is u + u³/12 + …
    invert(estimate, scale, 12, work, |y, wide, work| {
        let x = shifted(x, wide as i64 - scale as i64, work.fuel)?;
        let power = exp_near_zero(y, wide, work.fuel)?;
        quotient(&x.sub(&power).shl(1, work.fuel)?, &x.add(&power), wide, work.fuel)
    })
}

/// arctan x for x from 0 to 1, at most 1 unit off.
pub(super) fn atan_to_one(x: &Int, scale: u64, work: &mut Work) -> Result<Int, Stop> {
    let estimate = estimate_atan(shifted(x, 32 - scale as i64, work.fuel)?.to_i64().ok_or(Stop::TooBig)?);
    // arctan x = y + arctan u with u = (x·cos y − sin y) ÷ (cos y + x·sin y), and the last part is u − u³/3 + …
    invert(estimate, scale, -3, work, |y, wide, work| {
        let x = shifted(x, wide as i64 - scale as i64, work.fuel)?;
        let cos = cos_near_zero(y, wide, work.fuel)?;
        let sin = cos_near_zero(&work.pi(wide)?.shr(1).sub(y), wide, work.fuel)?;
        let above = x.mul(&cos, work.fuel)?.shr(wide).sub(&sin);
        let below = x.mul(&sin, work.fuel)?.shr(wide).add(&cos);
        quotient(&above, &below, wide, work.fuel)
    })
}

/// Digits that the inverse functions work with beyond those asked for. Before these are rounded away the value is at most 8 units off:
/// up to 5 from u, 2 from its cube and 1 from the terms left out.
const SPARE: u64 = 5;

/// Finds a value y of an inverse function to `scale` digits, from an estimate at the scale 32 that is right to about 30 digits.
///
/// `miss` works out a small u, at most 5 units off, so that y + u + u³ ÷ `cube` is right but for less than u^5. One step makes five times
/// as many digits right, so nearly all the work is in the last one. How small u is decides when to stop: nothing depends on the estimate.
fn invert<F>(estimate: i64, scale: u64, cube: i64, work: &mut Work, miss: F) -> Result<Int, Stop>
where
    F: Fn(&Int, u64, &mut Work) -> Result<Int, Stop>,
{
    let full = scale + SPARE;
    let (mut y, mut at, mut right) = (Int::from_i64(estimate), 32, 30);
    loop {
        let wide = full.min(5 * right);
        y = shifted(&y, wide as i64 - at as i64, work.fuel)?;
        let u = miss(&y, wide, work)?;
        let square = u.mul(&u, work.fuel)?.shr(wide);
        y = y.add(&u).add(&square.mul(&u, work.fuel)?.shr(wide).divide(&Int::from_i64(cube), work.fuel)?.0);
        // |u| is less than 2^-zeros.
        let zeros = wide.saturating_sub(u.bits());
        if wide == full && 5 * zeros >= full {
            return Ok(y.shr_nearest(SPARE));
        }
        at = wide;
        right = (5 * zeros).min(wide).saturating_sub(4).max(8);
    }
}

/// `a ÷ b` at the scale of both, for a `b` above zero.
fn quotient(a: &Int, b: &Int, scale: u64, fuel: &mut Fuel) -> Result<Int, Stop> {
    a.shl(scale, fuel)?.div_floor(b, fuel)?.ok_or(Stop::TooBig)
}

/// The arctangent for x from 0 to 1, both times 2^32, right to about 30 binary digits.
pub(super) fn estimate_atan(x: i64) -> i64 {
    /// arctan(k/8) · 2^32.
    const AT_EIGHTHS: [i64; 9] = [
        0,
        534_100_635,
        1_052_175_346,
        1_540_908_296,
        1_991_351_318,
        2_399_165_791,
        2_763_816_217,
        3_087_351_340,
        3_373_259_426,
    ];
    // From the nearest eighth c, arctan x = arctan c + arctan u with u = (x − c) ÷ (1 + c·x), which is at most 1/16.
    let nearest = ((x + (1 << 28)) >> 29).clamp(0, 8);
    let u = ((8 * x - (nearest << 32)) << 30) / ((8 << 30) + ((nearest * x) >> 2));
    let square = (u * u) >> 32;
    // 1/3 − u²/5 + u⁴/7.
    let factor = (1 << 32) / 3 - ((square * ((1 << 32) / 5 - square / 7)) >> 32);
    let cube = (u * square) >> 32;
    AT_EIGHTHS.get(nearest as usize).copied().unwrap_or(0) + u - ((cube * factor) >> 32)
}
