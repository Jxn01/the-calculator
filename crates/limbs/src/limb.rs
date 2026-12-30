//! A number is a row of limbs, lowest first, without zeros at the top; zero is the empty row. These are the plain steps along such rows.
use crate::{CALL, Fuel, Stop};
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;

/// 32 bits, because WebAssembly multiplies 32 × 32 bits into 64 in one step and cannot keep the upper half of 64 × 64.
pub type Limb = u32;
/// Holds a product of two limbs and two more limbs on top.
pub type Wide = u64;
pub const BITS: u32 = Limb::BITS;

/// The answer to a question that has none, such as a division by zero. It costs as much as any call, so that no loop of them is free.
pub fn refuse<T>(fuel: &mut Fuel) -> Result<Option<T>, Stop> {
    fuel.spend(CALL)?;
    Ok(None)
}

#[inline]
pub const fn low(wide: Wide) -> Limb {
    wide as Limb
}

#[inline]
pub const fn high(wide: Wide) -> Limb {
    (wide >> BITS) as Limb
}

#[inline]
pub const fn join(high: Limb, low: Limb) -> Wide {
    (high as Wide) << BITS | low as Wide
}

/// The size in memory of so many limbs.
pub(crate) const fn bytes(limbs: usize) -> u64 {
    limbs as u64 * (BITS / 8) as u64
}

// Mostly there is nothing to do, so a call is enough.
#[inline(never)]
pub fn trim(row: &mut Vec<Limb>) {
    while row.last() == Some(&0) {
        row.pop();
    }
}

pub fn bits(a: &[Limb]) -> u64 {
    a.last().map_or(0, |top| a.len() as u64 * u64::from(BITS) - u64::from(top.leading_zeros()))
}

pub fn cmp(a: &[Limb], b: &[Limb]) -> Ordering {
    a.len().cmp(&b.len()).then_with(|| a.iter().rev().cmp(b.iter().rev()))
}

pub fn from_wide(value: Wide) -> Vec<Limb> {
    let mut row = vec![low(value), high(value)];
    trim(&mut row);
    row
}

/// The value, when it has at most two limbs.
pub fn to_wide(a: &[Limb]) -> Option<Wide> {
    match *a {
        [] => Some(0),
        [first] => Some(first.into()),
        [first, second] => Some(join(second, first)),
        _ => None,
    }
}

pub fn add(a: &[Limb], b: &[Limb]) -> Vec<Limb> {
    let (long, short) = if a.len() < b.len() { (b, a) } else { (a, b) };
    let mut sum = Vec::with_capacity(long.len() + 1);
    let mut carry = 0;
    for (&x, y) in long.iter().zip(short.iter().copied().chain(core::iter::repeat(0))) {
        let digit = Wide::from(x) + Wide::from(y) + carry;
        sum.push(low(digit));
        carry = digit >> BITS;
    }
    if carry > 0 {
        sum.push(low(carry));
    }
    sum
}

/// `a − b`, for `a ≥ b`.
pub fn sub(a: &[Limb], b: &[Limb]) -> Vec<Limb> {
    let mut difference = Vec::with_capacity(a.len());
    let mut borrow = 0;
    for (&x, y) in a.iter().zip(b.iter().copied().chain(core::iter::repeat(0))) {
        let digit = Wide::from(x).wrapping_sub(Wide::from(y) + borrow);
        difference.push(low(digit));
        borrow = digit >> (Wide::BITS - 1);
    }
    debug_assert!(borrow == 0 && a.len() >= b.len());
    trim(&mut difference);
    difference
}

/// `row ← row · factor + carry`; gives the limb that no longer fits.
pub fn mul_limb(row: &mut [Limb], factor: Limb, carry: Limb) -> Limb {
    row.iter_mut().fold(carry, |carry, x| {
        let digit = Wide::from(*x) * Wide::from(factor) + Wide::from(carry);
        *x = low(digit);
        high(digit)
    })
}

/// `row ← row + b · factor`, both of one length; gives the limb that no longer fits.
pub(crate) fn add_mul(row: &mut [Limb], b: &[Limb], factor: Limb) -> Limb {
    row.iter_mut().zip(b).fold(0, |carry, (x, &y)| {
        let digit = Wide::from(y) * Wide::from(factor) + Wide::from(*x) + Wide::from(carry);
        *x = low(digit);
        high(digit)
    })
}

/// `row ← row − b · factor`, both of one length; gives what is still to be taken from the limb above.
pub(crate) fn sub_mul(row: &mut [Limb], b: &[Limb], factor: Limb) -> Limb {
    row.iter_mut().zip(b).fold(0, |carry, (x, &y)| {
        let product = Wide::from(y) * Wide::from(factor) + Wide::from(carry);
        let (digit, under) = x.overflowing_sub(low(product));
        *x = digit;
        // Never too much for a limb: a product with the highest upper half has a lower half of zero.
        high(product) + Limb::from(under)
    })
}

/// `a · 2^bits`. The caller has made sure that the result fits in memory.
pub fn shl(a: &[Limb], bits: u64) -> Vec<Limb> {
    if a.is_empty() {
        return Vec::new();
    }
    let whole = usize::try_from(bits / u64::from(BITS)).unwrap_or(usize::MAX);
    let part = (bits % u64::from(BITS)) as u32;
    let mut out = Vec::with_capacity(whole.saturating_add(a.len() + 1));
    out.resize(whole, 0);
    let carry = a.iter().fold(0, |carry, &x| {
        let digit = Wide::from(x) << part | Wide::from(carry);
        out.push(low(digit));
        high(digit)
    });
    if carry > 0 {
        out.push(carry);
    }
    out
}

/// `a ÷ 2^bits`, rounded down.
pub fn shr(a: &[Limb], bits: u64) -> Vec<Limb> {
    let whole = usize::try_from(bits / u64::from(BITS)).unwrap_or(usize::MAX);
    let part = (bits % u64::from(BITS)) as u32;
    let kept = a.get(whole..).unwrap_or(&[]);
    let above = kept.iter().skip(1).copied().chain([0]);
    let mut out: Vec<Limb> = kept.iter().zip(above).map(|(&x, above)| low(join(above, x) >> part)).collect();
    trim(&mut out);
    out
}
