use super::random::Random;
use crate::factor::{divide_out, may_be_power};
use crate::{Fuel, Nat, Stop};
use alloc::string::{String, ToString};

fn nat(digits: &str) -> Nat {
    Nat::parse(digits, &mut Fuel::unlimited()).unwrap().unwrap()
}

fn small(value: u64) -> Nat {
    Nat::from_u64(value)
}

fn decimal(value: &Nat) -> String {
    value.to_decimal(&mut Fuel::unlimited()).unwrap()
}

fn power(base: u64, exponent: u64) -> Nat {
    small(base).pow(exponent, &mut Fuel::unlimited()).unwrap()
}

#[test]
fn two_to_the_thousandth() {
    let digits = decimal(&power(2, 1000));
    assert_eq!(digits.len(), 302);
    assert!(digits.starts_with("10715086071862673209"));
}

#[test]
fn factorial_of_a_thousand() {
    let digits = decimal(&Nat::factorial(1000, &mut Fuel::unlimited()).unwrap());
    assert_eq!(digits.len(), 2568);
    assert!(digits.starts_with("40238726007709377354"));
    assert_eq!(digits.len() - digits.trim_end_matches('0').len(), 249);
}

#[test]
fn factorials_multiply_up_one_by_one() {
    let fuel = &mut Fuel::unlimited();
    let mut product = small(1);
    for n in 0..400 {
        if n > 0 {
            product = product.mul(&small(n), fuel).unwrap();
        }
        assert_eq!(Nat::factorial(n, fuel).unwrap(), product, "{n}!");
    }
}

#[test]
fn square_root_around_an_exact_square() {
    let fuel = &mut Fuel::unlimited();
    let square = power(10, 40);
    assert_eq!(square.root(2, fuel), Ok(Some((power(10, 20), true))));
    assert_eq!(square.add(&small(1)).root(2, fuel), Ok(Some((power(10, 20), false))));
    let just_under = square.checked_sub(&small(1)).unwrap();
    assert_eq!(just_under.root(2, fuel), Ok(Some((power(10, 20).checked_sub(&small(1)).unwrap(), false))));
}

#[test]
fn every_root_of_every_small_number() {
    let fuel = &mut Fuel::unlimited();
    for k in 1..=14 {
        let mut root = 0_u64;
        for value in 0..3000_u64 {
            while (root + 1).pow(k) <= value {
                root += 1;
            }
            assert_eq!(
                small(value).root(k, fuel),
                Ok(Some((small(root), root.pow(k) == value))),
                "root {k} of {value}"
            );
        }
    }
}

#[test]
fn roots_around_exact_powers() {
    let fuel = &mut Fuel::unlimited();
    for k in [2, 3, 5, 7, 31, 32, 33, 100, 1000] {
        for base in [2, 3, 10, 0xffff_ffff, 0x1_0000_0000, u64::MAX] {
            for size in [1, 2, 7] {
                let root = power(base, size);
                let exact = root.pow(u64::from(k), fuel).unwrap();
                let below = root.checked_sub(&small(1)).unwrap();
                assert_eq!(exact.root(k, fuel).unwrap().unwrap(), (root.clone(), true), "{base}^{size}, root {k}");
                assert_eq!(
                    exact.add(&small(1)).root(k, fuel).unwrap().unwrap(),
                    (root, false),
                    "{base}^{size}, root {k}, above"
                );
                let under = exact.checked_sub(&small(1)).unwrap().root(k, fuel).unwrap().unwrap();
                assert_eq!(under.0, below, "{base}^{size}, root {k}, below");
                assert_eq!(under.1, below == small(1) && exact == small(2), "{base}^{size}, root {k}, below");
            }
        }
    }
}

#[test]
fn a_root_far_larger_than_the_number_is_one() {
    let fuel = &mut Fuel::unlimited();
    assert_eq!(power(2, 100).root(100, fuel), Ok(Some((small(2), true))));
    assert_eq!(power(2, 100).root(101, fuel), Ok(Some((small(1), false))));
    assert_eq!(power(2, 100).root(u32::MAX, fuel), Ok(Some((small(1), false))));
    assert_eq!(small(1).root(u32::MAX, fuel), Ok(Some((small(1), true))));
    assert_eq!(small(0).root(u32::MAX, fuel), Ok(Some((small(0), true))));
}

