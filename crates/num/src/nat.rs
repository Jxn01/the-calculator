//! Whole numbers from zero up, of any size.
use crate::limb::{self, BITS, Limb, refuse};
use crate::root::{self, log2};
use crate::{CALL, Fuel, Stop, div, gcd, mul, radix};
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::fmt;

/// A whole number, zero or more.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Nat(Vec<Limb>);

impl Nat {
    pub const ZERO: Nat = Nat(Vec::new());

    pub(crate) fn from_limbs(mut limbs: Vec<Limb>) -> Nat {
        limb::trim(&mut limbs);
        Nat(limbs)
    }

    pub(crate) fn limbs(&self) -> &[Limb] {
        &self.0
    }

    pub fn from_u64(value: u64) -> Nat {
        Nat(limb::from_wide(value))
    }

    /// The value, if it is below 2^64.
    pub fn to_u64(&self) -> Option<u64> {
        limb::to_wide(&self.0)
    }

    /// The remainder of the number divided by 2^64.
    pub(crate) fn last_bits(&self) -> u64 {
        limb::join(self.0.get(1).copied().unwrap_or(0), self.0.first().copied().unwrap_or(0))
    }

    /// The length in binary digits; 0 for zero.
    pub fn bits(&self) -> u64 {
        limb::bits(&self.0)
    }

    pub fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    pub fn is_even(&self) -> bool {
        self.0.first().is_none_or(|limb| limb % 2 == 0)
    }

    /// How often 2 divides the number; none for zero.
    pub fn trailing_zeros(&self) -> Option<u64> {
        let (zeros, limb) = self.0.iter().enumerate().find(|&(_, &limb)| limb != 0)?;
        Some(zeros as u64 * u64::from(BITS) + u64::from(limb.trailing_zeros()))
    }

    /// The binary digit worth 2^index.
    fn bit(&self, index: u64) -> bool {
        let limb = usize::try_from(index / u64::from(BITS)).ok().and_then(|i| self.0.get(i));
        limb.is_some_and(|limb| limb >> (index % u64::from(BITS)) & 1 == 1)
    }

    /// `self · 2^bits` for any number of bits.
    pub fn shl(&self, bits: u64, fuel: &mut Fuel) -> Result<Nat, Stop> {
        self.spend_walk(fuel)?;
        if self.is_zero() {
            return Ok(Nat::ZERO);
        }
        let length = self.bits().saturating_add(bits);
        fuel.allow(length.div_ceil(8))?;
        fuel.spend(bits / u64::from(BITS))?;
        Ok(Nat(limb::shl(&self.0, bits)))
    }

    /// `self ÷ 2^bits`, rounded down.
    pub fn shr(&self, bits: u64) -> Nat {
        Nat(limb::shr(&self.0, bits))
    }

    /// `self ÷ 2^bits`, rounded to the nearest whole number, and up from halfway. Reads only the digits that it keeps and one more.
    pub fn shr_nearest(&self, bits: u64) -> Nat {
        let floor = self.shr(bits);
        if bits > 0 && self.bit(bits - 1) { floor.add(&Nat::from_u64(1)) } else { floor }
    }

    pub fn add(&self, other: &Nat) -> Nat {
        Nat(limb::add(&self.0, &other.0))
    }

    /// `self − other`, if that is not below zero.
    pub fn checked_sub(&self, other: &Nat) -> Option<Nat> {
        (*self >= *other).then(|| Nat(limb::sub(&self.0, &other.0)))
    }

    /// Multiplying a number by itself, the same variable twice, takes less work: about three quarters for a large one.
    pub fn mul(&self, other: &Nat, fuel: &mut Fuel) -> Result<Nat, Stop> {
        mul::mul(&self.0, &other.0, fuel).map(Nat)
    }

    /// Quotient and remainder; none when `other` is zero.
    pub fn div_rem(&self, other: &Nat, fuel: &mut Fuel) -> Result<Option<(Nat, Nat)>, Stop> {
        if other.is_zero() {
            return refuse(fuel);
        }
        let (quotient, rest) = div::div_rem(&self.0, &other.0, fuel)?;
        Ok(Some((Nat(quotient), Nat(rest))))
    }

