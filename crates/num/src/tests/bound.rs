//! Algebraic numbers are settled for good: zeros that no rule finds, and numbers that are only nearly zero.
use super::value::{abs, cos, n, pi, pow, q, root, sq, sqrt};
use crate::{Fuel, Int, Known, Sign, Value};
use alloc::vec::Vec;
use core::cmp::Ordering;

fn power_of_ten(exponent: i64) -> Value {
    pow(n(10), n(exponent))
}

/// Differences that are zero although their forms are not.
pub fn hidden_zeros() -> Vec<(&'static str, Value)> {
    let third = |x: Value| root(3, x);
    let twice = |x: Value| n(2) * x;
    let (a, b) = (n(1) + sq(2), n(1) + sq(3));
    let (minus, plus) = (sqrt(n(34) - twice(sq(17))), sqrt(n(34) + twice(sq(17))));
    let long = sqrt(n(17) + n(3) * sq(17) - minus.clone() - twice(plus));
    [
        ("three cosines", cos(pi() / n(7)) - cos(twice(pi()) / n(7)) + cos(n(3) * pi() / n(7)) - q(1, 2)),
        ("the golden ratio", third(n(2) + sq(5)) + third(n(2) - sq(5)) - n(1)),
        ("a cube root of a cube root", third(third(n(2)) - n(1)) - third(q(1, 9)) + third(q(2, 9)) - third(q(4, 9))),
        ("a root of cube roots", n(3) * sqrt(third(n(5)) - third(n(4))) - third(n(2)) - third(n(20)) + third(n(25))),
        ("a product of roots", sqrt(a.clone()) * sqrt(b.clone()) - sqrt(a * b)),
        ("the regular polygon with 17 sides", n(16) * cos(twice(pi()) / n(17)) + n(1) - sq(17) - minus - twice(long)),
        ("a cosine as roots", twice(cos(pi() / n(8))) - sqrt(n(2) + sq(2))),
        ("a large factor", sqrt(n(10_007 * 10_009)) * sqrt(n(10_009 * 10_037)) - n(10_009) * sqrt(n(10_007 * 10_037))),
    ]
    .into()
}

#[test]
fn hidden_zeros_are_found() {
    for (name, x) in hidden_zeros() {
        assert!(!x.canon.is_zero(), "{name}: the form knows it already");
        assert_eq!(x.is_zero(&mut Fuel::new(100_000_000)), Ok(Known::Yes(true)), "{name}");
    }
}

#[test]
fn near_misses_are_told_from_zero() {
    let nested = sq(2) + sq(3) - sqrt(n(5) + n(2) * sq(6)) + power_of_ten(-50);
    assert_eq!(nested.sign(&mut Fuel::unlimited()), Ok(Known::Yes(Ordering::Greater)));
    for (name, x) in hidden_zeros() {
        for exponent in [-20, -50, -400] {
            for (change, sign) in
                [(power_of_ten(exponent), Ordering::Greater), (n(0) - power_of_ten(exponent), Ordering::Less)]
            {
                let near = x.clone() + change;
                assert_eq!(near.sign(&mut Fuel::unlimited()), Ok(Known::Yes(sign)), "{name}, 10^{exponent}");
            }
        }
    }
}

/// The digits of the bound of a number that is not zero, after a look at whether the number keeps to it.
#[track_caller]
fn kept_bound(x: &Value) -> i64 {
    let bits = x.canon.separation(&mut Fuel::unlimited()).unwrap().unwrap() as i64;
    let distance = abs(x.clone()).real.add(&pow(n(2), n(-bits)).real.neg());
    let sign = distance.sign_within(bits + 100, &mut Fuel::unlimited()).unwrap();
    assert_ne!(sign, Some(Sign::Negative), "smaller than 2^-{bits}");
    bits
}

/// The nearer to zero, the longer the numbers under the roots, and nobody knows how many primes they have.
#[test]
fn nothing_that_is_made_of_fractions_and_roots_is_too_small_for_a_sign() {
    for exponent in [1000, 1001, 1100, 2000, 5000, 20_000] {
        let tiny = || power_of_ten(-exponent);
        let numbers = [
            ("√(1 − t) − 1", sqrt(n(1) - tiny()) - n(1), Ordering::Less),
            ("√(4 + t) − 2", sqrt(n(4) + tiny()) - n(2), Ordering::Greater),
            ("∛(8 − t) − 2", root(3, n(8) - tiny()) - n(2), Ordering::Less),
            ("√2 − √(2 − t)", sq(2) - sqrt(n(2) - tiny()), Ordering::Greater),
            ("√2 + √3 − √(5 + 2√6 + t)", sq(2) + sq(3) - sqrt(n(5) + n(2) * sq(6) + tiny()), Ordering::Less),
            ("√15 − √(15 − t) + t²", sq(15) - sqrt(n(15) - tiny()) + tiny() * tiny(), Ordering::Greater),
        ];
        for (name, x, sign) in numbers {
            let fuel = &mut Fuel::new(4_000_000_000);
            assert_eq!(x.sign(fuel), Ok(Known::Yes(sign)), "{name} for t = 10^−{exponent}");
        }
    }
}

