//! Whole numbers of any size with a sign.
use crate::limb::{self, Limb, refuse};
use crate::{CALL, Fuel, Nat, Stop, div, factor, gcd, mul, nat};
use alloc::string::String;
use core::cmp::Ordering;
use core::fmt;

/// A whole number. What fits in 64 bits is kept in place, without an allocation.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Int(Repr);

/// Every value has one form only: what fits is always `Small`.
#[derive(Clone, PartialEq, Eq, Hash)]
enum Repr {
    Small(i64),
    Big { negative: bool, size: Nat },
}
use Repr::{Big, Small};

/// From so many limbs on it is worth a look whether two numbers are made of small primes.
const LONG: usize = 1 << 12;

/// The greatest common divisor of two long numbers. Euclid's method takes the square of their length, but `10^n` and `3^m`, or whatever else has
/// a few small primes only, are taken apart in much less. Where one division leaves next to nothing, there is no need for either.
fn long_gcd(a: &Nat, b: &Nat, fuel: &mut Fuel) -> Result<Nat, Stop> {
    let (long, short) = if a < b { (b, a) } else { (a, b) };
    let rest = long.div_rem(short, fuel)?.map_or(Nat::ZERO, |(_, rest)| rest);
    if rest.bits() + 64 > short.bits() {
        for (a, b) in [(a, b), (b, a)] {
            let powers = factor::few_primes(b, fuel);
            if powers == Err(Stop::TooBig) {
                continue;
            }
            return powers?.into_iter().try_fold(Nat::from_u64(1), |common, (prime, times)| {
                let prime = prime.magnitude();
                let own = factor::divide_out(a.clone(), &prime, fuel)?.1;
                common.mul(&prime.pow(own.min(times), fuel)?, fuel)
            });
        }
    }
    short.gcd(&rest, fuel)
}

/// What a product or a quotient costs that needs no rows.
const WORD_COST: u64 = CALL / 8;

impl Int {
    pub const ZERO: Int = Int(Small(0));
    pub const ONE: Int = Int(Small(1));

    pub const fn from_i64(value: i64) -> Int {
        Int(Small(value))
    }

    /// The value, if it is from −2^63 to 2^63 − 1.
    pub const fn to_i64(&self) -> Option<i64> {
        match self.0 {
            Small(value) => Some(value),
            Big { .. } => None,
        }
    }

    fn with_sign(negative: bool, size: Nat) -> Int {
        let small = size
            .to_u64()
            .and_then(|size| if negative { 0_i64.checked_sub_unsigned(size) } else { i64::try_from(size).ok() });
        Int(small.map_or(Big { negative, size }, Small))
    }

    /// The size without the sign.
    pub fn magnitude(&self) -> Nat {
        match &self.0 {
            Small(value) => Nat::from_u64(value.unsigned_abs()),
            Big { size, .. } => size.clone(),
        }
    }

    /// The limbs of the size; a small value puts them into `room`.
    fn limbs<'a>(&'a self, room: &'a mut [Limb; 2]) -> &'a [Limb] {
        match &self.0 {
            Small(value) => {
                let size = value.unsigned_abs();
                *room = [limb::low(size), limb::high(size)];
                match room {
                    [0, 0] => &[],
                    [first, 0] => core::slice::from_ref(first),
                    both => both,
                }
            }
            Big { size, .. } => size.limbs(),
        }
    }

    fn is_negative(&self) -> bool {
        matches!(self.0, Small(..0) | Big { negative: true, .. })
    }

    /// −1, 0 or 1.
    pub fn signum(&self) -> i32 {
        i32::from(!self.is_negative() && !self.is_zero()) - i32::from(self.is_negative())
    }

    pub fn is_zero(&self) -> bool {
        matches!(self.0, Small(0))
    }

    pub fn is_even(&self) -> bool {
        match &self.0 {
            Small(value) => value % 2 == 0,
            Big { size, .. } => size.is_even(),
        }
    }

