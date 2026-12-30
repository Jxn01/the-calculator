//! Roots of whole numbers by Newton's iteration, and the logarithm that starts it.
use crate::div::div_rem;
use crate::limb::{Limb, Wide};
use crate::{Fuel, Nat, Stop};
use alloc::vec;

/// The `k`-th root of `a` rounded down, and whether it is exact, for `k` from 2 up and an `a` of more than `k` binary digits.
pub(crate) fn root(a: &Nat, k: Limb, fuel: &mut Fuel) -> Result<(Nat, bool), Stop> {
    // A step of Newton's iteration doubles the digits that are right. So the root of the top part comes first, from half
    // as many digits, and only the last step works on the whole number. `cuts` are the binary digits left out of the root.
    let whole = a.bits().div_ceil(k.into());
    let spare = u64::from(k.ilog2()) / 2 + 3;
    let (mut width, mut cuts) = (whole, vec![0]);
    while width > ESTIMATED_BITS && width / 2 + spare < width {
        width = width / 2 + spare;
        cuts.push(whole - width);
    }
    let mut cut = whole - width;
    let mut root = estimate_root(&a.shr(cut * u64::from(k)), k, fuel)?;
    for &next in cuts.iter().rev() {
        let part = a.shr(next * u64::from(k));
        root = root.shl(cut - next, fuel)?;
        let power = root.pow(u64::from(k) - 1, fuel)?;
        root = closer_root(&part, k, &root, &power, fuel)?;
        cut = next;
    }
    // The result is never below the root, so the first power that fits belongs to it.
    loop {
        let power = root.pow(u64::from(k) - 1, fuel)?;
        let full = power.mul(&root, fuel)?;
        if full <= *a {
            return Ok((root, full == *a));
        }
        root = closer_root(a, k, &root, &power, fuel)?;
    }
}

/// Up to this many binary digits of a root come from logarithms alone, with some to spare.
const ESTIMATED_BITS: u64 = 24;

/// One step of Newton's iteration towards the `k`-th root of `a`, with `power = root^(k−1)`, `k` at least 2.
/// From any `root` above zero the result is not below the true root rounded down, by the inequality of the means.
fn closer_root(a: &Nat, k: u32, root: &Nat, power: &Nat, fuel: &mut Fuel) -> Result<Nat, Stop> {
    let quotient = Nat::from_limbs(div_rem(a.limbs(), power.limbs(), fuel)?.0);
    let sum = quotient.add(&root.clone().times(k - 1));
    Ok(Nat::from_limbs(div_rem(sum.limbs(), &[k], fuel)?.0))
}

/// The `k`-th root of `a`, `k` at least 2 and `a` not zero, to about 28 binary digits.
fn estimate_root(a: &Nat, k: u32, fuel: &mut Fuel) -> Result<Nat, Stop> {
    if k == 2
        && let Some(value) = a.to_u64()
    {
        return Ok(Nat::from_u64(value.isqrt()));
    }
    fuel.spend(1000)?;
    let log = log2(a) / u64::from(k);
    let (whole, fraction) = (log >> 32, log as u32);
    let mut root = 1 << 31;
    for bit in (0..31).rev() {
        if log2_of_fraction(root | 1 << bit) <= fraction {
            root |= 1 << bit;
        }
    }
    let root = Nat::from_u64(root.into());
    Ok(root.shl(whole, fuel)?.shr(31).add(&Nat::from_u64(1)))
}

/// The logarithm to base 2 of `a`, which is not zero, times 2^32. Never above the true value, and below it by a few units at most.
pub(crate) fn log2(a: &Nat) -> u64 {
    let bits = a.bits();
    let top = if bits < 32 { a.last_bits() << (32 - bits) } else { a.shr(bits - 32).last_bits() };
    (bits - 1) << 32 | u64::from(log2_of_fraction(top as u32))
}

/// The logarithm to base 2 of `m ÷ 2^31`, which is at least 1 and below 2, times 2^32.
fn log2_of_fraction(mut m: u32) -> u32 {
    (0..32).fold(0, |log, _| {
        let square = Wide::from(m) * Wide::from(m);
        // Squaring doubles the logarithm; its whole part, 0 or 1, is the next binary digit.
        let digit = (square >> 63) as u32;
        m = (square >> (31 + digit)) as u32;
        log << 1 | digit
    })
}