/// The field counts the products of roots that there are, and not every root in them.
#[test]
fn a_product_of_roots_counts_once() {
    let small = sq(2 * 3 * 5 * 7 * 11 * 13) - n(173);
    for exponent in [1, 9, 60] {
        let bits = kept_bound(&pow(small.clone(), n(exponent)));
        // It is about 0.29, and the other one with its norm about 346.
        assert!(bits <= 9 * exponent + 4, "{exponent}: {bits}");
    }
    // As many products as roots, or more: here it is better to count the roots.
    let bound = |x: Value| kept_bound(&x);
    assert_eq!(bound(sq(2) + sq(3) + sq(6)), 8);
    // The same product twice, and 1 over it.
    let (up, down) = (sq(30), n(1) / sq(30));
    assert!(bound(sqrt(n(6) + up.clone()) - down.clone() - up) <= 60);
    assert!(bound(root(3, n(30)) - root(3, n(900)) / n(30) - down) > 0);
}

/// For the small number `a − b√2` with whole `a` and `b` the bound says just what the size of `a + b√2` allows.
#[test]
fn the_bound_is_kept_and_not_wasted() {
    for exponent in (1..20).chain([200, 2000]) {
        let small = pow(sq(2) - n(1), n(exponent));
        let bits = kept_bound(&small);
        let highest = small.real.msb(-10_000, &mut Fuel::unlimited()).unwrap().unwrap();
        assert!(highest <= 3 - bits, "{exponent}: {bits} digits for a number of size 2^{highest}");
    }
}

/// A factorial counts as the whole number that it is, at its full length.
#[test]
fn numbers_with_long_factorials_keep_the_bound() {
    let f = || Value::long_factorial(&Int::from_i64(65_537), &mut Fuel::unlimited()).unwrap();
    for x in [
        n(1) / (f() + n(1)),
        sqrt(f() + n(1)) - sqrt(f()),
        n(2) - sqrt(n(4) - n(1) / f()),
        root(3, f() + n(1)) - root(3, f()),
        root(3, f() / n(7)) - sqrt(f()) - n(1),
        n(1) / sqrt(f()) - n(1) / sqrt(f() + n(1)),
    ] {
        kept_bound(&x);
    }
}

/// What is left of a root of `n!` after its whole part is below 1, and no whole number is: the bound has to count the root.
#[test]
fn a_root_of_a_long_factorial_counts_for_the_degree() {
    let fuel = &mut Fuel::unlimited();
    for index in [2, 3, 7] {
        let x = root(index, Value::long_factorial(&Int::from_i64(65_537), fuel).unwrap());
        let whole = x.real.approx(0, fuel).unwrap();
        let bits = kept_bound(&(x - Value::from(whole)));
        // The conjugates are no longer than the root.
        assert!(bits > 900_000 * (index - 1) / index, "{index}: {bits}");
    }
}

/// More levels are not followed, which is said in the description of the replies.
#[test]
fn eight_roots_inside_one_another_have_a_bound() {
    let mut nested = sq(2);
    for (inside, prime) in [3, 5, 7, 11, 13, 17, 19, 23].into_iter().enumerate() {
        let bound = nested.canon.separation(&mut Fuel::unlimited()).unwrap();
        assert!(bound.is_some(), "{} roots", inside + 1);
        nested = sqrt(n(prime) + nested);
    }
    assert_eq!(nested.canon.separation(&mut Fuel::unlimited()), Ok(None));
}

/// Numbers whose conjugates are cosines, roots or both, and small powers of them. Each kind has to count for the degree, or the bound is
/// too high.
#[test]
fn small_numbers_of_every_kind_keep_the_bound() {
    let turn = |top: i64, bottom: i64| n(2) * cos(n(top) * pi() / n(bottom));
    let kinds = [
        turn(2, 7) - n(1),
        turn(4, 9),
        turn(5, 11) + turn(1, 33) - n(2),
        sq(3) - turn(1, 7),
        root(3, n(3)) - root(3, n(2)),
        sqrt(n(3) + sq(2)) - n(2),
        sqrt(n(2) + turn(1, 7)) - n(2),
        n(1) / (n(3) + root(3, n(2))) - q(1, 4),
        // About −2.5 · 10^−10 and 7.5 · 10^−8: roots of one number with different indices.
        n(508) * root(3, n(2)) + n(193) * root(3, n(4)) - n(479) * sq(2) - n(269),
        // About 3.2 · 10^−12: angles with different denominators.
        n(173) + n(73) * turn(1, 7) + n(135) * turn(2, 7) + n(28) * turn(1, 9) - n(343) * turn(2, 9),
        n(39) - n(11) * root(4, n(2)) + n(3) * root(3, n(2)) - n(21) * sq(2),
    ];
    for x in kinds {
        for exponent in [1, 9, 60] {
            kept_bound(&pow(x.clone(), n(exponent)));
        }
    }
}

