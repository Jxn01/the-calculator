//! Whole numbers taken apart into prime factors, as far as that is cheap.
use crate::root::log2;
use crate::{CALL, Fuel, Int, Nat, Stop};
use alloc::vec;
use alloc::vec::Vec;

/// Every prime factor below this is found.
const TRIED: u64 = 1 << 13;

/// Longer numbers, in binary digits, are searched for the first few primes only.
const LONGEST: u64 = 1 << 13;

/// `n = Π base^exponent`, with different bases of at least 2 in rising order. Zero is one base by itself.
///
/// What is left without a small factor stays one base, prime or not. So two numbers may share a factor that nobody notices, but the product
/// is always right.
pub fn factor(n: &Nat, fuel: &mut Fuel) -> Result<Vec<(Int, u64)>, Stop> {
    let mut candidates = Candidates { next: 3 };
    let (mut found, mut rest) = first_primes(n, usize::MAX, &mut candidates, fuel)?;
    let mut outer = 1;
    // A long power, such as 10007^9999, may have a short base.
    if rest.bits() > LONGEST {
        (rest, outer) = take_roots(rest, fuel)?;
    }
    while rest.bits() <= LONGEST
        && candidates.next < TRIED
        && rest.to_u64().is_none_or(|rest| candidates.next.pow(2) <= rest)
    {
        rest = without_candidates(rest, usize::MAX, &mut candidates, outer, &mut found, fuel)?;
    }
    if !is_unit(&rest) {
        // What is still long has been through this already.
        let (base, inner) = if rest.bits() <= LONGEST { take_roots(rest, fuel)? } else { (rest, 1) };
        found.push((base.into(), inner * outer));
    }
    Ok(found)
}

/// The same for a number made of a few of the first primes. For any other one it is too much, and that is seen soon however long it is.
pub fn few_primes(n: &Nat, fuel: &mut Fuel) -> Result<Vec<(Int, u64)>, Stop> {
    // A factorial has all of them.
    const A_FEW: usize = 6;
    let (found, rest) = first_primes(n, A_FEW, &mut Candidates { next: 3 }, fuel)?;
    if is_unit(&rest) { Ok(found) } else { Err(Stop::TooBig) }
}

/// The powers of 2 and of the first few candidates in a number, and what is left. It is too much if there are more of those than `most`.
fn first_primes(
    n: &Nat,
    most: usize,
    candidates: &mut Candidates,
    fuel: &mut Fuel,
) -> Result<(Vec<(Int, u64)>, Nat), Stop> {
    fuel.spend(CALL + n.bits() / 32)?;
    let Some(twos) = n.trailing_zeros() else { return Ok((vec![(Int::ZERO, 1)], Nat::from_u64(1))) };
    let mut found = Vec::new();
    if twos > 0 {
        found.push((Int::from_i64(2), twos));
    }
    let rest = without_candidates(n.shr(twos), most, candidates, 1, &mut found, fuel)?;
    Ok((found, rest))
}

/// What is left of a number without the next candidates, which go to those that were found.
fn without_candidates(
    mut n: Nat,
    most: usize,
    candidates: &mut Candidates,
    outer: u64,
    found: &mut Vec<(Int, u64)>,
    fuel: &mut Fuel,
) -> Result<Nat, Stop> {
    // Several candidates share one long division.
    let (mut group, product) = candidates.group();
    fuel.spend(CALL)?;
    let remainder = n.div_rem(&Nat::from_u64(product), fuel)?.and_then(|(_, rest)| rest.to_u64()).unwrap_or(1);
    group.retain(|candidate| remainder % candidate == 0);
    if group.len() > most {
        return Err(Stop::TooBig);
    }
    for candidate in group {
        let (left, times) = divide_out(n, &Nat::from_u64(candidate), fuel)?;
        n = left;
        if times > 0 {
            found.push((Int::from_i64(candidate as i64), times * outer));
        }
    }
    Ok(n)
}

