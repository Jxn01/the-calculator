//! The greatest common divisor of limb rows, by Lehmer's algorithm.
use crate::div::div_rem;
use crate::limb::{BITS, Limb, Wide, cmp, from_wide, join, low, to_wide, trim};
use crate::{CALL, Fuel, Stop};
use alloc::vec::Vec;
use core::cmp::Ordering;

/// What [`gcd_wide`] costs: about one step for each binary digit.
pub const WIDE_COST: u64 = CALL;

pub fn gcd(a: &[Limb], b: &[Limb], fuel: &mut Fuel) -> Result<Vec<Limb>, Stop> {
    fuel.spend(CALL + (a.len() + b.len()) as u64)?;
    // No more twos are common than the other one has, so nothing is lost with the zeros at the end of a long power of two or ten.
    let zeros = |row: &[Limb]| row.iter().take_while(|&&limb| limb == 0).count();
    let (of_a, of_b) = (zeros(a), zeros(b));
    let (a, b) = match (a.get(of_a.saturating_sub(of_b + 1)..), b.get(of_b.saturating_sub(of_a + 1)..)) {
        (Some(less_a), Some(less_b)) if !a.is_empty() && !b.is_empty() => (less_a, less_b),
        _ => (a, b),
    };
    let (mut a, mut b) = if cmp(a, b) == Ordering::Less { (b.to_vec(), a.to_vec()) } else { (a.to_vec(), b.to_vec()) };
    // From here on a ≥ b.
    while !b.is_empty() {
        if let (Some(a), Some(b)) = (to_wide(&a), to_wide(&b)) {
            fuel.spend(WIDE_COST)?;
            return Ok(from_wide(gcd_wide(a, b)));
        }
        if let Some(steps) = Steps::foresee(&a, &b) {
            fuel.spend(CALL + 2 * a.len() as u64)?;
            steps.take(&mut a, &mut b);
        } else {
            let rest = div_rem(&a, &b, fuel)?.1;
            a = core::mem::replace(&mut b, rest);
        }
    }
    Ok(a)
}

/// The same for two machine words, by halving and subtracting.
pub fn gcd_wide(mut a: Wide, mut b: Wide) -> Wide {
    if a == 0 || b == 0 {
        return a | b;
    }
    let shift = (a | b).trailing_zeros();
    a >>= a.trailing_zeros();
    while b != 0 {
        b >>= b.trailing_zeros();
        (a, b) = (a.min(b), a.abs_diff(b));
    }
    a << shift
}

/// Several steps of Euclid's algorithm in one: up to signs, `a ← u0·a + v0·b` and `b ← u1·a + v1·b`.
/// In each sum exactly one side is subtracted: `v0` and `u1` when `even`, otherwise `u0` and `v1`.
struct Steps {
    u0: Limb,
    u1: Limb,
    v0: Limb,
    v1: Limb,
    even: bool,
}

impl Steps {
    /// The steps that the top 64 bits alone decide; none when not even the first one is certain.
    fn foresee(a: &[Limb], b: &[Limb]) -> Option<Steps> {
        let shift = a.last()?.leading_zeros();
        let top = |row: &[Limb]| {
            let limb = |below: usize| a.len().checked_sub(below).and_then(|i| row.get(i)).copied().unwrap_or(0);
            join(limb(1), limb(2)) << shift | (Wide::from(limb(3)) << shift) >> BITS
        };
        let (mut a, mut b) = (top(a), top(b));
        let (mut u0, mut u1, mut u2) = (0, 1, 0);
        let (mut v0, mut v1, mut v2) = (0, 0, 1);
        let mut even = false;
        // Collins' condition: while it holds, the cut off bits cannot change the quotient, and no factor passes 32 bits.
        while b >= v2 && a - b >= v1 + v2 {
            let quotient = a / b;
            (a, b) = (b, a % b);
            (u0, u1, u2) = (u1, u2, u1 + quotient * u2);
            (v0, v1, v2) = (v1, v2, v1 + quotient * v2);
            even = !even;
        }
        debug_assert!([u0, u1, v0, v1].iter().all(|&factor| factor <= Wide::from(Limb::MAX)));
        (v0 != 0).then_some(Steps { u0: low(u0), u1: low(u1), v0: low(v0), v1: low(v1), even })
    }

    fn take(&self, a: &mut Vec<Limb>, b: &mut Vec<Limb>) {
        b.resize(a.len(), 0);
        let (mut new_a, mut new_b) = (Difference::default(), Difference::default());
        for (a, b) in a.iter_mut().zip(b.iter_mut()) {
            let (x, y) = (*a, *b);
            if self.even {
                *a = new_a.next((x, self.u0), (y, self.v0));
                *b = new_b.next((y, self.v1), (x, self.u1));
            } else {
                *a = new_a.next((y, self.v0), (x, self.u0));
                *b = new_b.next((x, self.u1), (y, self.v1));
            }
        }
        debug_assert!(new_a.is_done() && new_b.is_done());
        trim(a);
        trim(b);
    }
}

/// The difference of two products of a row and a limb, limb by limb.
#[derive(Default)]
struct Difference {
    plus: Wide,
    minus: Wide,
    borrow: Wide,
}

impl Difference {
    #[inline]
    fn next(&mut self, plus: (Limb, Limb), minus: (Limb, Limb)) -> Limb {
        self.plus += Wide::from(plus.0) * Wide::from(plus.1);
        self.minus += Wide::from(minus.0) * Wide::from(minus.1);
        let digit = Wide::from(low(self.plus)).wrapping_sub(Wide::from(low(self.minus)) + self.borrow);
        self.plus >>= BITS;
        self.minus >>= BITS;
        self.borrow = digit >> (Wide::BITS - 1);
        low(digit)
    }

    fn is_done(&self) -> bool {
        self.plus == self.minus + self.borrow
    }
}