    /// How often 2 divides the number; none for zero.
    pub fn trailing_zeros(&self) -> Option<u64> {
        match &self.0 {
            Small(0) => None,
            Small(value) => Some(value.trailing_zeros().into()),
            Big { size, .. } => size.trailing_zeros(),
        }
    }

    /// The length of the size in binary digits; 0 for zero.
    pub fn bits(&self) -> u64 {
        limb::bits(self.limbs(&mut [0; 2]))
    }

    pub fn neg(&self) -> Int {
        match &self.0 {
            Small(value) if *value != i64::MIN => Int(Small(-value)),
            _ => Int::with_sign(!self.is_negative(), self.magnitude()),
        }
    }

    pub fn abs(&self) -> Int {
        if self.is_negative() { self.neg() } else { self.clone() }
    }

    pub fn add(&self, other: &Int) -> Int {
        match (&self.0, &other.0) {
            (Small(a), Small(b)) if let Some(sum) = a.checked_add(*b) => Int(Small(sum)),
            _ => self.add_with_sign(other, other.is_negative()),
        }
    }

    pub fn sub(&self, other: &Int) -> Int {
        match (&self.0, &other.0) {
            (Small(a), Small(b)) if let Some(difference) = a.checked_sub(*b) => Int(Small(difference)),
            _ => self.add_with_sign(other, !other.is_negative()),
        }
    }

    /// `self` plus a number of the size of `other` and the given sign.
    fn add_with_sign(&self, other: &Int, other_negative: bool) -> Int {
        let (mut room_a, mut room_b) = ([0; 2], [0; 2]);
        let (a, b) = (self.limbs(&mut room_a), other.limbs(&mut room_b));
        let negative = self.is_negative();
        let (negative, size) = if negative == other_negative {
            (negative, limb::add(a, b))
        } else if limb::cmp(a, b) == Ordering::Less {
            (other_negative, limb::sub(b, a))
        } else {
            (negative, limb::sub(a, b))
        };
        Int::with_sign(negative, Nat::from_limbs(size))
    }

    pub fn mul(&self, other: &Int, fuel: &mut Fuel) -> Result<Int, Stop> {
        if let (Small(a), Small(b)) = (&self.0, &other.0)
            && let Some(product) = a.checked_mul(*b)
        {
            fuel.spend(WORD_COST)?;
            return Ok(Int(Small(product)));
        }
        let (mut room_a, mut room_b) = ([0; 2], [0; 2]);
        let size = mul::mul(self.limbs(&mut room_a), other.limbs(&mut room_b), fuel)?;
        Ok(Int::with_sign(self.is_negative() != other.is_negative(), Nat::from_limbs(size)))
    }

    /// `self · 2^bits` for any number of bits.
    pub fn shl(&self, bits: u64, fuel: &mut Fuel) -> Result<Int, Stop> {
        Ok(Int::with_sign(self.is_negative(), self.magnitude().shl(bits, fuel)?))
    }

    /// `self ÷ 2^bits`, rounded down, towards minus infinity: −1 stays −1.
    pub fn shr(&self, bits: u64) -> Int {
        match &self.0 {
            Small(value) => Int(Small(value >> bits.min(63))),
            Big { negative, size } => {
                let floor = Int::with_sign(*negative, size.shr(bits));
                let is_exact = !negative || size.trailing_zeros().is_some_and(|zeros| zeros >= bits);
                if is_exact { floor } else { floor.sub(&Int::ONE) }
            }
        }
    }

    /// `self ÷ 2^bits`, rounded to the nearest whole number, and up from halfway.
    pub fn shr_nearest(&self, bits: u64) -> Int {
        if bits == 0 { self.clone() } else { self.shr(bits - 1).add(&Int::ONE).shr(1) }
    }

    /// `self ÷ 2^bits`, rounded to the nearest whole number, and away from zero from halfway. This one reads only the digits that it keeps
    /// and one more, also those of a negative number, so it is the one for a few digits of a long number.
    pub fn shr_rounded(&self, bits: u64) -> Int {
        match &self.0 {
            Small(0..) => self.shr_nearest(bits),
            Small(_) => self.neg().shr_nearest(bits).neg(),
            Big { negative, size } => Int::with_sign(*negative, size.shr_nearest(bits)),
        }
    }

