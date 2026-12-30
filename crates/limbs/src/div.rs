//! Division of limb rows.
use crate::limb::{Limb, Wide, add_mul, cmp, high, join, low, shl, shr, sub_mul, trim};
use crate::mul::{Factor, add_small, add_to, mul};
use crate::{CALL, Fuel, Stop};
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;

/// Quotient and remainder. `b` is not zero: the public types answer that case themselves.
pub fn div_rem(a: &[Limb], b: &[Limb], fuel: &mut Fuel) -> Result<(Vec<Limb>, Vec<Limb>), Stop> {
    debug_assert!(!b.is_empty());
    // Every call spends, also the ones that end at once, so that no loop of them is free.
    fuel.spend(CALL + a.len() as u64)?;
    match *b {
        [divisor] => {
            fuel.spend(7 * a.len() as u64)?;
            let mut quotient = a.to_vec();
            let mut rest = vec![ByLimb::new(divisor).divide(&mut quotient)];
            trim(&mut quotient);
            trim(&mut rest);
            Ok((quotient, rest))
        }
        _ if cmp(a, b) == Ordering::Less => Ok((Vec::new(), a.to_vec())),
        _ => {
            let digits = a.len() - b.len() + 1;
            if digits.min(b.len()) >= BY_BLOCKS {
                return div_rem_by_blocks(a, b, digits, fuel);
            }
            fuel.spend(plain_cost(digits, b.len()))?;
            Ok(div_rem_plain(a, b))
        }
    }
}

fn plain_cost(digits: usize, length: usize) -> u64 {
    digits as u64 * (length as u64 * 3 / 2 + 16)
}

/// Knuth's algorithm D, for `b` of two limbs or more and `a ≥ b`.
pub(crate) fn div_rem_plain(a: &[Limb], b: &[Limb]) -> (Vec<Limb>, Vec<Limb>) {
    // With the divisor's top bit set, a digit guessed from the top limbs is almost always right.
    let shift = b.last().map_or(0, |top| u64::from(top.leading_zeros()));
    let divisor = shl(b, shift);
    let mut rest = shl(a, shift);
    rest.resize(a.len() + 1, 0);
    let mut quotient = vec![0; a.len() - b.len() + 1];
    for (i, digit) in quotient.iter_mut().enumerate().rev() {
        *digit = next_digit(&mut rest[i..=i + divisor.len()], &divisor);
    }
    trim(&mut quotient);
    trim(&mut rest);
    (quotient, shr(&rest, shift))
}

/// From this length of quotient and divisor on, blocks are faster than single digits; so many blocks are best; and up to this length
/// an inverse is found digit by digit. Measured in WebAssembly: `tools/speed.py div --only wasm --digits 300 400 500 1000 10000`.
const BY_BLOCKS: usize = 45;
const BLOCKS: usize = 3;
const PLAIN_INVERSE: usize = 32;