/// The bounds follow from the table by hand. A number that comes near its bound is hard to find for most rows, so a size that is too small
/// would hide behind the others.
#[test]
fn sizes_follow_the_table() {
    let angle = || cos(n(3) * pi() / n(7));
    let sum = || n(1) + sq(2) + sq(3);
    let mixed = || n(1) + n(1) / sum();
    let cases = [
        ("a denominator", q(1, 12), 3.585),
        ("a cosine", angle(), 3.0),
        ("a root of a cosine", sqrt(angle()), 6.0),
        ("1 over a cosine", n(1) / angle(), 3.0),
        ("cosines of two fields", cos(pi() / n(7)) + cos(pi() / n(9)), 35.0),
        ("a root and a denominator", root(3, n(25)) / n(5), 5.418),
        ("a common denominator", sq(2) / n(3) + q(1, 2), 5.128),
        ("two roots", sq(2) + sq(3), 4.961),
        ("two roots of one number", sq(2) + root(3, n(2)), 7.095),
        ("a root in a root", sqrt(n(1) + sq(2)), 1.907),
        ("a power in a denominator", pow(sum(), n(-3)), 6.155),
        ("a root of a denominator", n(1) / sqrt(sum()), 1.026),
        ("a root of a sum with a denominator", sqrt(mixed()), 17.505),
        ("1 over that", n(1) / sqrt(mixed()), 16.57),
    ];
    for (name, x, exact) in cases {
        let bits = x.canon.separation(&mut Fuel::unlimited()).unwrap().unwrap() as f64;
        // The logarithm of a sum is taken a little too large, never too small.
        assert!((exact..=f64::ceil(1.1 * exact)).contains(&bits), "{name}: {bits}, not {exact}");
    }
}

#[test]
fn a_sum_of_sizes_is_never_too_small() {
    let digit = f64::from(1 << 16);
    for base in [0, 5, 1 << 20] {
        for difference in (0..200_000).step_by(37).chain((15 << 16)..(18 << 16)) {
            let sum = crate::bound::log2_of_sum(base + difference, base) - base - difference;
            let exact = (-(difference as f64) / digit).exp2().ln_1p() / 2f64.ln() * digit;
            assert!((exact..=exact + 5000.0).contains(&(sum as f64)), "{difference}: {sum}, not {exact}");
        }
    }
}

/// Exponents so large that a size leaves the range of its type.
#[test]
fn a_bound_never_shrinks_because_numbers_grow() {
    let fraction = Value::from(Int::from_i64(1 << 50)) / Value::from(Int::from_i64((1 << 50) + 1));
    let x = pow(n(1) + sq(2), n(0) - fraction);
    let bits = x.canon.separation(&mut Fuel::unlimited()).unwrap().unwrap();
    assert!(bits >= 2, "a number near 0.41 with a bound of 2^-{bits}");
}

#[test]
fn only_algebraic_numbers_have_a_bound() {
    let bound = |x: Value| x.canon.separation(&mut Fuel::unlimited()).unwrap();
    assert_eq!(bound(q(-3, 1024)), Some(11));
    assert_eq!(bound(n(0)), Some(0));
    assert!(bound(cos(pi() / n(7))).is_some());
    for x in [pi(), sq(2) * pi(), cos(n(1)), sqrt(n(1) + pi()), pow(n(2), sq(2)), abs(pi())] {
        assert_eq!(bound(x), None);
    }
}

/// A bound that asks for too many digits settles nothing, and that is said.
#[test]
fn a_bound_out_of_reach_is_no_answer() {
    let sum = (2..30).fold(n(0), |sum, k| sum + root(k, n(k)));
    let product = sqrt(n(1) + sum.clone()) * sqrt(n(2) + sum.clone()) - sqrt((n(1) + sum.clone()) * (n(2) + sum));
    // Zero is found without the bound, but not what is this close to it.
    assert_eq!(product.is_zero(&mut Fuel::unlimited()), Ok(Known::Yes(true)));
    let product = product + pow(n(10), n(-2000));
    let bits = product.canon.separation(&mut Fuel::unlimited()).unwrap().unwrap();
    assert!(bits > 1 << 40, "{bits}");
    assert_eq!(product.is_zero(&mut Fuel::unlimited()), Ok(Known::Unknown));
    let large = Value::from(Int::from_i64(3).pow(5000, &mut Fuel::unlimited()).unwrap());
    assert!(large.canon.separation(&mut Fuel::unlimited()).unwrap().is_some());
}
