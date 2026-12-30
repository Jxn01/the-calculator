use super::random::Random;
use crate::{Fuel, Int, Nat};
use alloc::string::ToString;
use core::hash::{BuildHasher, BuildHasherDefault};
use std::hash::DefaultHasher;

fn int(value: i128) -> Int {
    Int::parse(&value.to_string(), &mut Fuel::unlimited()).unwrap().unwrap()
}

#[test]
fn division_rounds_down() {
    let fuel = &mut Fuel::unlimited();
    assert_eq!(int(-7).div_floor(&int(2), fuel), Ok(Some(int(-4))));
    assert_eq!(int(7).div_floor(&int(-2), fuel), Ok(Some(int(-4))));
    assert_eq!(int(-7).div_floor(&int(-2), fuel), Ok(Some(int(3))));
    assert_eq!(int(-6).div_floor(&int(2), fuel), Ok(Some(int(-3))));
    assert_eq!(int(-7).div_rem_floor(&int(3), fuel), Ok(Some((int(-3), int(2)))));
    assert_eq!(int(-7).div_rem(&int(3), fuel), Ok(Some((int(-2), int(-1)))));
}

/// Values where a machine word ends, a limb ends, or a sign turns.
fn edges() -> impl Iterator<Item = i128> + Clone {
    let around = |center: i128| (-2..=2).map(move |step| center + step);
    let sizes = [0, 1 << 31, 1 << 32, 1 << 62, 1 << 63, 1 << 64, 3 << 63].into_iter();
    sizes.flat_map(move |size| around(size).chain(around(-size)))
}

#[test]
fn around_the_machine_word_it_agrees_with_wider_arithmetic() {
    let fuel = &mut Fuel::unlimited();
    let hasher = BuildHasherDefault::<DefaultHasher>::default();
    for a in edges() {
        let x = int(a);
        assert_eq!(x.to_decimal(fuel).unwrap(), a.to_string());
        assert_eq!(x.to_i64(), i64::try_from(a).ok());
        assert_eq!(x.signum(), a.signum() as i32);
        assert_eq!(x.bits(), u64::from(128 - a.unsigned_abs().leading_zeros()));
        assert_eq!(x.is_zero(), a == 0);
        assert_eq!(x.is_even(), a % 2 == 0);
        assert_eq!(x.trailing_zeros(), (a != 0).then(|| u64::from(a.trailing_zeros())));
        assert_eq!(x.neg(), int(-a));
        assert_eq!(x.abs(), int(a.abs()));
        assert_eq!(Int::from(x.magnitude()), int(a.abs()));
        for shift in [0, 1, 31, 32, 63, 64, 100] {
            assert_eq!(x.shr(shift), int(a >> shift), "{a} >> {shift}");
        }
        for b in edges() {
            let y = int(b);
            assert_eq!(x == y, a == b);
            assert_eq!(x.cmp(&y), a.cmp(&b), "{a} against {b}");
            assert_eq!(x.add(&y), int(a + b), "{a} + {b}");
            assert_eq!(x.sub(&y), int(a - b), "{a} - {b}");
            // Equal values reached by different ways must also hash alike.
            assert_eq!(hasher.hash_one(x.add(&y).sub(&y)), hasher.hash_one(&x), "{a} + {b} - {b}");
            if let Some(product) = a.checked_mul(b) {
                assert_eq!(x.mul(&y, fuel), Ok(int(product)), "{a} * {b}");
            }
            if b != 0 {
                assert_eq!(x.div_rem(&y, fuel), Ok(Some((int(a / b), int(a % b)))), "{a} / {b}");
                let floor = (a.div_euclid(b) - i128::from(b < 0 && a.rem_euclid(b) != 0), a - b * a.div_euclid(b));
                let floor = if b < 0 && a.rem_euclid(b) != 0 { (floor.0, floor.1 + b) } else { floor };
                assert_eq!(x.div_rem_floor(&y, fuel), Ok(Some((int(floor.0), int(floor.1)))), "{a} / {b} rounded down");
            }
        }
    }
}

