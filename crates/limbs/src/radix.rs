//! Decimal digits to limb rows and back.
use crate::div::{ByLimb, div_rem, div_rem_plain};
use crate::limb::{self, BITS, Limb, Wide, bytes, high, join, low, mul_limb, shl, sub_mul, trim};
use crate::mul::{Factor, add_small, add_to, mul};
use crate::{CALL, Fuel, Stop};
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

/// As many decimal digits as always fit in one limb.
const CHUNK_DIGITS: usize = 9;
const CHUNK: Limb = 1_000_000_000;

/// Up to so many limbs, and in the other direction up to so many chunks, the digits are worked through one chunk at a time; and a
/// leaf of a longer number, which is not split any more, has at most so many chunks. Measured in WebAssembly:
/// `tools/speed.py to_decimal parse --only wasm --digits 150 200 250 300 500 1000 1600 2000 3000 10000`.
const FEW_LIMBS: usize = 24;
const FEW_CHUNKS: usize = 200;
const LEAF: usize = 48;

/// How a number of so many chunks is halved again and again: the chunks of a leaf, and how many times.
fn halves(chunks: usize) -> (usize, usize) {
    let mut levels = 0;
    while chunks.div_ceil(1 << levels) > LEAF {
        levels += 1;
    }
    (chunks.div_ceil(1 << levels).max(1), levels)
}

/// `10^(9 · leaf)` and its squares, so many in all.
fn powers(leaf: usize, count: usize, fuel: &mut Fuel) -> Result<Vec<Vec<Limb>>, Stop> {
    let mut power = vec![1];
    let chunks = if count > 0 { leaf } else { 0 };
    fuel.spend(CALL + (chunks * chunks) as u64)?;
    for _ in 0..chunks {
        let above = mul_limb(&mut power, CHUNK, 0);
        power.push(above);
        trim(&mut power);
    }
    let mut powers = Vec::with_capacity(count);
    for _ in 0..count {
        let next = if powers.len() + 1 < count { mul(&power, &power, fuel)? } else { Vec::new() };
        powers.push(core::mem::replace(&mut power, next));
    }
    Ok(powers)
}

/// The value of `digits`, which are all from `b'0'` to `b'9'`.
pub fn from_decimal(digits: &[u8], fuel: &mut Fuel) -> Result<Vec<Limb>, Stop> {
    let chunks = digits.len().div_ceil(CHUNK_DIGITS);
    fuel.spend(CALL + digits.len() as u64)?;
    fuel.allow(bytes(chunks))?;
    if chunks <= FEW_CHUNKS {
        fuel.spend((chunks * chunks) as u64 / 3)?;
        return Ok(from_decimal_plain(digits));
    }
    let (leaf, levels) = halves(chunks);
    let powers = powers(leaf, levels, fuel)?;
    let leaves = digits.rchunks(leaf * CHUNK_DIGITS);
    fuel.spend((leaves.len() * leaf * leaf) as u64 / 3)?;
    // The numbers of one level in one row, the lowest first, each with as many limbs as the level's power.
    let mut width = powers.first().map_or(leaf, |power| power.len());
    let mut row = vec![0; leaves.len() * width];
    for (value, leaf) in row.chunks_mut(width).zip(leaves) {
        add_to(value, &from_decimal_plain(leaf));
    }
    for (i, power) in powers.iter().enumerate() {
        let next = powers.get(i + 1).map_or(2 * width, |power| power.len());
        let pairs = row.chunks(2 * width);
        let mut above = vec![0; pairs.len() * next];
        // The last product needs less memory without a kept factor.
        let factor = if pairs.len() > 1 { Some(Factor::new(power, width, power.len() + width, fuel)?) } else { None };
        for (value, pair) in above.chunks_mut(next).zip(pairs) {
            let (low, high) = pair.split_at(width.min(pair.len()));
            add_to(value, low);
            if high.is_empty() {
                continue;
            }
            let product = match &factor {
                Some(factor) => factor.times(high, fuel)?,
                None => mul(power, trimmed(high), fuel)?,
            };
            add_to(value, &product[..product.len().min(next)]);
        }
        (row, width) = (above, next);
    }
    trim(&mut row);
    Ok(row)
}

/// The value of the digits, one chunk after the other from the upper end.
fn from_decimal_plain(digits: &[u8]) -> Vec<Limb> {
    let mut value = Vec::with_capacity(digits.len().div_ceil(CHUNK_DIGITS));
    let (first, others) = digits.split_at(digits.len() % CHUNK_DIGITS);
    for chunk in core::iter::once(first).chain(others.chunks(CHUNK_DIGITS)) {
        let carry =
            mul_limb(&mut value, CHUNK, chunk.iter().fold(0, |value, digit| value * 10 + Limb::from(digit - b'0')));
        if carry > 0 {
            value.push(carry);
        }
    }
    value
}

fn trimmed(row: &[Limb]) -> &[Limb] {
    let zeros = row.iter().rev().take_while(|&&limb| limb == 0).count();
    &row[..row.len() - zeros]
}

