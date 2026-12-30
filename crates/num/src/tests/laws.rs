//! Laws that hold for all numbers, tried on many. Each failure names the seed that brings it back.
use super::random::Random;
use crate::factor::few_primes;
use crate::{Fuel, Int, Nat};
use core::cmp::Ordering;

const MOST_BITS: u64 = 20_000;

fn whole_numbers(seed: u64) {
    let random = &mut Random::new(seed);
    let fuel = &mut Fuel::unlimited();
    let (a, b) = (random.nat(MOST_BITS), random.nat(MOST_BITS));
    let one = Nat::from_u64(1);

    let sum = a.add(&b);
    assert!(sum == b.add(&a), "seed {seed}: a + b = b + a");
    assert!(sum.checked_sub(&b).as_ref() == Some(&a), "seed {seed}: (a + b) - b = a");
    assert!(a.checked_sub(&sum.add(&one)).is_none(), "seed {seed}: a - (a + b + 1) does not exist");
    assert!(sum.cmp(&a) == if b.is_zero() { Ordering::Equal } else { Ordering::Greater }, "seed {seed}: a + b >= a");

    let product = a.mul(&b, fuel).unwrap();
    assert!(product == b.mul(&a, fuel).unwrap(), "seed {seed}: a * b = b * a");
    if !b.is_zero() {
        assert!(product.div_rem(&b, fuel).unwrap().unwrap() == (a.clone(), Nat::ZERO), "seed {seed}: a * b / b = a");
        let (quotient, rest) = a.div_rem(&b, fuel).unwrap().unwrap();
        assert!(rest < b, "seed {seed}: the remainder is below the divisor");
        assert!(quotient.mul(&b, fuel).unwrap().add(&rest) == a, "seed {seed}: q * b + r = a");
        // The largest remainder there is, one step before the quotient changes.
        let last = product.add(&b).checked_sub(&one).unwrap();
        let expected = (a.clone(), b.checked_sub(&one).unwrap());
        assert!(last.div_rem(&b, fuel).unwrap().unwrap() == expected, "seed {seed}: (a * b + b - 1) / b");
    }

    let common = a.gcd(&b, fuel).unwrap();
    if common.is_zero() {
        assert!(a.is_zero() && b.is_zero(), "seed {seed}: only 0 and 0 have gcd 0");
    } else {
        let (a_part, a_rest) = a.div_rem(&common, fuel).unwrap().unwrap();
        let (b_part, b_rest) = b.div_rem(&common, fuel).unwrap().unwrap();
        assert!(a_rest.is_zero() && b_rest.is_zero(), "seed {seed}: the gcd divides both");
        assert!(a_part.gcd(&b_part, fuel).unwrap() == one, "seed {seed}: nothing in common is left");
    }

    let shift = random.below(200);
    let shifted = a.shl(shift, fuel).unwrap();
    assert!(shifted.shr(shift) == a, "seed {seed}: a << s >> s = a");
    assert!(shifted == a.mul(&one.shl(shift, fuel).unwrap(), fuel).unwrap(), "seed {seed}: a << s = a * 2^s");

    let digits = a.to_decimal(fuel).unwrap();
    assert!(Nat::parse(&digits, fuel).unwrap().as_ref() == Some(&a), "seed {seed}: parse(to_decimal(a)) = a");
}

fn run(part: u64) {
    for seed in part * 25_000..(part + 1) * 25_000 {
        whole_numbers(seed);
    }
}

#[test]
fn whole_numbers_part_one() {
    run(0);
}

#[test]
fn whole_numbers_part_two() {
    run(1);
}

#[test]
fn whole_numbers_part_three() {
    run(2);
}

#[test]
fn whole_numbers_part_four() {
    run(3);
}

#[test]
fn a_square_by_its_own_path_is_the_same_square() {
    let fuel = &mut Fuel::unlimited();
    for seed in 0..5000 {
        let random = &mut Random::new(seed);
        let a = random.nat(6000);
        let copy = a.clone();
        assert!(a.mul(&a, fuel).unwrap() == a.mul(&copy, fuel).unwrap(), "seed {seed}");
    }
}

#[test]
fn the_gcd_is_the_one_euclid_finds() {
    let fuel = &mut Fuel::unlimited();
    for seed in 0..3000 {
        let random = &mut Random::new(seed);
        let common = random.nat(800);
        // Many end in zeros, as long powers of two and ten do.
        let mut number = || {
            let zeros = random.below(3) * random.below(300);
            random.nat(1200).mul(&common, fuel).unwrap().shl(zeros, fuel).unwrap()
        };
        let (mut a, mut b) = (number(), number());
        let found = a.gcd(&b, fuel).unwrap();
        while !b.is_zero() {
            let rest = a.div_rem(&b, fuel).unwrap().unwrap().1;
            (a, b) = (b, rest);
        }
        assert!(found == a, "seed {seed}");
    }
}