    /// The greatest common divisor; `gcd(a, 0)` is `a`.
    pub fn gcd(&self, other: &Nat, fuel: &mut Fuel) -> Result<Nat, Stop> {
        gcd::gcd(&self.0, &other.0, fuel).map(Nat)
    }

    /// `self^exponent`; `0^0` is 1.
    pub fn pow(&self, exponent: u64, fuel: &mut Fuel) -> Result<Nat, Stop> {
        self.spend_walk(fuel)?;
        let Some(highest) = exponent.checked_ilog2() else { return Ok(Nat::from_u64(1)) };
        let Some(zeros) = self.trailing_zeros() else { return Ok(Nat::ZERO) };
        allow_power_of_two((u128::from(log2(self)) * u128::from(exponent)) >> 32, fuel)?;
        let odd = self.shr(zeros);
        let mut power = odd.clone();
        for index in (0..highest).rev() {
            power = power.mul(&power, fuel)?;
            if exponent >> index & 1 == 1 {
                power = power.mul(&odd, fuel)?;
            }
        }
        power.shl(zeros * exponent, fuel)
    }

    /// The remainder of `self^exponent ÷ modulus`; none when `modulus` is zero.
    pub fn mod_pow(&self, exponent: &Nat, modulus: &Nat, fuel: &mut Fuel) -> Result<Option<Nat>, Stop> {
        if modulus.is_zero() {
            return refuse(fuel);
        }
        let reduce = |value: Nat, fuel: &mut Fuel| Ok(Nat(div::div_rem(&value.0, &modulus.0, fuel)?.1));
        let base = reduce(self.clone(), fuel)?;
        // A window reads up to `width` binary digits of the exponent at once; longer exponents repay a larger table.
        let width: u64 = match exponent.bits() {
            0..=23 => 1,
            24..=79 => 3,
            80..=239 => 4,
            240..=671 => 5,
            _ => 6,
        };
        let square = if width > 1 { reduce(base.mul(&base, fuel)?, fuel)? } else { Nat::ZERO };
        let mut odd_powers = vec![base];
        while odd_powers.len() < 1 << (width - 1) {
            let Some(last) = odd_powers.last() else { break };
            let next = reduce(last.mul(&square, fuel)?, fuel)?;
            odd_powers.push(next);
        }
        let mut power = reduce(Nat::from_u64(1), fuel)?;
        let mut left = exponent.bits();
        while left > 0 {
            // A window ends in a 1, so only odd powers are needed; a 0 is a window by itself.
            let highest = left - 1;
            let start = if exponent.bit(highest) {
                (left.saturating_sub(width)..highest).find(|&index| exponent.bit(index)).unwrap_or(highest)
            } else {
                highest
            };
            let window = (start..left).rev().fold(0, |value, index| value << 1 | usize::from(exponent.bit(index)));
            for _ in start..left {
                power = reduce(power.mul(&power, fuel)?, fuel)?;
            }
            if window > 0
                && let Some(factor) = odd_powers.get(window / 2)
            {
                power = reduce(power.mul(factor, fuel)?, fuel)?;
            }
            left = start;
        }
        Ok(Some(power))
    }

    /// The `k`-th root rounded down, and whether it is exact; none for `k = 0`.
    pub fn root(&self, k: u32, fuel: &mut Fuel) -> Result<Option<(Nat, bool)>, Stop> {
        self.spend_walk(fuel)?;
        if k == 0 {
            return Ok(None);
        }
        if k == 1 || self.bits() <= 1 {
            return Ok(Some((self.clone(), true)));
        }
        if self.bits() <= u64::from(k) {
            return Ok(Some((Nat::from_u64(1), false)));
        }
        root::root(self, k, fuel).map(Some)
    }

    /// `1 · 2 · … · n`.
    pub fn factorial(n: u64, fuel: &mut Fuel) -> Result<Nat, Stop> {
        fuel.spend(CALL)?;
        if n < 2 {
            return Ok(Nat::from_u64(1));
        }
        // n! is more than (n/e)^n.
        let each = log2(&Nat::from_u64(n)).saturating_sub(LOG2_OF_E);
        allow_power_of_two((u128::from(n) * u128::from(each)) >> 32, fuel)?;
        let n = Limb::try_from(n).map_err(|_| Stop::TooBig)?;
        // The odd part of n! is that of (n/2)! times the odd numbers up to n, so each product of odd numbers is worked out once.
        let mut odd_product = Nat::from_u64(1);
        let mut result = Nat::from_u64(1);
        let mut done = 1;
        for halvings in (0..BITS - n.leading_zeros()).rev() {
            let last_odd = ((n >> halvings) - 1) | 1;
            if last_odd > done {
                odd_product = odd_product.mul(&product_of_odds(done + 2, (last_odd - done) / 2, fuel)?, fuel)?;
                done = last_odd;
            }
            result = result.mul(&odd_product, fuel)?;
        }
        result.shl(u64::from(n - n.count_ones()), fuel)
    }

