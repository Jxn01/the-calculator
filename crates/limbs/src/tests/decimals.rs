//! Decimal digits by halves against digits one chunk at a time.
use super::{Random, row};
use crate::Fuel;
use crate::limb::{Limb, mul_limb, sub, trim};
use crate::mul::mul;
use crate::radix::{from_decimal, to_decimal, to_decimal_plain};
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

/// The value, one digit after the other.
fn parse_plain(digits: &str) -> Vec<Limb> {
    let mut value = Vec::with_capacity(digits.len() / 9 + 1);
    for digit in digits.bytes() {
        let above = mul_limb(&mut value, 10, Limb::from(digit - b'0'));
        if above > 0 {
            value.push(above);
        }
    }
    value
}

fn compare(value: &[Limb], name: core::fmt::Arguments) {
    let digits = to_decimal(value, &mut Fuel::unlimited()).unwrap();
    assert!(digits == to_decimal_plain(value), "{name}: digits");
    assert!(from_decimal(digits.as_bytes(), &mut Fuel::unlimited()).unwrap() == value, "{name}: value");
}

/// `10^digits`.
fn power_of_ten(digits: usize) -> Vec<Limb> {
    let mut power = vec![1];
    for _ in 0..digits {
        let above = mul_limb(&mut power, 10, 0);
        power.push(above);
        trim(&mut power);
    }
    power
}

fn around_the_thresholds(part: u64) {
    for seed in part * 2500..(part + 1) * 2500 {
        let random = &mut Random::new(seed);
        let limbs = 1 + random.below(150) as usize;
        let mut value = row(random, limbs);
        trim(&mut value);
        compare(&value, format_args!("seed {seed}: {limbs} limbs"));
    }
}

#[test]
fn around_the_thresholds_part_one() {
    around_the_thresholds(0);
}

#[test]
fn around_the_thresholds_part_two() {
    around_the_thresholds(1);
}

#[test]
fn around_the_thresholds_part_three() {
    around_the_thresholds(2);
}

#[test]
fn around_the_thresholds_part_four() {
    around_the_thresholds(3);
}

/// Long rows of nines and zeros are where a fraction that is a little too large or too small would show.
#[test]
fn nines_and_zeros() {
    for digits in (1..1500).step_by(7).chain([2303, 2304, 2305, 4607, 4608, 4609, 9216, 20_000, 36_863]) {
        let power = power_of_ten(digits);
        let expected: String = core::iter::once('1').chain(core::iter::repeat_n('0', digits)).collect();
        assert!(to_decimal(&power, &mut Fuel::unlimited()).unwrap() == expected, "10^{digits}");
        assert!(from_decimal(expected.as_bytes(), &mut Fuel::unlimited()).unwrap() == power, "10^{digits}");
        let nines: String = core::iter::repeat_n('9', digits).collect();
        assert!(to_decimal(&sub(&power, &[1]), &mut Fuel::unlimited()).unwrap() == nines, "10^{digits} - 1");
        assert!(
            from_decimal(nines.as_bytes(), &mut Fuel::unlimited()).unwrap() == sub(&power, &[1]),
            "10^{digits} - 1"
        );
    }
}

/// Nines and zeros in blocks, between other digits: every place where a number is halved meets some of them.
#[test]
fn blocks_of_nines_and_zeros() {
    let random = &mut Random::new(6);
    for round in 0..300 {
        let mut digits = String::from("7");
        while digits.len() < 200 + 20 * round {
            let length = 1 + random.below(400) as usize;
            match random.below(3) {
                0 => digits.extend(core::iter::repeat_n('9', length)),
                1 => digits.extend(core::iter::repeat_n('0', length)),
                _ => digits.extend((0..length / 9).map(|_| char::from(b'0' + random.below(10) as u8))),
            }
        }
        let value = from_decimal(digits.as_bytes(), &mut Fuel::unlimited()).unwrap();
        assert!(value == parse_plain(&digits), "round {round}: value");
        assert!(to_decimal(&value, &mut Fuel::unlimited()).unwrap() == digits, "round {round}: digits");
    }
}

#[test]
fn long_ones() {
    let random = &mut Random::new(7);
    for limbs in [1000, 1023, 1024, 1025, 3000, 6000] {
        let mut value = row(random, limbs);
        trim(&mut value);
        compare(&value, format_args!("{limbs} limbs"));
        compare(&vec![Limb::MAX; limbs], format_args!("{limbs} limbs of ones"));
        let square = mul(&value, &value, &mut Fuel::unlimited()).unwrap();
        compare(&square, format_args!("{limbs} limbs squared"));
    }
}

#[test]
fn zeros_in_front_do_not_count() {
    for zeros in [0, 1, 8, 9, 10, 300, 5000] {
        let digits: String = core::iter::repeat_n('0', zeros).chain("12345678901234567890".chars()).collect();
        let value = from_decimal(digits.as_bytes(), &mut Fuel::unlimited()).unwrap();
        assert_eq!(to_decimal(&value, &mut Fuel::unlimited()).unwrap(), "12345678901234567890");
    }
}
