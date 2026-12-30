//! Multiplication of limb rows.
use crate::limb::{self, BITS, Limb, Wide, add_mul, low, trim};
use crate::{CALL, Fuel, Stop, ntt};
use alloc::vec;
use alloc::vec::Vec;

/// Below this length of the shorter factor no transform can be faster than single products.
const SHORT: usize = 48;

/// What single products cost. This and [`ntt::cost`] are times in WebAssembly, in units of 0.8 ns, and so also decide between the two:
/// transforms take over at about 125 limbs, for squares at 185. Karatsuba's method would save less than a seventh in between.
/// Measured by `tools/speed.py mul square --only wasm --digits 300 1000 1200 1400 1800 2500 10000 1000000`.
fn plain_cost(rows: usize, columns: usize, is_square: bool) -> u64 {
    let products = rows as u64 * columns as u64;
    (rows + columns) as u64 + if is_square { products / 4 } else { products * 2 / 5 }
}

/// The product; the same slice twice makes a square, which takes less work.
pub fn mul(a: &[Limb], b: &[Limb], fuel: &mut Fuel) -> Result<Vec<Limb>, Stop> {
    fuel.spend(CALL)?;
    // The product has as many binary digits as both factors together, or one less.
    let bits = limb::bits(a) + limb::bits(b);
    fuel.allow(bits.saturating_sub(1).div_ceil(8))?;
    let mut product = product(a, b, fuel)?;
    trim(&mut product);
    fuel.allow(limb::bits(&product).div_ceil(8))?;
    Ok(product)
}

fn product(a: &[Limb], b: &[Limb], fuel: &mut Fuel) -> Result<Vec<Limb>, Stop> {
    let is_square = core::ptr::eq(a, b);
    let (long, short) = if a.len() < b.len() { (b, a) } else { (a, b) };
    let plain = plain_cost(short.len(), long.len(), is_square);
    if short.len() >= SHORT {
        let transforms = if is_square { 2 } else { 3 };
        let (piece, cost) = best_piece(long.len(), short.len(), transforms);
        if cost < plain {
            fuel.spend(cost)?;
            return Ok(if piece < long.len() {
                ntt::Split::new(short, piece + short.len(), false).times(long)
            } else {
                ntt::mul(a, b)
            });
        }
    }
    fuel.spend(plain)?;
    let mut out = vec![0; a.len() + b.len()];
    if is_square {
        square_plain(&mut out, a)
    } else {
        mul_plain(&mut out, long, short)
    };
    Ok(out)
}

/// How many limbs of the long factor to multiply at a time, and the cost: all of them, or as many as fill a power of two.
fn best_piece(long: usize, short: usize, transforms: u64) -> (usize, u64) {
    let all = (long + short <= ntt::LONGEST).then(|| (long, ntt::cost(long + short, transforms)));
    let sizes = (short.ilog2() + 1..=ntt::LONGEST.ilog2()).map(|power| 1 << power);
    let pieces = sizes.take_while(|&size| size < long + short).map(|size| {
        let piece = size - short;
        (piece, ntt::split_cost(size) + long.div_ceil(piece) as u64 * ntt::cost(size, 2))
    });
    pieces.chain(all).min_by_key(|&(_, cost)| cost).unwrap_or((long, u64::MAX))
}

/// A factor of several products that are wanted modulo `2^(32·size) − 1` only, or that are shorter than `size` limbs.
pub(crate) struct Factor<'a> {
    row: &'a [Limb],
    /// How long the rows may be.
    other: usize,
    split: Option<ntt::Split>,
    pub(crate) size: usize,
    cost: u64,
}

impl Factor<'_> {
    /// For products with rows of up to `other` limbs; `size` will be `least` or more, and no less than either row has.
    pub(crate) fn new<'a>(row: &'a [Limb], other: usize, least: usize, fuel: &mut Fuel) -> Result<Factor<'a>, Stop> {
        let limbs = row.len() + other;
        // Wrapped around at a smaller length, more products could meet in a coefficient than the primes can hold.
        let least = least.max(row.len()).max(other);
        let round = ntt::round(least);
        let plain = (plain_cost(row.len(), other, false), limbs.max(least));
        let transforms = |limbs| if limbs <= ntt::LONGEST { ntt::cost(limbs, 2) } else { u64::MAX };
        let whole = (transforms(limbs), limbs.max(least));
        let wrapped = (transforms(round), round);
        let (cost, size) = if round < limbs && wrapped.0 < whole.0 { wrapped } else { whole };
        if plain.0 <= cost {
            return Ok(Factor { row, other, split: None, size: plain.1, cost: plain.0 });
        }
        fuel.spend(CALL + ntt::split_cost(limbs.min(size)))?;
        Ok(Factor { row, other, split: Some(ntt::Split::new(row, limbs.min(size), size < limbs)), size, cost })
    }

    /// The product, as `size` limbs. Zero may also come out as all ones. A row longer than announced is refused: its product could
    /// need more limbs than the caller counts on.
    pub(crate) fn times(&self, other: &[Limb], fuel: &mut Fuel) -> Result<Vec<Limb>, Stop> {
        fuel.spend(CALL + self.cost)?;
        if other.len() > self.other {
            return Err(Stop::TooBig);
        }
        let mut product = match &self.split {
            Some(split) => split.times(other),
            None => {
                let mut out = vec![0; self.row.len() + other.len()];
                mul_plain(&mut out, self.row, other);
                out
            }
        };
        product.resize(self.size, 0);
        Ok(product)
    }
}