    /// The number written in decimal digits; none when anything but digits 0 to 9 is there, or nothing at all.
    pub fn parse(text: &str, fuel: &mut Fuel) -> Result<Option<Nat>, Stop> {
        fuel.spend(CALL + text.len() as u64)?;
        if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
            return Ok(None);
        }
        radix::from_decimal(text.as_bytes(), fuel).map(|limbs| Some(Nat(limbs)))
    }

    pub fn to_decimal(&self, fuel: &mut Fuel) -> Result<String, Stop> {
        radix::to_decimal(&self.0, fuel)
    }

    /// Pays for one walk over the number, ahead of an answer that may need nothing more.
    fn spend_walk(&self, fuel: &mut Fuel) -> Result<(), Stop> {
        fuel.spend(CALL + self.0.len() as u64)
    }

    /// `self · factor`, in one walk.
    pub(crate) fn times(mut self, factor: Limb) -> Nat {
        let carry = limb::mul_limb(&mut self.0, factor, 0);
        self.0.push(carry);
        Nat::from_limbs(self.0)
    }
}

impl Ord for Nat {
    fn cmp(&self, other: &Nat) -> Ordering {
        limb::cmp(&self.0, &other.0)
    }
}

impl PartialOrd for Nat {
    fn partial_cmp(&self, other: &Nat) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// In hexadecimal, which takes one walk at any size.
impl fmt::Debug for Nat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "0x{:x}", self.0.last().unwrap_or(&0))?;
        self.0.iter().rev().skip(1).try_for_each(|limb| write!(f, "{limb:08x}"))
    }
}

/// log2(e) times 2^32, rounded up.
const LOG2_OF_E: u64 = 0x1_7154_7653;

/// More than [`log2`] is below the true logarithm.
const LOG_ERROR: u64 = 16;

/// No less than the binary digits of `base^exponent`; `base` is not zero.
pub(crate) fn bits_of_power(base: &Nat, exponent: u64) -> u64 {
    if base.bits() == 1 { 1 } else { above(log2(base) + LOG_ERROR, exponent, 0) }
}

/// The same for `1 · 2 · … · n`, which is no more than e · √n · (n/e)^n.
pub(crate) fn bits_of_factorial(n: u64) -> u64 {
    if n < 2 {
        return 1;
    }
    let log = log2(&Nat::from_u64(n)) + LOG_ERROR;
    let more = log / 2 + LOG2_OF_E;
    above(log.saturating_sub(LOG2_OF_E - 1), n, more)
}

/// The binary digits of a number whose logarithm to base 2 is `each · times + more`, in units of 2^−32.
fn above(each: u64, times: u64, more: u64) -> u64 {
    let log = u128::from(each) * u128::from(times) + u128::from(more);
    u64::try_from((log >> 32) + 1).unwrap_or(u64::MAX)
}

/// Asks whether a number of at least 2^log fits: it has log + 1 binary digits or more.
fn allow_power_of_two(log: u128, fuel: &Fuel) -> Result<(), Stop> {
    fuel.allow(u64::try_from(log / 8 + 1).map_err(|_| Stop::TooBig)?)
}

/// `first · (first + 2) · …`, `count` factors, by halves so that the large multiplications are few and even.
fn product_of_odds(first: Limb, count: Limb, fuel: &mut Fuel) -> Result<Nat, Stop> {
    if count > 32 {
        let half = count / 2;
        let lower = product_of_odds(first, half, fuel)?;
        return lower.mul(&product_of_odds(first + 2 * half, count - half, fuel)?, fuel);
    }
    fuel.spend(CALL + u64::from(count * count / 2))?;
    Ok((0..count).fold(Nat::from_u64(1), |product, i| product.times(first + 2 * i)))
}