pub fn to_decimal(a: &[Limb], fuel: &mut Fuel) -> Result<String, Stop> {
    let limbs = a.len() as u64;
    fuel.spend(CALL)?;
    // A limb holds 9.64 decimal digits.
    fuel.allow(limbs * 10)?;
    if a.len() <= FEW_LIMBS {
        // Half of limbs² steps, each the work of about four multiplications, and then the digits.
        fuel.spend(2 * limbs * (limbs + 20))?;
        return Ok(to_decimal_plain(a));
    }
    // A little more than the decimal logarithm of 2.
    let digits = limb::bits(a) * 30_103 / 100_000 + 1;
    let (leaf, levels) = halves((digits as usize).div_ceil(CHUNK_DIGITS));
    let powers = powers(leaf, levels + 1, fuel)?;
    let mut out = Digits(String::with_capacity((leaf * CHUNK_DIGITS) << levels));
    // The number divided by a power of ten above it: a fraction with one limb more than the power has, so that the last digit is
    // worth more than 2^32 units. Every fraction here is a little above the true one: by at most 5 units more after each halving, of
    // which there are at most 18, and by one more for each chunk of a leaf. That is less than 150 ÷ 2^32 of a digit.
    let Some(whole) = powers.last() else { return Ok(out.0) };
    let mut width = whole.len() + 1;
    let mut row = div_rem(&shl(a, width as u64 * u64::from(BITS)), whole, fuel)?.0;
    row.resize(width, 0);
    add_small(&mut row, 1);
    for power in powers.iter().rev().skip(1) {
        row = halve(&row, width, power, fuel)?;
        width = power.len() + 1;
    }
    fuel.spend((row.len() * (leaf + 24)) as u64 / 2)?;
    for fraction in row.chunks_mut(width) {
        let mut unused = 0;
        for left in (0..leaf).rev() {
            out.push(mul_limb(&mut fraction[unused..], CHUNK, 0));
            // The digits that are left need fewer limbs: a chunk has 29.9 bits.
            let needed = left * 15 / 16 + 2;
            if width > needed + unused {
                unused = width - needed;
                add_small(&mut fraction[unused..], 1);
            }
        }
    }
    Ok(out.0)
}

/// Each fraction of `row` becomes two, for the upper and the lower half of its digits; `power` is ten to the number of digits in a half.
fn halve(row: &[Limb], width: usize, power: &[Limb], fuel: &mut Fuel) -> Result<Vec<Limb>, Stop> {
    let half = power.len() + 1;
    let step = one_digit(power);
    let factor = Factor::new(power, width, width.max(power.len() + half), fuel)?;
    let count = row.len() / width;
    let mut halves = vec![0; 2 * count * half];
    for (fraction, pair) in row.chunks(width).zip(halves.chunks_mut(2 * half)) {
        let (upper, lower) = pair.split_at_mut(half);
        // Above `width` stand the digits of the upper half, which the upper fraction keeps; a carry from below only rounds up.
        lower.copy_from_slice(&factor.times(fraction, fuel)?[width - half..width]);
        add_small(lower, 1);
        // The upper fraction, less what the lower digits add to it.
        upper.copy_from_slice(&fraction[width - half..]);
        let part = join(lower[half - 1], lower[half - 2]);
        let part = ((u128::from(part) * u128::from(step)) >> Wide::BITS) as Wide;
        let borrow = sub_mul(&mut upper[..2], &[low(part), high(part)], 1);
        add_small(&mut upper[2..], -i64::from(borrow));
        // Cutting `fraction` off took away less than one unit, and rounding `lower` up next to nothing: with 2 more it is above again.
        add_small(upper, 2);
    }
    Ok(halves)
}

/// `B^(n+1) ÷ power` for a power of `n` limbs, `B` being 2^32, at most one too small: less than two limbs.
fn one_digit(power: &[Limb]) -> Wide {
    let (below, top) = power.split_at(power.len().saturating_sub(4));
    let mut unit = vec![0; top.len() + 1];
    unit.push(1);
    let top = if below.is_empty() { top.to_vec() } else { limb::add(top, &[1]) };
    limb::to_wide(&div_rem_plain(&unit, &top).0).unwrap_or(Wide::MAX)
}

/// The digits one chunk at a time from the lower end.
pub(crate) fn to_decimal_plain(a: &[Limb]) -> String {
    let by_chunk = ByLimb::new(CHUNK);
    let mut rest = a.to_vec();
    let mut chunks = Vec::new();
    while !rest.is_empty() {
        chunks.push(by_chunk.divide(&mut rest));
        trim(&mut rest);
    }
    let mut out = Digits(String::with_capacity(chunks.len() * CHUNK_DIGITS + 1));
    chunks.iter().rev().for_each(|&chunk| out.push(chunk));
    if out.0.is_empty() {
        out.0.push('0');
    }
    out.0
}

/// Decimal digits without zeros in front.
struct Digits(String);

impl Digits {
    fn push(&mut self, chunk: Limb) {
        let mut digits = [b'0'; CHUNK_DIGITS];
        let mut left = chunk;
        for digit in digits.iter_mut().rev() {
            *digit += (left % 10) as u8;
            left /= 10;
        }
        let zeros = if self.0.is_empty() { digits.iter().take_while(|&&digit| digit == b'0').count() } else { 0 };
        self.0.extend(digits.iter().skip(zeros).map(|&digit| char::from(digit)));
    }
}