/// Many digits of the quotient at a time, each block by a product with the inverse of the divisor's highest limbs. Every inverse and
/// every block is rounded down, so that no remainder is ever negative.
fn div_rem_by_blocks(a: &[Limb], b: &[Limb], digits: usize, fuel: &mut Fuel) -> Result<(Vec<Limb>, Vec<Limb>), Stop> {
    fuel.spend((a.len() + b.len()) as u64)?;
    let shift = b.last().map_or(0, |top| u64::from(top.leading_zeros()));
    let divisor = shl(b, shift);
    let mut rest = shl(a, shift);
    rest.resize(a.len() + 1, 0);
    let length = divisor.len();
    let blocks = digits.div_ceil(length - 1).max(if 3 * digits > length { BLOCKS } else { 1 });
    let block = digits.div_ceil(blocks);

    // One limb more than a block has holds every error but one unit of the last place.
    let known = block + 1;
    let mut inverse = inverse(&divisor[length - known..], fuel)?;
    if known < length {
        // Without its lower limbs a divisor with the top bit set is smaller, which raises the inverse by at most 4.
        add_small(&mut inverse, -4);
    }
    let by_inverse = Factor::new(&inverse, block + 1, inverse.len() + block + 1, fuel)?;
    let by_divisor = Factor::new(&divisor, block, length + 1, fuel)?;

    let mut quotient = vec![0; digits];
    for (i, digits) in quotient.chunks_mut(block).enumerate().rev() {
        let row = &mut rest[i * block..][..digits.len() + length];
        let guess = by_inverse.times(&row[length - 1..], fuel)?;
        for (digit, guess) in digits.iter_mut().zip(guess.iter().skip(known + 1)) {
            *digit = *guess;
        }
        fuel.spend(4 * length as u64)?;
        let left = difference(row, by_divisor.times(digits, fuel)?);
        row.fill(0);
        row.iter_mut().zip(left).take(length + 1).for_each(|(x, left)| *x = left);
        let row = &mut row[..=length];
        let mut missing = 0;
        while row[length] > 0 || cmp(&row[..length], &divisor) != Ordering::Less {
            missing += 1;
            debug_assert!(missing <= 2, "a block of the quotient is too small by more than 2");
            fuel.spend(length as u64)?;
            let borrow = sub_mul(&mut row[..length], &divisor, 1);
            row[length] = row[length].wrapping_sub(borrow);
            add_small(digits, 1);
        }
    }
    trim(&mut quotient);
    trim(&mut rest);
    Ok((quotient, shr(&rest, shift)))
}

/// `B^2k ÷ d` for `d` of `k` limbs with the top bit set, `B` being 2^32: `k + 1` limbs, at most two units too small, never too large.
fn inverse(d: &[Limb], fuel: &mut Fuel) -> Result<Vec<Limb>, Stop> {
    let k = d.len();
    if k <= PLAIN_INVERSE {
        fuel.spend(plain_cost(k + 1, k))?;
        let mut quotient = div_rem_plain(&vec![Limb::MAX; 2 * k], d).0;
        quotient.resize(k + 1, 0);
        return Ok(quotient);
    }
    // Newton's step from half as many limbs: with E = B^(k+h) − d·y, which is not below zero, the inverse is y·B^(k−h) + y·E ÷ B^2h,
    // less a square of what is still missing.
    let h = k / 2 + 1;
    let mut y = inverse(&d[k - h..], fuel)?;
    // The lower limbs of `d`, left out here, would lower it by at most 4.
    add_small(&mut y, -4);
    let product = Factor::new(d, h + 1, k + 2, fuel)?;
    let size = product.size;
    let mut power = vec![0; k + h + 1];
    power[k + h] = 1;
    let missing = difference(&power, product.times(&y, fuel)?);
    debug_assert!(missing.len() == size && missing[k + 1..].iter().all(|&limb| limb == 0));
    // The lowest limbs of E do not reach the result.
    let unused = h - 2;
    let correction = mul(&y, &missing[unused..=k], fuel)?;
    let mut inverse = vec![0; k - h];
    inverse.extend_from_slice(&y);
    let correction = correction.get(2 * h - unused..).unwrap_or(&[]);
    add_to(&mut inverse, correction);
    Ok(inverse)
}

/// `row − product` modulo `2^(32·n) − 1`, where `n` is the length of `product`, for a difference that is not below zero.
pub(crate) fn difference(row: &[Limb], product: Vec<Limb>) -> Vec<Limb> {
    let mut left = vec![0; product.len()];
    let carry = row.chunks(product.len()).fold(0, |carry, part| carry + i64::from(add_to(&mut left, part)));
    // What does not fit at the upper end counts at the lower one.
    let mut above = carry - i64::from(sub_mul(&mut left, &product, 1));
    while above != 0 {
        above = add_small(&mut left, above);
    }
    if left.iter().all(|&limb| limb == Limb::MAX) {
        left.fill(0);
    }
    left
}

