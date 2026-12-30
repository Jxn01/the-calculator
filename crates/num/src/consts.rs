//! π, e and ln 2 to any number of binary digits. Each function gives a whole number at most 1 away from the constant times 2^bits.
//!
//! The constants are sums of fractions, `Σ t(k) ÷ (q(1) · … · q(k))`, added up by halves: that way nearly all the work is in a few
//! multiplications of large numbers of equal length.
use crate::{CALL, Fuel, Int, Stop};

/// Binary digits worked out beyond those asked for. They hold all errors but that of the last rounding, so these may be up to
/// 128 units together.
const GUARD: u64 = 8;

/// π, by the series of the Chudnovsky brothers: 426880·√10005 ÷ π = Σ (−1)^k (6k)! (13591409 + 545140134k) ÷ ((3k)! (k!)³ 640320^(3k)).
pub fn pi(bits: u64, fuel: &mut Fuel) -> Result<Int, Stop> {
    let work = working_length(bits, fuel)?;
    let linear = |k: i64| Int::from_i64(13_591_409 + 545_140_134 * k);
    let term = |k: i64, fuel: &mut Fuel| {
        let p = Int::from_i64((5 - 6 * k) * (2 * k - 1)).mul(&Int::from_i64(6 * k - 1), fuel)?;
        let q = Int::from_i64(k * k).mul(&Int::from_i64(k), fuel)?.mul(&Int::from_i64(10_939_058_860_032_000), fuel)?;
        let t = p.mul(&linear(k), fuel)?;
        Ok(Part { p, q, t })
    };
    // Every term is more than 47 binary digits smaller than the one before.
    let sum = add_up(1, work / 47 + 2, &term, true, fuel)?;
    let sum_with_first = sum.q.mul(&linear(0), fuel)?.add(&sum.t);
    let Some((root, _)) = Int::from_i64(10_005).shl(2 * work, fuel)?.root(2, fuel)? else { return Err(Stop::TooBig) };
    let factor = root.mul(&Int::from_i64(426_880), fuel)?;
    // The root is short by less than 1 in 2^(work + 6), so the quotient by less than 2 units with its own rounding.
    let quotient = quotient(&sum.q, &factor, &sum_with_first, work, fuel)?;
    Ok(quotient.shr_nearest(GUARD))
}

/// e = 1 + Σ 1 ÷ k!.
pub fn e(bits: u64, fuel: &mut Fuel) -> Result<Int, Stop> {
    let work = working_length(bits, fuel)?;
    let (mut terms, mut size) = (1_u64, 0);
    // What is left out is less than twice the first term left out.
    while size < work + 1 {
        fuel.spend(1)?;
        terms += 1;
        size += u64::from(terms.ilog2());
    }
    let sum = add_up(1, terms, &|k, _| Ok(Part { p: Int::ONE, q: Int::from_i64(k), t: Int::ONE }), true, fuel)?;
    let one = Int::ONE.shl(work, fuel)?;
    Ok(quotient(&sum.q.add(&sum.t), &one, &sum.q, work, fuel)?.shr_nearest(GUARD))
}

/// ln 2 = 18·artanh(1/26) − 2·artanh(1/4801) + 8·artanh(1/8749).
pub fn ln2(bits: u64, fuel: &mut Fuel) -> Result<Int, Stop> {
    let work = working_length(bits, fuel)?;
    let mut sum = Int::ZERO;
    // 28 values with an error of less than 2 units each.
    for (count, inverse) in [(18, 26), (-2, 4801), (8, 8749)] {
        sum = sum.add(&artanh_of_inverse(inverse, work, fuel)?.mul(&Int::from_i64(count), fuel)?);
    }
    Ok(sum.shr_nearest(GUARD))
}

/// artanh(1/n) · 2^work, with an error of less than 2: artanh(1/n) = Σ 1 ÷ ((2k + 1) · n^(2k + 1)).
fn artanh_of_inverse(n: i64, work: u64, fuel: &mut Fuel) -> Result<Int, Stop> {
    let square = n * n;
    let term = |k: i64, _: &mut Fuel| {
        let p = Int::from_i64(2 * k - 1);
        Ok(Part { q: Int::from_i64((2 * k + 1) * square), t: p.clone(), p })
    };
    let sum = add_up(1, work / u64::from(square.ilog2()) + 2, &term, true, fuel)?;
    let one = Int::ONE.shl(work, fuel)?;
    quotient(&sum.q.add(&sum.t), &one, &sum.q.mul(&Int::from_i64(n), fuel)?, work, fuel)
}

/// How many binary digits to work with. Asking first also keeps every sum of lengths far from overflowing.
fn working_length(bits: u64, fuel: &mut Fuel) -> Result<u64, Stop> {
    fuel.spend(CALL)?;
    fuel.allow(bits.div_ceil(8))?;
    fuel.spend(bits / 32)?;
    Ok(bits + GUARD)
}

/// `a · factor ÷ b` for positive numbers, where the result has about `work` binary digits: `a` and `b` lose what cannot matter.
fn quotient(a: &Int, factor: &Int, b: &Int, work: u64, fuel: &mut Fuel) -> Result<Int, Stop> {
    let cut = a.bits().min(b.bits()).saturating_sub(work + 16);
    let quotient = a.shr(cut).mul(factor, fuel)?.div_floor(&b.shr(cut), fuel)?;
    quotient.ok_or(Stop::TooBig)
}

/// Neighbouring terms of a sum put together: `p` and `q` are the products of theirs, and `t ÷ q` is their sum.
struct Part {
    p: Int,
    q: Int,
    t: Int,
}

/// The term with this number.
type TermOf<'a> = dyn Fn(i64, &mut Fuel) -> Result<Part, Stop> + 'a;

/// The terms from `first` to `last`. The recursion is as deep as the number of terms has binary digits.
/// The product `p` serves only the terms that follow, so the last part goes without it.
fn add_up(first: u64, last: u64, term: &TermOf, is_last: bool, fuel: &mut Fuel) -> Result<Part, Stop> {
    if first >= last {
        return term(first as i64, fuel);
    }
    let middle = first + (last - first) / 2;
    let left = add_up(first, middle, term, false, fuel)?;
    let right = add_up(middle + 1, last, term, is_last, fuel)?;
    Ok(Part {
        p: if is_last { Int::ZERO } else { left.p.mul(&right.p, fuel)? },
        t: left.t.mul(&right.q, fuel)?.add(&left.p.mul(&right.t, fuel)?),
        q: left.q.mul(&right.q, fuel)?,
    })
}