/// The base and the exponent of a number above one, if it is a power with an exponent made of small primes; otherwise the number and 1.
fn take_roots(mut n: Nat, fuel: &mut Fuel) -> Result<(Nat, u64), Stop> {
    let mut exponent = 1;
    for k in [2, 3, 5, 7, 11, 13] {
        while may_be_power(&n, k, fuel)?
            && let Some((root, true)) = n.root(k, fuel)?
        {
            n = root;
            exponent *= u64::from(k);
        }
    }
    Ok((n, exponent))
}

/// Whether a number may be a `k`-th power. Nearly all that are none leave other remainders than powers do, and a root takes far longer.
pub(crate) fn may_be_power(n: &Nat, k: u32, fuel: &mut Fuel) -> Result<bool, Stop> {
    const PRIMES: [u64; 15] = [3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53];
    let product = Nat::from_u64(PRIMES.iter().product());
    let rest = n.div_rem(&product, fuel)?.and_then(|(_, rest)| rest.to_u64()).unwrap_or(0);
    // If k divides p − 1, a power that p does not divide is 1 after being raised to (p − 1) ÷ k.
    let is_like_power = |p: &u64| (0..(p - 1) / u64::from(k)).fold(1, |power, _| power * (rest % p) % p) < 2;
    Ok(PRIMES.iter().filter(|p| (*p - 1).is_multiple_of(k.into())).all(is_like_power))
}

/// Whether a base from [`factor`] is a prime for certain.
pub fn is_surely_prime(base: &Int) -> bool {
    base.to_i64().is_some_and(|base| base < (TRIED * TRIED) as i64)
}

fn is_unit(n: &Nat) -> bool {
    n.to_u64() == Some(1)
}

/// What is left of `n` after dividing it by `by` as often as possible, and how often that is.
pub(crate) fn divide_out(n: Nat, by: &Nat, fuel: &mut Fuel) -> Result<(Nat, u64), Stop> {
    // A power of it and of nothing else is told by its length and its last digits, and is the longest work of all otherwise.
    let times = (log2(&n) + log2(by) / 2) / log2(by);
    if by.last_bits().wrapping_pow(times as u32) == n.last_bits() && by.pow(times, fuel)? == n {
        return Ok((Nat::from_u64(1), times));
    }
    // by, by², by⁴ and so on, until one does not divide n. Not all are tried, as every division takes about as long as the last one.
    let (mut powers, mut power) = (Vec::new(), by.clone());
    let mut rest = loop {
        if powers.len() % 4 == 3
            && let Some((_, rest)) = n.div_rem(&power, fuel)?
            && !rest.is_zero()
        {
            break rest;
        }
        // Then the square is larger than n.
        let is_last = 2 * power.bits() > n.bits() + 1;
        let square = if is_last { Nat::ZERO } else { power.mul(&power, fuel)? };
        powers.push(power);
        if is_last {
            break n.clone();
        }
        power = square;
    };
    // The next power never divides what is left, so a remainder is divisible as often as the number itself.
    let mut times = 0;
    while let Some(power) = powers.pop() {
        let Some((quotient, remainder)) = rest.div_rem(&power, fuel)? else { break };
        if remainder.is_zero() {
            times += 1 << powers.len();
            rest = quotient;
        } else {
            rest = remainder;
        }
    }
    let left = n.div_rem(&by.pow(times, fuel)?, fuel)?.map(|(quotient, _)| quotient);
    Ok((left.unwrap_or(n), times))
}

/// The odd numbers from 3 that 3 and 5 do not divide, and these two.
struct Candidates {
    next: u64,
}

impl Candidates {
    /// The next few candidates and their product, which fits in 64 bits.
    fn group(&mut self) -> (Vec<u64>, u64) {
        let (mut group, mut product) = (Vec::new(), 1_u64);
        while self.next < TRIED
            && let Some(larger) = product.checked_mul(self.next)
        {
            if self.next <= 5 || !(self.next.is_multiple_of(3) || self.next.is_multiple_of(5)) {
                group.push(self.next);
                product = larger;
            }
            self.next += 2;
        }
        (group, product)
    }
}
