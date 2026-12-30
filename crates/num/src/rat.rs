//! Fractions of whole numbers of any size.
use crate::limb::{BITS, refuse};
use crate::{CALL, Fuel, Int, Nat, Stop};

/// A fraction in lowest terms, with the sign on top: equal fractions are stored alike.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Rat {
    num: Int,
    den: Int,
}

impl Rat {
    /// `num ÷ den`; none when `den` is zero.
    pub fn new(num: Int, den: Int, fuel: &mut Fuel) -> Result<Option<Rat>, Stop> {
        if den.is_zero() {
            return refuse(fuel);
        }
        let common = num.gcd(&den, fuel)?;
        let rat = Rat { num: exact(&num, &common, fuel)?, den: exact(&den, &common, fuel)? };
        Ok(Some(rat.with_sign_on_top()))
    }

    fn with_sign_on_top(self) -> Rat {
        if self.den.signum() < 0 { Rat { num: self.num.neg(), den: self.den.neg() } } else { self }
    }

    pub fn num(&self) -> &Int {
        &self.num
    }

    /// Always above zero.
    pub fn den(&self) -> &Int {
        &self.den
    }

    /// The value, if it is a whole number.
    pub fn to_int(&self) -> Option<&Int> {
        (self.den == Int::ONE).then_some(&self.num)
    }

    pub fn is_zero(&self) -> bool {
        self.num.is_zero()
    }

    /// −1, 0 or 1.
    pub fn signum(&self) -> i32 {
        self.num.signum()
    }

    pub fn neg(&self) -> Rat {
        Rat { num: self.num.neg(), den: self.den.clone() }
    }

    pub fn abs(&self) -> Rat {
        Rat { num: self.num.abs(), den: self.den.clone() }
    }

    pub fn add(&self, other: &Rat, fuel: &mut Fuel) -> Result<Rat, Stop> {
        // With g = gcd(b, d), a/b + c/d = (a·(d/g) + c·(b/g)) ÷ (b·d/g), and only a divisor of g can still be cancelled.
        let common = self.den.gcd(&other.den, fuel)?;
        let (left, right) = (exact(&other.den, &common, fuel)?, exact(&self.den, &common, fuel)?);
        let num = self.num.mul(&left, fuel)?.add(&other.num.mul(&right, fuel)?);
        let again = if common == Int::ONE { common } else { num.gcd(&common, fuel)? };
        Ok(Rat { num: exact(&num, &again, fuel)?, den: exact(&other.den, &again, fuel)?.mul(&right, fuel)? })
    }

    pub fn sub(&self, other: &Rat, fuel: &mut Fuel) -> Result<Rat, Stop> {
        self.add(&other.neg(), fuel)
    }

    pub fn mul(&self, other: &Rat, fuel: &mut Fuel) -> Result<Rat, Stop> {
        // Cancelling crosswise first keeps the numbers small and leaves nothing to cancel afterwards.
        let one = self.num.gcd(&other.den, fuel)?;
        let two = other.num.gcd(&self.den, fuel)?;
        Ok(Rat {
            num: exact(&self.num, &one, fuel)?.mul(&exact(&other.num, &two, fuel)?, fuel)?,
            den: exact(&self.den, &two, fuel)?.mul(&exact(&other.den, &one, fuel)?, fuel)?,
        })
    }

    /// None when `other` is zero.
    pub fn div(&self, other: &Rat, fuel: &mut Fuel) -> Result<Option<Rat>, Stop> {
        let Some(inverse) = other.inverse() else { return refuse(fuel) };
        self.mul(&inverse, fuel).map(Some)
    }

    /// `1 ÷ self`; none for zero.
    fn inverse(&self) -> Option<Rat> {
        (!self.is_zero()).then(|| Rat { num: self.den.clone(), den: self.num.clone() }.with_sign_on_top())
    }

    /// `self^exponent`; `0^0` is 1, and zero to a negative power is none.
    pub fn pow(&self, exponent: i64, fuel: &mut Fuel) -> Result<Option<Rat>, Stop> {
        let base = if exponent < 0 { self.inverse() } else { Some(self.clone()) };
        let Some(base) = base else { return refuse(fuel) };
        let times = exponent.unsigned_abs();
        Ok(Some(Rat { num: base.num.pow(times, fuel)?, den: base.den.pow(times, fuel)? }))
    }

    /// The largest whole number that is not above the fraction.
    pub fn floor(&self, fuel: &mut Fuel) -> Result<Int, Stop> {
        Ok(self.num.divide_down(&self.den, fuel)?.0)
    }

    /// How many digits follow the decimal point, if they end: the denominator is then 2^a · 5^b, and the answer the larger of a and b.
    pub fn terminating(&self, fuel: &mut Fuel) -> Result<Option<u64>, Stop> {
        fuel.spend(CALL + self.den.bits() / u64::from(BITS))?;
        let den = self.den.magnitude();
        let twos = den.trailing_zeros().unwrap_or(0);
        let odd = den.shr(twos);
        // Every length in binary digits belongs to one power of five at most. This is log5(2) · 2^64.
        const LOG5_OF_2: u128 = 0x6e40_d1a4_143d_cb94;
        let fives = (u128::from(odd.bits() - 1) * LOG5_OF_2).div_ceil(1 << 64) as u64;
        // Comparing the last 64 bits first settles nearly every other denominator without the large power.
        let mut last = 1_u64;
        for index in (0..64).rev() {
            last = last.wrapping_mul(last).wrapping_mul(if fives >> index & 1 == 1 { 5 } else { 1 });
        }
        let is_power = odd.last_bits() == last && Nat::from_u64(5).pow(fives, fuel)? == odd;
        Ok(is_power.then_some(twos.max(fives)))
    }
}

impl From<Int> for Rat {
    fn from(num: Int) -> Rat {
        Rat { num, den: Int::ONE }
    }
}

/// `a ÷ b` for a `b` that divides it, so it is not zero.
fn exact(a: &Int, b: &Int, fuel: &mut Fuel) -> Result<Int, Stop> {
    if *b == Int::ONE { Ok(a.clone()) } else { Ok(a.divide(b, fuel)?.0) }
}