#[test]
fn a_tower_modulo_seven() {
    let fuel = &mut Fuel::unlimited();
    assert_eq!(small(9).mod_pow(&power(9, 9), &small(7), fuel), Ok(Some(small(1))));
}

#[test]
fn powers_modulo_everything_small() {
    let fuel = &mut Fuel::unlimited();
    for modulus in 1..12_u64 {
        for base in 0..14_u64 {
            let mut expected = 1 % modulus;
            for exponent in 0..70_u64 {
                let power = small(base).mod_pow(&small(exponent), &small(modulus), fuel);
                assert_eq!(power, Ok(Some(small(expected))), "{base}^{exponent} mod {modulus}");
                expected = expected * base % modulus;
            }
        }
    }
}

#[test]
fn small_numbers_agree_with_the_machine() {
    let fuel = &mut Fuel::unlimited();
    let edges = [0, 1, 2, 3, 9, 10, 0xffff, 0x7fff_ffff, 0x8000_0000, 0xffff_ffff, 0x1_0000_0000, 0x1_0000_0001];
    let edges = edges.into_iter().chain([999_999_999, 1_000_000_000, 1 << 63, (1 << 63) - 1, u64::MAX - 1, u64::MAX]);
    for a in edges.clone() {
        assert_eq!(small(a).to_u64(), Some(a));
        assert_eq!(small(a).bits(), u64::from(64 - a.leading_zeros()));
        assert_eq!(small(a).is_zero(), a == 0);
        assert_eq!(small(a).is_even(), a % 2 == 0);
        assert_eq!(small(a).trailing_zeros(), (a != 0).then(|| u64::from(a.trailing_zeros())));
        assert_eq!(decimal(&small(a)), a.to_string());
        assert_eq!(nat(&a.to_string()), small(a));
        for b in edges.clone() {
            let wide = |value: u128| {
                small((value >> 64) as u64).shl(64, &mut Fuel::unlimited()).unwrap().add(&small(value as u64))
            };
            assert_eq!(small(a).cmp(&small(b)), a.cmp(&b));
            assert_eq!(small(a).add(&small(b)), wide(u128::from(a) + u128::from(b)));
            assert_eq!(small(a).checked_sub(&small(b)), a.checked_sub(b).map(small));
            assert_eq!(small(a).mul(&small(b), fuel), Ok(wide(u128::from(a) * u128::from(b))));
            if b > 0 {
                assert_eq!(small(a).div_rem(&small(b), fuel), Ok(Some((small(a / b), small(a % b)))));
            }
        }
    }
}

#[test]
fn nothing_past_sixty_four_bits_fits_a_machine_word() {
    assert_eq!(power(2, 64).to_u64(), None);
    assert_eq!(power(2, 64).checked_sub(&small(1)).unwrap().to_u64(), Some(u64::MAX));
}

#[test]
fn shifts_by_whole_limbs_and_by_parts_of_them() {
    let value = nat("123456789012345678901234567890");
    for bits in [0, 1, 31, 32, 33, 63, 64, 65, 200] {
        let scaled = value.mul(&power(2, bits), &mut Fuel::unlimited()).unwrap();
        assert_eq!(scaled.shr(bits), value, ">> {bits}");
        assert_eq!(value.shl(bits, &mut Fuel::unlimited()), Ok(scaled), "<< {bits}");
    }
    assert_eq!(value.shr(96), small(1));
    assert_eq!(value.shr(97), small(0));
    assert_eq!(value.shr(u64::MAX), small(0));
}

#[test]
fn reads_digits_and_nothing_else() {
    let fuel = &mut Fuel::unlimited();
    for text in ["", " ", "+1", "-1", "1 ", " 1", "1_000", "1.0", "0x10", "1e3", "\u{ff11}", "12345678901234567890a"] {
        assert_eq!(Nat::parse(text, fuel), Ok(None), "{text:?}");
    }
    assert_eq!(nat("000"), small(0));
    assert_eq!(nat("000000000000000000000000000000000000012"), small(12));
    assert_eq!(decimal(&small(0)), "0");
}

#[test]
fn decimal_keeps_the_zeros_inside() {
    for zeros in 0..60 {
        let text = "1".to_string() + &"0".repeat(zeros) + "7";
        assert_eq!(decimal(&nat(&text)), text);
        assert_eq!(nat(&text), power(10, zeros as u64 + 1).add(&small(7)));
    }
}