    /// Quotient rounded towards zero, and a remainder with the sign of `self`; none when `other` is zero.
    pub fn div_rem(&self, other: &Int, fuel: &mut Fuel) -> Result<Option<(Int, Int)>, Stop> {
        if other.is_zero() { refuse(fuel) } else { self.divide(other, fuel).map(Some) }
    }

    /// Quotient rounded down, and a remainder with the sign of `other`; none when `other` is zero.
    pub fn div_rem_floor(&self, other: &Int, fuel: &mut Fuel) -> Result<Option<(Int, Int)>, Stop> {
        if other.is_zero() { refuse(fuel) } else { self.divide_down(other, fuel).map(Some) }
    }

    /// The quotient rounded down; none when `other` is zero.
    pub fn div_floor(&self, other: &Int, fuel: &mut Fuel) -> Result<Option<Int>, Stop> {
        Ok(self.div_rem_floor(other, fuel)?.map(|(quotient, _)| quotient))
    }

    /// [`Int::div_rem`] by a number that is not zero.
    pub(crate) fn divide(&self, other: &Int, fuel: &mut Fuel) -> Result<(Int, Int), Stop> {
        if let (Small(a), Small(b)) = (&self.0, &other.0)
            && let (Some(quotient), Some(rest)) = (a.checked_div(*b), a.checked_rem(*b))
        {
            fuel.spend(WORD_COST)?;
            return Ok((Int(Small(quotient)), Int(Small(rest))));
        }
        let (mut room_a, mut room_b) = ([0; 2], [0; 2]);
        let (quotient, rest) = div::div_rem(self.limbs(&mut room_a), other.limbs(&mut room_b), fuel)?;
        let quotient = Int::with_sign(self.is_negative() != other.is_negative(), Nat::from_limbs(quotient));
        Ok((quotient, Int::with_sign(self.is_negative(), Nat::from_limbs(rest))))
    }

    /// [`Int::div_rem_floor`] by a number that is not zero.
    pub(crate) fn divide_down(&self, other: &Int, fuel: &mut Fuel) -> Result<(Int, Int), Stop> {
        let (quotient, rest) = self.divide(other, fuel)?;
        if rest.signum() * other.signum() < 0 {
            // Up to here `other` may have cost nothing, when `self` is shorter.
            fuel.spend(other.bits() / u64::from(limb::BITS))?;
            return Ok((quotient.sub(&Int::ONE), rest.add(other)));
        }
        Ok((quotient, rest))
    }

    /// The greatest common divisor, never negative; `gcd(a, 0)` is the size of `a`.
    pub fn gcd(&self, other: &Int, fuel: &mut Fuel) -> Result<Int, Stop> {
        if let (Small(a), Small(b)) = (&self.0, &other.0) {
            fuel.spend(gcd::WIDE_COST)?;
            return Ok(Nat::from_u64(gcd::gcd_wide(a.unsigned_abs(), b.unsigned_abs())).into());
        }
        let (mut room_a, mut room_b) = ([0; 2], [0; 2]);
        let (a, b) = (self.limbs(&mut room_a), other.limbs(&mut room_b));
        if a.len().min(b.len()) > LONG {
            return long_gcd(&self.magnitude(), &other.magnitude(), fuel).map(Int::from);
        }
        Ok(Nat::from_limbs(gcd::gcd(a, b, fuel)?).into())
    }

    /// `self^exponent`; `0^0` is 1.
    pub fn pow(&self, exponent: u64, fuel: &mut Fuel) -> Result<Int, Stop> {
        let negative = self.is_negative() && exponent % 2 == 1;
        Ok(Int::with_sign(negative, self.magnitude().pow(exponent, fuel)?))
    }