/// Takes `divisor` from `row` as often as it goes, which is less than 2^32 times, and gives that number.
fn next_digit(row: &mut [Limb], divisor: &[Limb]) -> Limb {
    let (&[.., r2, r1, r0], &[.., d2, d1]) = (&*row, divisor) else { return 0 };
    let (top, d1, d2) = (join(r0, r1), Wide::from(d1), Wide::from(d2));
    let (mut guess, mut left) = (top / d1, top % d1);
    while guess > Wide::from(Limb::MAX) || guess * d2 > join(low(left), r2) {
        guess -= 1;
        left += d1;
        if left > Wide::from(Limb::MAX) {
            break;
        }
    }
    let mut digit = low(guess);
    let Some((top, rest)) = row.split_last_mut() else { return 0 };
    if sub_mul(rest, divisor, digit) > *top {
        // The guess was one too many, which the two top limbs of the divisor could not show.
        digit -= 1;
        add_mul(rest, divisor, 1);
    }
    *top = 0;
    digit
}

/// Division by one limb with two multiplications a step (Möller and Granlund, "Improved division by invariant integers").
pub(crate) struct ByLimb {
    divisor: Limb,
    shift: u32,
    inverse: Limb,
}

impl ByLimb {
    /// The divisor is not zero.
    pub(crate) fn new(divisor: Limb) -> ByLimb {
        let shift = divisor.leading_zeros();
        let divisor = divisor << shift;
        ByLimb { divisor, shift, inverse: low(Wide::MAX / Wide::from(divisor)) }
    }

    /// `row` becomes the quotient; gives the remainder.
    pub(crate) fn divide(&self, row: &mut [Limb]) -> Limb {
        row.iter_mut().rev().fold(0, |rest, digit| {
            let value = join(rest, *digit) << self.shift;
            let guess = Wide::from(self.inverse) * Wide::from(high(value)) + value;
            let mut quotient = high(guess).wrapping_add(1);
            let mut rest = low(value).wrapping_sub(quotient.wrapping_mul(self.divisor));
            if rest > low(guess) {
                quotient = quotient.wrapping_sub(1);
                rest = rest.wrapping_add(self.divisor);
            }
            if rest >= self.divisor {
                quotient = quotient.wrapping_add(1);
                rest -= self.divisor;
            }
            *digit = quotient;
            rest >> self.shift
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::limb::BITS;

    #[test]
    fn a_guess_that_is_one_too_many_is_taken_back() {
        let fuel = &mut Fuel::unlimited();
        let (quotient, rest) = div_rem(&[3, 0, 1 << (BITS - 1)], &[1, 0, 1 << (BITS - 3)], fuel).unwrap();
        assert_eq!((quotient, rest), (vec![3], vec![0, 0, 1 << (BITS - 3)]));
    }

    #[test]
    fn one_limb_divides_like_the_machine() {
        let edges = [1, 2, 3, 5, 10, 1_000_000_000, 1 << 31, (1 << 31) + 1, Limb::MAX - 1, Limb::MAX];
        for divisor in edges {
            for low_limb in edges.into_iter().chain([0]) {
                for top_limb in edges.into_iter().chain([0]) {
                    let value = join(top_limb, low_limb);
                    let mut row = [low_limb, top_limb];
                    let rest = ByLimb::new(divisor).divide(&mut row);
                    let expected = (value / Wide::from(divisor), value % Wide::from(divisor));
                    assert_eq!((join(row[1], row[0]), Wide::from(rest)), expected, "{value} / {divisor}");
                }
            }
        }
    }

    #[test]
    fn one_limb_whose_guess_is_put_right_twice() {
        let (value, divisor) = (join(894_821_820, 2_086_422_589), 1_107_968_804);
        let mut row = [low(value), high(value)];
        let rest = ByLimb::new(divisor).divide(&mut row);
        assert_eq!((join(row[1], row[0]), rest), (value / Wide::from(divisor), low(value % Wide::from(divisor))));
    }
}