#[test]
fn powers_and_roots_keep_the_sign() {
    let fuel = &mut Fuel::unlimited();
    assert_eq!(int(-2).pow(63, fuel), Ok(int(i128::from(i64::MIN))));
    assert_eq!(int(-2).pow(64, fuel), Ok(int(1 << 64)));
    assert_eq!(int(0).pow(0, fuel), Ok(int(1)));
    assert_eq!(int(-8).root(3, fuel), Ok(Some((int(-2), true))));
    assert_eq!(int(-9).root(3, fuel), Ok(Some((int(-3), false))));
    assert_eq!(int(9).root(3, fuel), Ok(Some((int(2), false))));
    assert_eq!(int(-4).root(2, fuel), Ok(None));
    assert_eq!(int(-4).root(0, fuel), Ok(None));
    assert_eq!(int(4).root(0, fuel), Ok(None));
}

#[test]
fn a_negative_base_modulo_is_never_negative() {
    let fuel = &mut Fuel::unlimited();
    for base in -9..9_i64 {
        for exponent in 0..9_u32 {
            for modulus in 1..9_i64 {
                let expected = base.pow(exponent).rem_euclid(modulus) as u64;
                let (exponent, modulus) = (Nat::from_u64(exponent.into()), Nat::from_u64(modulus as u64));
                assert_eq!(Int::from_i64(base).mod_pow(&exponent, &modulus, fuel), Ok(Some(Nat::from_u64(expected))));
            }
        }
    }
}

#[test]
fn the_gcd_has_no_sign() {
    let fuel = &mut Fuel::unlimited();
    let lowest = Int::from_i64(i64::MIN);
    assert_eq!(int(-12).gcd(&int(18), fuel), Ok(int(6)));
    assert_eq!(int(0).gcd(&int(-5), fuel), Ok(int(5)));
    assert_eq!(int(0).gcd(&int(0), fuel), Ok(int(0)));
    assert_eq!(lowest.gcd(&lowest, fuel), Ok(int(1 << 63)));
    assert_eq!(lowest.gcd(&int(0), fuel), Ok(int(1 << 63)));
    assert_eq!(int(3 << 70).gcd(&int(-9), fuel), Ok(int(3)));
}

#[test]
fn reads_one_leading_minus() {
    let fuel = &mut Fuel::unlimited();
    for text in ["", "-", "--1", "+1", "- 1", "1-"] {
        assert_eq!(Int::parse(text, fuel), Ok(None), "{text:?}");
    }
    assert_eq!(Int::parse("-0", fuel), Ok(Some(Int::from_i64(0))));
    assert_eq!(Int::factorial(5, fuel), Ok(int(120)));
}

#[test]
fn nothing_can_be_divided_by_zero() {
    let fuel = &mut Fuel::unlimited();
    for value in [int(-7), int(0), int(i128::from(i64::MIN)), int(-(1 << 80))] {
        assert_eq!(value.div_rem(&int(0), fuel), Ok(None));
        assert_eq!(value.div_rem_floor(&int(0), fuel), Ok(None));
        assert_eq!(value.div_floor(&int(0), fuel), Ok(None));
        assert_eq!(value.mod_pow(&Nat::from_u64(3), &Nat::ZERO, fuel), Ok(None));
    }
}

#[test]
fn shifting_down_to_the_nearest() {
    let fuel = &mut Fuel::unlimited();
    let cases =
        [(5, 1, 3), (-5, 1, -2), (6, 2, 2), (-6, 2, -1), (7, 2, 2), (-7, 2, -2), (9, 0, 9), (1, 70, 0), (-1, 70, 0)];
    for (value, bits, nearest) in cases {
        assert_eq!(Int::from_i64(value).shr_nearest(bits), Int::from_i64(nearest), "{value} >> {bits}");
        let large = Int::from_i64(value).shl(90, fuel).unwrap();
        assert_eq!(large.shr_nearest(bits + 90), Int::from_i64(nearest), "{value} << 90 >> {bits} + 90");
    }
    assert_eq!(Int::from_i64(-9).shr_nearest(u64::MAX), Int::ZERO);
}