/// Powers of small primes are divided by each other in another way from some length on. Rows of limbs know nothing of that.
#[test]
fn the_gcd_of_long_powers_is_the_one_euclid_finds() {
    let fuel = &mut Fuel::unlimited();
    let mut taken_apart = 0;
    for seed in 0..60 {
        let random = &mut Random::new(seed);
        let mut number = || {
            let mut number = Nat::from_u64(1);
            if random.below(2) == 0 {
                number = number.add(&random.nat(30_000));
            }
            while number.bits() < 140_000 {
                let base = [2, 3, 5, 6, 7, 10, 47, 49, 53, 10_007][random.below(10) as usize];
                number = number.mul(&Nat::from_u64(base).pow(random.below(20_000), fuel).unwrap(), fuel).unwrap();
            }
            number
        };
        let (a, b) = (number(), number());
        taken_apart += u32::from(few_primes(&a, fuel).is_ok() || few_primes(&b, fuel).is_ok());
        let found = Int::from(a.clone()).gcd(&b.clone().into(), fuel).unwrap();
        assert!(found == a.gcd(&b, fuel).unwrap().into(), "seed {seed}");
    }
    assert!((20..50).contains(&taken_apart), "{taken_apart}");
}

/// Euclid's method would take the square of the length for the first four, which is thousands of millions.
#[test]
fn the_gcd_of_long_powers_costs_little() {
    let fuel = &mut Fuel::unlimited();
    let power = |base: i64, exponent| Int::from_i64(base).pow(exponent, &mut Fuel::unlimited()).unwrap();
    let factorial = Int::factorial(150_000, fuel).unwrap();
    for (a, b, common, most) in [
        (power(3, 2_000_000), power(7, 1_000_000), Int::ONE, 150),
        (power(7, 1_000_000), power(3, 2_000_000).add(&Int::ONE), Int::ONE, 150),
        (power(3, 2_000_000).add(&Int::ONE), power(7, 1_000_000), Int::ONE, 150),
        (power(6, 1_000_000), power(10, 900_000), power(2, 900_000), 300),
        (power(10, 1_000_000), power(10, 1_000_000).add(&Int::from_i64(2)), Int::from_i64(2), 10),
        (factorial.clone(), factorial.mul(&factorial, fuel).unwrap(), factorial.clone(), 100),
    ] {
        let fuel = &mut Fuel::new(1_000_000 * most);
        assert!(a.gcd(&b, fuel) == Ok(common), "{} and {} bits", a.bits(), b.bits());
    }
}

#[test]
fn a_root_is_the_last_one_that_fits() {
    let fuel = &mut Fuel::unlimited();
    for seed in 0..4000 {
        let random = &mut Random::new(seed);
        let k = 2 + random.below([2, 10, 300][seed as usize % 3]) as u32;
        let mut a = random.nat(4000);
        if random.below(3) == 0 {
            a = random.nat(4000 / u64::from(k) + 1).pow(u64::from(k), fuel).unwrap();
        }
        let (root, exact) = a.root(k, fuel).unwrap().unwrap();
        let power = root.pow(u64::from(k), fuel).unwrap();
        assert!(power <= a, "seed {seed}: root {k} too large");
        assert!(root.add(&Nat::from_u64(1)).pow(u64::from(k), fuel).unwrap() > a, "seed {seed}: root {k} too small");
        assert!(exact == (power == a), "seed {seed}: root {k} exact or not");
    }
}

#[test]
fn a_power_modulo_is_the_power_then_the_modulo() {
    let fuel = &mut Fuel::unlimited();
    for seed in 0..1500 {
        let random = &mut Random::new(seed);
        let (base, exponent, modulus) = (random.nat(150), random.below(800), random.nat(400));
        let direct = base.mod_pow(&Nat::from_u64(exponent), &modulus, fuel).unwrap();
        let long_way = base.pow(exponent, fuel).unwrap().div_rem(&modulus, fuel).unwrap();
        assert!(direct == long_way.map(|(_, rest)| rest), "seed {seed}");
    }
}

