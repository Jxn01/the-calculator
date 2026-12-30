use crate::consts::{e, ln2, pi};
use crate::{Fuel, Int, Stop};
use alloc::string::String;

type Constant = fn(u64, &mut Fuel) -> Result<Int, Stop>;

/// The first `count` digits after the point: both ends of what the promise allows must have the same.
fn digits_after_the_point(constant: Constant, count: u64) -> String {
    let fuel = &mut Fuel::unlimited();
    let bits = count * 10 / 3 + 40;
    let value = constant(bits, fuel).unwrap();
    let scale = Int::from_i64(10).pow(count, fuel).unwrap();
    let mut cut = |end: &Int| end.mul(&scale, fuel).unwrap().shr(bits);
    let (low, high) = (cut(&value.sub(&Int::ONE)), cut(&value.add(&Int::ONE)));
    assert_eq!(low, high, "not decided at {bits} bits");
    let digits = low.to_decimal(fuel).unwrap();
    digits[digits.len() - count as usize..].into()
}

/// The reference digits come from PARI and from mpmath, which agree.
#[test]
fn a_thousand_digits() {
    let cases: [(Constant, &str, &str); 3] = [
        (pi, "14159265358979323846264338327950288419716939937510", "2164201989"),
        (e, "71828182845904523536028747135266249775724709369995", "9570350354"),
        (ln2, "69314718055994530941723212145817656807550013436025", "2344535347"),
    ];
    for (constant, first, last) in cases {
        let digits = digits_after_the_point(constant, 1000);
        assert_eq!((&digits[..50], &digits[990..]), (first, last));
    }
}

#[test]
fn every_length_keeps_the_promise() {
    let fuel = &mut Fuel::unlimited();
    for constant in [pi, e, ln2] {
        // The long value is within 1 too, which is next to nothing at the scale of a short one.
        let long = constant(3000, fuel).unwrap();
        let unit = |bits| Int::ONE.shl(3000 - bits, &mut Fuel::unlimited()).unwrap();
        for bits in (0..700).chain((700..2900).step_by(37)) {
            let short = constant(bits, fuel).unwrap().shl(3000 - bits, fuel).unwrap();
            assert!(short.sub(&long).abs() <= unit(bits).add(&Int::ONE), "{bits} bits");
        }
    }
}

#[test]
fn long_constants_stop() {
    for constant in [pi, e, ln2] {
        assert_eq!(constant(1_000_000, &mut Fuel::new(1_000_000)), Err(Stop::Budget));
        assert_eq!(constant(1_000_000, &mut Fuel::new(0)), Err(Stop::Budget));
        for bits in [8 * Fuel::MAX_ALLOC + 1, u64::MAX] {
            assert_eq!(constant(bits, &mut Fuel::unlimited()), Err(Stop::TooBig), "{bits} bits");
        }
    }
}
