//! Roots and logarithms of powers and of products that have been multiplied out.
use super::random::Random;
use super::value::{agrees, atan, cos, exp, ln, n, not_same, pi, pow, q, root, same, same_form, sin, sq, sqrt};
use crate::{Fuel, Outcome, Rat, Value};

fn e() -> Value {
    exp(n(1))
}

fn sums() -> [(&'static str, Value); 8] {
    [
        ("1 + π", n(1) + pi()),
        ("1 − e, below zero", n(1) - e()),
        ("4 − π", n(4) - pi()),
        ("3 − π, below zero", n(3) - pi()),
        ("π + e + 1", pi() + e() + n(1)),
        ("e − π ln 2 √3, below zero", e() - pi() * ln(n(2)) * sq(3)),
        ("√π − ln 3", sqrt(pi()) - ln(n(3))),
        ("1/π + 1/3 − ln 2, below zero", n(1) / pi() + q(1, 3) - ln(n(2))),
    ]
}

fn size(x: Value) -> Value {
    if x.sign(&mut Fuel::unlimited()).unwrap() == crate::Known::Yes(core::cmp::Ordering::Less) { n(0) - x } else { x }
}

#[test]
fn a_logarithm_of_a_power_is_a_multiple() {
    for (name, x) in sums() {
        for times in [2, 3, 4, 5, 6] {
            let power = pow(x.clone(), n(times));
            let power = if times % 2 == 0 { power } else { size(power) };
            let (left, right) = (ln(power), n(times) * ln(size(x.clone())));
            assert_eq!(left.canon, right.canon, "{name}, {times}");
            agrees(&left);
        }
    }
    same_form(ln(pow(pi() * pi() + pi(), n(2))), n(2) * ln(pi()) + n(2) * ln(pi() + n(1)));
}

#[test]
fn a_root_of_a_power_opens() {
    for (name, x) in sums() {
        for (times, exponent) in [
            (2, q(1, 2)),
            (4, q(1, 2)),
            (3, q(1, 3)),
            (2, q(1, 3)),
            (4, q(1, 6)),
            (6, q(5, 4)),
            (3, q(-1, 6)),
            (5, q(-2, 5)),
        ] {
            let power = pow(x.clone(), n(times));
            let power = if times % 2 == 0 { power } else { size(power) };
            let (left, right) = (pow(power, exponent.clone()), pow(size(x.clone()), n(times) * exponent.clone()));
            assert_eq!(left.canon, right.canon, "{name}, {times}, {:?}", exponent.canon);
            agrees(&left);
        }
    }
    same_form(sqrt(pow(n(4) - pi(), n(4))), pow(n(4) - pi(), n(2)));
    same_form(root(3, pow(n(1) + pi(), n(3))), n(1) + pi());
    same_form(root(3, pow(n(1) - e(), n(3))), n(1) - e());
    same_form(root(3, pow(n(1) - e(), n(2))), pow(e() - n(1), q(2, 3)));
    same_form(root(3, n(3) + n(2) * sq(2)), pow(n(1) + sq(2), q(2, 3)));
    // Here twice the product of the two is the highest term.
    let sum = root(4, n(3)) + sq(3);
    same_form(sqrt(sum.clone() * sum.clone()), sum);
}

#[test]
fn a_common_factor_above_zero_comes_out() {
    same_form(ln(pi() * pi() + pi()), ln(pi()) + ln(pi() + n(1)));
    same_form(sqrt(pi() * pi() + pi()), sqrt(pi()) * sqrt(pi() + n(1)));
    same_form(ln(n(1) + n(1) / pi()), ln(pi() + n(1)) - ln(pi()));
    same_form(ln(exp(n(2)) + e()), n(1) + ln(e() + n(1)));
    same_form(ln(e() + exp(n(-1))), ln(exp(n(2)) + n(1)) - n(1));
    same_form(ln((e() + n(1)) / e()), ln(e() + n(1)) - n(1));
    same_form(ln(exp(pi()) + exp(n(2) * pi()) * pi()), pi() + ln(n(1) + exp(pi()) * pi()));
    same_form(root(3, ln(n(2)) * pi() + ln(n(2)) * e()), root(3, ln(n(2))) * root(3, pi() + e()));
    same_form(ln(sq(2) * pi() + sq(2)), ln(n(2)) / n(2) + ln(pi() + n(1)));
    same_form(n(1) / (pi() * pi() + pi()), n(1) / pi() / (pi() + n(1)));
    same_form(n(1) / (n(1) + n(1) / pi()), pi() / (pi() + n(1)));
    let x = || pi() * sq(2) * cos(pi() / n(7));
    same_form(ln(x() * pi() + x()), ln(x()) + ln(pi() + n(1)));
    for x in [ln(pi() * pi() + pi()), sqrt(n(3) * pi() + pi() * e()), ln(e() + exp(n(-1))), n(1) / (e() + exp(n(3)))] {
        agrees(&x);
    }
}

/// A power that is written as a denominator and one that was multiplied out before.
#[test]
fn denominators_are_the_same_multiplied_out_or_not() {
    for (name, x) in sums() {
        for times in [2, 3, 4] {
            let (left, right) = (n(1) / pow(x.clone(), n(times)), pow(x.clone(), n(-times)));
            assert_eq!(left.canon, right.canon, "{name}, {times}");
            agrees(&left);
        }
    }
    same_form(sin((n(1) + pi()) / (n(1) + n(2) * pi() + pi() * pi())), sin(n(1) / (n(1) + pi())));
}

/// A piece below zero has no logarithm and no root, so it stays with the rest, which is below zero as well.
#[test]
fn a_common_factor_below_zero_stays() {
    for x in [sin(n(4)), ln(q(1, 2) * (n(1) + e() / n(5))), cos(n(2)), atan(n(2) - pi())] {
        let product = x.clone() * n(3) - x.clone() * pi();
        for y in [ln(product.clone()), sqrt(product.clone()), root(3, product.clone()), n(1) / product] {
            agrees(&y);
        }
    }
}

/// Powers of sums with long factors are not multiplied out, so nobody should look for their roots either.
#[test]
fn no_root_is_looked_for_in_a_sum_with_a_long_factor() {
    let power = pow(n(3), n(1_999_910));
    let limbs = 1_999_910 * 158 / 100 / 32;
    for sum in [power.clone() * (sq(2) + sq(3)) + pi(), power.clone() * (sq(2) + sq(3) + sq(5) + sq(7) + sq(11)) + pi()]
    {
        for (name, work) in [("division", 0), ("root", 1)] {
            let fuel = &mut Fuel::new(1 << 40);
            let result = if work == 0 { n(1).div(&sum, fuel) } else { sum.root(&n(2), fuel) };
            assert!(matches!(result, Ok(Outcome::Val(_))));
            let units = ((1_u64 << 40) - fuel.left()) / limbs;
            assert!(units < 200, "{name}: {units} units for each limb");
        }
    }
}

#[test]
fn what_is_nearly_a_power_is_none() {
    let little = pow(n(10), n(-50));
    for change in [little.clone(), little.clone() * pi(), little.clone() * pi() * pi(), n(0) - little] {
        let square = n(1) + n(2) * pi() + pi() * pi() + change.clone();
        not_same(ln(square.clone()), n(2) * ln(n(1) + pi()));
        not_same(sqrt(square.clone()), n(1) + pi());
        agrees(&ln(square));
        not_same(root(3, pow(n(1) + pi(), n(3)) + change.clone()), n(1) + pi());
        not_same(ln(pi() * pi() + pi() + change), ln(pi()) + ln(pi() + n(1)));
    }
    for x in [n(1) + pi() + pi() * pi(), n(1) + pi() * pi(), n(1) - n(2) * pi() - pi() * pi() + n(100)] {
        agrees(&ln(x.clone()));
        agrees(&sqrt(x));
    }
    // Twice the product of the outer roots is there, but one of the outer terms is below zero.
    for x in [
        pi() * pi() + n(2) * pi() - n(1),
        n(1) + n(2) * pi() - pi() * pi() + n(10),
        pi() * pi() + n(2) * pi() * e() - exp(n(2)),
    ] {
        agrees(&sqrt(x.clone()));
        agrees(&ln(x));
    }
    // The next term of a root would have ln(π + 1) in its denominator.
    let x = pow(ln(pi() + n(1)), n(2)) + atan(q(1, 2)) + atan(q(1, 3)) + n(1);
    agrees(&sqrt(x.clone()));
    agrees(&ln(x));
    // The square of 1 − e is above zero, and still 1 − e has no logarithm.
    assert!(matches!((n(1) - e()).ln(&mut Fuel::unlimited()), Ok(Outcome::NotReal)));
    same(ln(pow(n(1) - e(), n(2))), n(2) * ln(e() - n(1)));
    not_same(sqrt(pow(n(3) - pi(), n(2))), n(3) - pi());
}

/// Sums of pieces of every kind and sign, their powers and products, some of them a little off.
fn random_powers_and_products(seed: u64) {
    let random = &mut Random::new(seed);
    let one = || n(1);
    let pieces = [
        one(),
        one(),
        pi(),
        pi(),
        pi() * pi(),
        one() / pi(),
        e(),
        exp(n(2)),
        exp(n(-1)),
        exp(pi()),
        ln(n(2)),
        ln(n(3)),
        sq(2),
        sq(3),
        root(3, n(5)),
        sin(n(4)),
        cos(n(2)),
        sin(sq(2)),
        atan(q(1, 2)),
        ln(pi() + n(1)),
        ln(q(1, 2) + pi() / n(20)),
        cos(pi() / n(7)),
        sqrt(pi()),
        one() / (pi() + n(1)),
    ];
    let mut opened = 0;
    for _ in 0..250 {
        let mut piece = || pieces[random.below(pieces.len() as u64) as usize].clone() * n(random.below(7) as i64 - 3);
        let sum = piece() + piece() + piece();
        let (factor, other) = (piece(), piece() + piece());
        if sum.as_rat().is_some() || factor.as_rat().is_some_and(Rat::is_zero) {
            continue;
        }
        let times = 2 + random.below(4) as i64;
        let mut product = pow(sum.clone(), n(times));
        match random.below(4) {
            0 => product = product * factor,
            1 => product = product * factor.clone() * factor,
            2 => product = product + factor / n(1_000_000_007),
            _ => {}
        }
        let product = size(product);
        for x in [
            ln(product.clone()),
            pow(product.clone(), q(1, 2)),
            pow(product.clone(), q(-2, 3)),
            pow(product.clone(), q(1, times)),
            one() / product.clone(),
        ] {
            opened += u32::from(x.canon.sum_terms().len() > 1);
            agrees(&x);
        }
        agrees(&(product.clone() / sum.clone()));
        agrees(&((product * other.clone() + other) / sum));
    }
    assert!(opened > 150, "{opened}");
}

#[test]
fn powers_and_products_agree_with_the_digits_1() {
    random_powers_and_products(1);
}

#[test]
fn powers_and_products_agree_with_the_digits_2() {
    random_powers_and_products(2);
}