#[test]
fn long_exponents_add_up() {
    let fuel = &mut Fuel::unlimited();
    for seed in 0..150 {
        let random = &mut Random::new(seed);
        let (base, x, y) = (random.nat(300), random.nat(1500), random.nat(1500));
        let modulus = random.nat(300).add(&Nat::from_u64(1));
        let together = base.mod_pow(&x.add(&y), &modulus, fuel).unwrap().unwrap();
        let apart = base
            .mod_pow(&x, &modulus, fuel)
            .unwrap()
            .unwrap()
            .mul(&base.mod_pow(&y, &modulus, fuel).unwrap().unwrap(), fuel);
        assert!(together == apart.unwrap().div_rem(&modulus, fuel).unwrap().unwrap().1, "seed {seed}");
    }
}

#[test]
fn whole_numbers_with_signs() {
    let fuel = &mut Fuel::unlimited();
    for seed in 0..30_000 {
        let random = &mut Random::new(seed);
        let most = [70, 140, 1500][seed as usize % 3];
        let (a, b, c) = (random.int(most), random.int(most), random.int(most));
        assert!(a.add(&b).sub(&b) == a, "seed {seed}: (a + b) - b = a");
        assert!(a.sub(&b) == b.sub(&a).neg(), "seed {seed}: a - b = -(b - a)");
        assert!(a.cmp(&b) as i32 == a.sub(&b).signum(), "seed {seed}: order is the sign of the difference");
        let split = a.mul(&c, fuel).unwrap().add(&b.mul(&c, fuel).unwrap());
        assert!(a.add(&b).mul(&c, fuel).unwrap() == split, "seed {seed}: (a + b) * c = a * c + b * c");
        if b.signum() != 0 {
            let (quotient, rest) = a.div_rem(&b, fuel).unwrap().unwrap();
            assert!(quotient.mul(&b, fuel).unwrap().add(&rest) == a, "seed {seed}: q * b + r = a");
            assert!(rest.abs() < b.abs() && rest.signum() * a.signum() >= 0, "seed {seed}: r has the sign of a");
            let (floor, rest) = a.div_rem_floor(&b, fuel).unwrap().unwrap();
            assert!(floor.mul(&b, fuel).unwrap().add(&rest) == a, "seed {seed}: floor * b + r = a");
            assert!(rest.abs() < b.abs() && rest.signum() * b.signum() >= 0, "seed {seed}: r has the sign of b");
            assert!(a.div_floor(&b, fuel).unwrap().unwrap() == floor, "seed {seed}: the same floor");
        }
        let shift = random.below(130);
        let scale = Int::from_i64(2).pow(shift, fuel).unwrap();
        assert!(a.shr(shift) == a.div_floor(&scale, fuel).unwrap().unwrap(), "seed {seed}: a >> s rounds down");
        assert!(a.shl(shift, fuel).unwrap() == a.mul(&scale, fuel).unwrap(), "seed {seed}: a << s = a * 2^s");
        let digits = a.to_decimal(fuel).unwrap();
        assert!(Int::parse(&digits, fuel).unwrap().as_ref() == Some(&a), "seed {seed}: parse(to_decimal(a)) = a");
    }
}

#[test]
fn fractions() {
    let fuel = &mut Fuel::unlimited();
    for seed in 0..20_000 {
        let random = &mut Random::new(seed);
        let most = [40, 200, 700][seed as usize % 3];
        let (a, b, c) = (random.rat(most), random.rat(most), random.rat(most));
        let sum = a.add(&b, fuel).unwrap();
        let product = a.mul(&b, fuel).unwrap();
        for value in [&a, &b, &c, &sum, &product] {
            assert!(value.den().signum() == 1, "seed {seed}: the denominator is positive");
            let common = value.num().gcd(value.den(), fuel).unwrap();
            assert!(common == Int::from_i64(1), "seed {seed}: the fraction is reduced");
        }
        assert!(sum.sub(&b, fuel).unwrap() == a, "seed {seed}: (a + b) - b = a");
        let split = a.mul(&c, fuel).unwrap().add(&b.mul(&c, fuel).unwrap(), fuel).unwrap();
        assert!(sum.mul(&c, fuel).unwrap() == split, "seed {seed}: (a + b) * c = a * c + b * c");
        let back = product.div(&b, fuel).unwrap();
        assert!(back == (!b.is_zero()).then(|| a.clone()), "seed {seed}: a * b / b = a");
        let floor = a.floor(fuel).unwrap();
        let part = a.sub(&floor.into(), fuel).unwrap();
        assert!(part.signum() >= 0 && part.num() < part.den(), "seed {seed}: 0 <= a - floor(a) < 1");
    }
}