/// Without a sign the two ways of rounding agree, and with one this one gives the opposite.
#[test]
fn shifting_with_halves_away_from_zero() {
    let fuel = &mut Fuel::unlimited();
    for (value, bits, nearest) in [(-5, 1, -3), (-6, 2, -2), (-7, 2, -2), (-9, 0, -9), (-1, 1, -1), (-1, 70, 0)] {
        assert_eq!(Int::from_i64(value).shr_rounded(bits), Int::from_i64(nearest), "{value} >> {bits}");
        let large = Int::from_i64(value).shl(90, fuel).unwrap();
        assert_eq!(large.shr_rounded(bits + 90), Int::from_i64(nearest), "{value} << 90 >> {bits} + 90");
    }
    let check = |x: &Int, bits| {
        let nearest = x.shr_nearest(bits);
        assert_eq!(x.shr_rounded(bits), nearest, "{x:?} >> {bits}");
        assert_eq!(x.neg().shr_rounded(bits), nearest.neg(), "-{x:?} >> {bits}");
    };
    for length in 0..130 {
        let power = Int::ONE.shl(length, fuel).unwrap();
        for x in [power.sub(&Int::ONE), power.clone(), power.add(&Int::ONE)] {
            for bits in (0..135).chain([u64::MAX]) {
                check(&x, bits);
            }
        }
    }
    for seed in 0..2000 {
        let random = &mut Random::new(seed);
        let x = random.int(500).abs();
        check(&x, random.below(x.bits() + 3));
    }
}

/// The lengths are from GMP.
#[test]
fn how_long_a_power_and_a_factorial_would_be() {
    let fuel = &mut Fuel::unlimited();
    for (base, exponent, bits) in [
        ("3", 1, 2),
        ("3", 2, 4),
        ("3", 100, 159),
        ("3", 111202, 176252),
        ("3", 2093000, 3317327),
        ("3", 20750000, 32887972),
        ("7", 1000003, 2807364),
        ("0", 0, 1),
        ("0", 5, 0),
        ("2", 1, 2),
        ("2", 5000000, 5000001),
        ("10", 1, 4),
        ("10", 1000000, 3321929),
        ("99991", 65537, 1088538),
        ("4294967295", 1, 32),
        ("4294967295", 100000, 3200000),
        ("18446744073709551629", 30000, 1920001),
        ("-3", 2093000, 3317327),
    ] {
        let said = Int::parse(base, fuel).unwrap().unwrap().bits_of_power(exponent, fuel).unwrap();
        assert!(said == bits || said == bits + 1, "{base}^{exponent}: {said}, not {bits}");
    }
    for (n, bits) in [
        (0, 1),
        (1, 1),
        (2, 2),
        (3, 3),
        (4, 5),
        (5, 7),
        (10, 22),
        (100, 525),
        (12345, 149987),
        (205022, 3321926),
        (205023, 3321943),
        (250000, 4122229),
        (1000000, 18488885),
        (10000000, 218108030),
    ] {
        let said = Int::bits_of_factorial(n);
        assert!((bits..=bits + 2).contains(&said), "{n}!: {said}, not {bits}");
    }
    for (base, exponent) in [(1, u64::MAX), (0, 7), (-1, 5)] {
        assert_eq!(int(base).bits_of_power(exponent, fuel), Ok(int(base).bits()));
    }
    assert_eq!(int(3).bits_of_power(0, fuel), Ok(1));
    assert_eq!(int(3).bits_of_power(u64::MAX, fuel), Ok(u64::MAX));
    assert_eq!(Int::bits_of_factorial(u64::MAX), u64::MAX);
}