#[test]
fn powers_of_nothing_and_of_one() {
    let fuel = &mut Fuel::unlimited();
    assert_eq!(power(0, 0), small(1));
    assert_eq!(power(7, 0), small(1));
    assert_eq!(small(0).pow(u64::MAX, fuel), Ok(small(0)));
    assert_eq!(small(1).pow(u64::MAX, fuel), Ok(small(1)));
    assert_eq!(small(12).pow(5, fuel), Ok(small(248_832)));
}

#[test]
fn where_mathematics_has_no_answer_there_is_none() {
    let fuel = &mut Fuel::unlimited();
    let value = power(3, 100);
    assert_eq!(value.div_rem(&small(0), fuel), Ok(None));
    assert_eq!(small(0).div_rem(&small(0), fuel), Ok(None));
    assert_eq!(small(3).mod_pow(&small(100), &small(0), fuel), Ok(None));
    assert_eq!(small(3).mod_pow(&power(2, 64), &small(0), fuel), Ok(None));
    assert_eq!(value.root(0, fuel), Ok(None));
    assert_eq!(small(1).root(0, fuel), Ok(None));
}

#[test]
fn the_gcd_with_zero_is_the_other_number() {
    let fuel = &mut Fuel::unlimited();
    let value = power(3, 100);
    assert_eq!(value.gcd(&small(0), fuel), Ok(value.clone()));
    assert_eq!(small(0).gcd(&value, fuel), Ok(value));
    assert_eq!(small(0).gcd(&small(0), fuel), Ok(small(0)));
}

#[test]
fn a_shift_out_of_memory_is_too_big() {
    let fuel = &mut Fuel::unlimited();
    assert_eq!(small(1).shl(u64::MAX, fuel), Err(Stop::TooBig));
    assert_eq!(small(1).shl(8 * Fuel::MAX_ALLOC, fuel), Err(Stop::TooBig));
    assert_eq!(small(0).shl(u64::MAX, fuel), Ok(small(0)));
}

/// What is said not to be a power never is one, and nearly all others are found out: of 15 primes each one lets about one in k through.
#[test]
fn remainders_tell_most_numbers_from_powers() {
    let (random, fuel) = (&mut Random::new(1), &mut Fuel::unlimited());
    for (k, primes) in [(2, 15), (3, 6), (5, 3), (7, 2), (11, 1), (13, 1)] {
        let most = 10_000_u32.div_ceil(u32::pow(k, primes)) * 2 + 10;
        let mut taken_for_powers = 0;
        for round in 0..10_000 {
            let n = if round < 3000 { Nat::from_u64(round) } else { random.nat(400) };
            let power = n.pow(k.into(), fuel).unwrap();
            assert!(may_be_power(&power, k, fuel).unwrap(), "{n:?}^{k}");
            let other = power.add(&Nat::from_u64(1 + random.below(1 << 40)));
            taken_for_powers += u32::from(may_be_power(&other, k, fuel).unwrap());
        }
        assert!(taken_for_powers <= most, "{taken_for_powers} instead of {most} for {k}");
    }
}

/// Beside each power stands another number of the same length with the same last digits, and one with something else in it.
#[test]
fn a_number_is_divided_out_as_often_as_it_is_there() {
    let (random, fuel) = (&mut Random::new(2), &mut Fuel::unlimited());
    for by in [3, 5, 7, 10_007, 4_294_967_311] {
        let by = Nat::from_u64(by);
        for _ in 0..200 {
            let times = 1 + random.below(300);
            let power = by.pow(times, fuel).unwrap();
            assert_eq!(divide_out(power.clone(), &by, fuel), Ok((Nat::from_u64(1), times)));
            for n in [
                power.add(&Nat::from_u64(1 + random.below(1000)).shl(64, fuel).unwrap()),
                power.mul(&Nat::from_u64(2 + random.below(1000)), fuel).unwrap(),
            ] {
                let (left, times) = divide_out(n.clone(), &by, fuel).unwrap();
                assert_eq!(left.mul(&by.pow(times, fuel).unwrap(), fuel).unwrap(), n);
                assert!(!left.div_rem(&by, fuel).unwrap().unwrap().1.is_zero(), "{by:?} is left in {left:?}");
            }
        }
    }
}