/// `row ← row + b`, for a `b` that is not longer or has zeros where it is; gives what no longer fits.
pub(crate) fn add_to(row: &mut [Limb], b: &[Limb]) -> Limb {
    let (row, above) = row.split_at_mut(b.len().min(row.len()));
    let carry = row.iter_mut().zip(b).fold(0, |carry, (x, &y)| {
        let digit = Wide::from(*x) + Wide::from(y) + carry;
        *x = low(digit);
        digit >> BITS
    });
    add_small(above, carry as i64) as Limb
}

/// `row ← row + amount`, for an amount between −2^32 and 2^32; gives what no longer fits, or −1 if it is less than nothing.
// A step or two as a rule, so a call is enough.
#[inline(never)]
pub(crate) fn add_small(row: &mut [Limb], mut amount: i64) -> i64 {
    for x in row {
        if amount == 0 {
            break;
        }
        amount += i64::from(*x);
        *x = amount as Limb;
        amount >>= BITS;
    }
    amount
}

/// `out ← a · b`, four rows at a time. `out` is all zeros and as long as both together.
pub(crate) fn mul_plain(out: &mut [Limb], a: &[Limb], b: &[Limb]) {
    let (long, short) = if a.len() < b.len() { (b, a) } else { (a, b) };
    let (fours, rest) = short.as_chunks::<4>();
    for (i, factors) in fours.iter().enumerate() {
        let (row, above) = out[4 * i..4 * i + long.len() + 4].split_at_mut(long.len());
        above.copy_from_slice(&add_mul_four(row, long, factors));
    }
    for (i, &factor) in rest.iter().enumerate() {
        let i = 4 * fours.len() + i;
        out[i + long.len()] = add_mul(&mut out[i..i + long.len()], long, factor);
    }
}

/// `row ← row + b · factors`, `row` and `b` of one length; gives the limbs that no longer fit. The four carries do not wait for
/// each other, so this takes about half the time of four single rows.
fn add_mul_four(row: &mut [Limb], b: &[Limb], factors: &[Limb; 4]) -> [Limb; 4] {
    let factors = factors.map(Wide::from);
    let (mut before, mut carry) = ([0; 3], [0; 4]);
    let mut step = |x: Limb, y: Limb| {
        let y = Wide::from(y);
        let mut digit = [0; 4];
        digit[0] = y * factors[0] + Wide::from(x) + carry[0];
        digit[1] = before[0] * factors[1] + Wide::from(low(digit[0])) + carry[1];
        digit[2] = before[1] * factors[2] + Wide::from(low(digit[1])) + carry[2];
        digit[3] = before[2] * factors[3] + Wide::from(low(digit[2])) + carry[3];
        carry = digit.map(|digit| digit >> BITS);
        before = [y, before[0], before[1]];
        low(digit[3])
    };
    for (x, &y) in row.iter_mut().zip(b) {
        *x = step(*x, y);
    }
    [0; 4].map(|_| step(0, 0))
}

/// `out ← a²`: products of limbs from different blocks of four are worked out once and doubled. `out` is all zeros and twice as long.
pub(crate) fn square_plain(out: &mut [Limb], a: &[Limb]) {
    let (fours, _) = a.as_chunks::<4>();
    for (i, factors) in fours.iter().enumerate() {
        let others = &a[4 * i + 4..];
        let (row, above) = out[8 * i + 4..][..others.len() + 4].split_at_mut(others.len());
        above.copy_from_slice(&add_mul_four(row, others, factors));
    }
    let (mut doubled, mut carry) = (0, 0);
    for (digits, block) in out.chunks_mut(8).zip(a.chunks(4)) {
        let mut square = [0; 8];
        mul_plain(&mut square[..2 * block.len()], block, block);
        for (digit, part) in digits.iter_mut().zip(square) {
            let sum = Wide::from(*digit << 1 | doubled) + Wide::from(part) + carry;
            doubled = *digit >> (BITS - 1);
            *digit = low(sum);
            carry = sum >> BITS;
        }
    }
}