    /// The remainder of `self^exponent ÷ modulus`, from 0 up to below `modulus` for a negative base too; none when `modulus` is zero.
    pub fn mod_pow(&self, exponent: &Nat, modulus: &Nat, fuel: &mut Fuel) -> Result<Option<Nat>, Stop> {
        if modulus.is_zero() {
            return refuse(fuel);
        }
        let power = self.magnitude().mod_pow(exponent, modulus, fuel)?;
        if self.is_negative() && !exponent.is_even() {
            fuel.spend(modulus.limbs().len() as u64)?;
            return Ok(power.and_then(|power| if power.is_zero() { Some(power) } else { modulus.checked_sub(&power) }));
        }
        Ok(power)
    }

    /// The `k`-th root rounded down, and whether it is exact. None for `k = 0`, and none for a negative number and an even `k`.
    pub fn root(&self, k: u32, fuel: &mut Fuel) -> Result<Option<(Int, bool)>, Stop> {
        if self.is_negative() && k.is_multiple_of(2) {
            return refuse(fuel);
        }
        let Some((size, is_exact)) = self.magnitude().root(k, fuel)? else { return Ok(None) };
        let root = Int::with_sign(self.is_negative(), size);
        let is_above = self.is_negative() && !is_exact;
        Ok(Some((if is_above { root.sub(&Int::ONE) } else { root }, is_exact)))
    }

    /// `1 · 2 · … · n`.
    pub fn factorial(n: u64, fuel: &mut Fuel) -> Result<Int, Stop> {
        Ok(Nat::factorial(n, fuel)?.into())
    }

    /// The binary digits of the size of `self^exponent` without working it out: never fewer than there are, and one more at most for an exponent
    /// below 2^28.
    pub fn bits_of_power(&self, exponent: u64, fuel: &mut Fuel) -> Result<u64, Stop> {
        // The size is copied, however little of it is looked at.
        fuel.spend(100 + self.bits() / 32)?;
        Ok(if self.is_zero() { u64::from(exponent == 0) } else { nat::bits_of_power(&self.magnitude(), exponent) })
    }

    /// The same for `1 · 2 · … · n`, and two more at most for an `n` below 2^26.
    pub fn bits_of_factorial(n: u64) -> u64 {
        nat::bits_of_factorial(n)
    }

    /// The number written in decimal digits, with `-` in front if it is negative; none for anything else.
    pub fn parse(text: &str, fuel: &mut Fuel) -> Result<Option<Int>, Stop> {
        let digits = text.strip_prefix('-');
        let size = Nat::parse(digits.unwrap_or(text), fuel)?;
        Ok(size.map(|size| Int::with_sign(digits.is_some(), size)))
    }

    /// Decimal digits, with `-` in front if the number is negative.
    pub fn to_decimal(&self, fuel: &mut Fuel) -> Result<String, Stop> {
        let mut digits = self.magnitude().to_decimal(fuel)?;
        if self.is_negative() {
            digits.insert(0, '-');
        }
        Ok(digits)
    }
}

impl From<Nat> for Int {
    fn from(size: Nat) -> Int {
        Int::with_sign(false, size)
    }
}

impl Ord for Int {
    fn cmp(&self, other: &Int) -> Ordering {
        if let (Small(a), Small(b)) = (&self.0, &other.0) {
            return a.cmp(b);
        }
        let (mut room_a, mut room_b) = ([0; 2], [0; 2]);
        let sizes = limb::cmp(self.limbs(&mut room_a), other.limbs(&mut room_b));
        match (self.is_negative(), other.is_negative()) {
            (false, false) => sizes,
            (true, true) => sizes.reverse(),
            (is_below, _) => {
                if is_below {
                    Ordering::Less
                } else {
                    Ordering::Greater
                }
            }
        }
    }
}

impl PartialOrd for Int {
    fn partial_cmp(&self, other: &Int) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// In hexadecimal, with the sign in front.
impl fmt::Debug for Int {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{:?}", if self.is_negative() { "-" } else { "" }, self.magnitude())
    }
}
