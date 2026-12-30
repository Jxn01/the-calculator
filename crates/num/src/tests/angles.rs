//! Sums of arctangents of fractions.
use super::random::Random;
use super::value::{
    acos, agrees, asin, atan, cos, is_zero, n, not_same, pi, pow, q, same, same_form, sin, sq, sqrt, tan,
};
use crate::{Fuel, Int, Known, Rat, Real, Value};
use core::cmp::Ordering;

#[test]
fn sums_that_make_a_fraction_of_a_turn_are_seen() {
    same_form(atan(q(1, 2)) + atan(q(1, 3)), pi() / n(4));
    same_form(atan(n(1)) + atan(n(2)) + atan(n(3)), pi());
    same_form(n(16) * atan(q(1, 5)) - n(4) * atan(q(1, 239)), pi());
    same_form(n(48) * atan(q(1, 18)) + n(32) * atan(q(1, 57)) - n(20) * atan(q(1, 239)), pi());
    let four = n(44) * atan(q(1, 57)) + n(7) * atan(q(1, 239)) - n(12) * atan(q(1, 682));
    same_form(four + n(24) * atan(q(1, 12943)), pi() / n(4));
    same_form(atan(n(-2)) - atan(n(3)), q(-3, 4) * pi());
}

#[test]
fn one_angle_has_one_form() {
    // Twice an angle beyond an eighth of a turn is beyond a quarter turn, where atan never is.
    same_form(n(2) * atan(q(1, 2)), atan(q(4, 3)));
    same_form(n(2) * atan(n(2)), pi() - atan(q(4, 3)));
    same_form(n(-2) * atan(n(2)), atan(q(4, 3)) - pi());
    same_form(asin(q(3, 5)), n(2) * atan(q(1, 3)));
    same_form(acos(q(4, 5)), asin(q(3, 5)));
    same_form(asin(n(1) / sq(5)), atan(q(1, 2)));
    same_form(asin(q(4, 5)) + asin(q(5, 13)) + asin(q(16, 65)), pi() / n(2));
    // Prime factors of 4 digits, 5 digits, and the same one many times
    same_form(n(2) * atan(q(1, 9001)), atan(q(9001, 40_509_000)));
    same_form(n(2) * atan(q(1, 8200)), atan(q(16_400, 67_239_999)));
    same_form(n(5) * atan(q(1, 2)), pi() + atan(q(-41, 38)));
    for x in [q(1, 2), q(1, 3), q(-7, 11), n(12), q(41, 38), q(-1, 8200), q(1, 9000)] {
        agrees(&atan(x.clone()));
        agrees(&atan(n(1) / x));
    }
}

/// Each of these is what a rule would say that is a little too simple.
#[test]
fn sums_that_only_look_like_it_are_not_taken_for_it() {
    // The tangents are the same.
    not_same(atan(n(2)) + atan(n(3)), pi() / n(-4));
    not_same(n(2) * atan(n(2)), atan(q(-4, 3)));
    // The sines are the same.
    not_same(asin(q(24, 25)), n(4) * atan(q(1, 2)));
    // x + y i and x − y i, x and y exchanged, a factor lost, a neighbour
    not_same(atan(q(1, 2)), n(0) - atan(q(1, 2)));
    not_same(atan(q(1, 2)) + atan(q(-1, 3)), pi() / n(4));
    not_same(asin(q(3, 5)) + asin(q(5, 13)) + asin(q(16, 65)), pi() / n(2));
    not_same(n(3) * atan(q(1, 2)), atan(q(4, 3)));
    not_same(n(16) * atan(q(1, 5)) - n(4) * atan(q(1, 238)), pi());
    not_same(n(16) * atan(q(1, 5)) - n(3) * atan(q(1, 239)), pi());
}

/// 9000² + 1 is a prime, but nobody here can be sure of it, and 9800² + 1 is 9661 · 9941, which nobody here finds.
#[test]
fn without_the_factors_nobody_can_tell() {
    for k in [9000, 9800] {
        let x = atan(q(1, k));
        agrees(&x);
        same_form(x.clone() + atan(n(k)), pi() / n(2));
        assert_eq!(is_zero(&(n(2) * x.clone() - atan(q(2 * k, k * k - 1)))), Known::Unknown);
        not_same(x, atan(q(1, k + 1)));
    }
}

#[test]
fn sines_of_such_sums_are_fractions_and_roots() {
    same_form(tan(n(2) * atan(q(1, 5))), q(5, 12));
    same_form(cos(atan(q(1, 2))), n(2) / sq(5));
    same_form(sin(atan(q(1, 3)) + atan(q(1, 7))), n(1) / sq(5));
    same_form(cos(n(12) * atan(q(1, 2))), q(11753, 15625));
    // atan undoes tan, also where one prime divides very often.
    let fuel = &mut Fuel::unlimited();
    let (mut a, mut b) = (Int::ONE, Int::ZERO);
    for times in 1..=400_u32 {
        let two = |x: &Int| x.add(x);
        (a, b) = (two(&a).sub(&b), two(&b).add(&a));
        if times.is_power_of_two() || times == 400 {
            let x = Value::from(Rat::new(b.clone(), a.clone(), fuel).unwrap().unwrap());
            same_form(tan(atan(x.clone())), x.clone());
            same_form(tan(n(8) * atan(x.clone())), tan(n(8 * i64::from(times)) * atan(q(1, 2))));
        }
    }
}

/// Up to six angles, taken so often each. A product of whole complex numbers knows their sum but for whole half turns, and those are counted
/// with digits that owe nothing to the forms.
fn check(seed: u64) {
    let random = &mut Random::new(seed);
    let fuel = &mut Fuel::unlimited();
    let whole = Int::from_i64;
    let (mut a, mut b) = (Int::ONE, Int::ZERO);
    let (mut sum, mut digits) = (n(0), Real::from_rat(Rat::from(Int::ZERO)));
    let mut last = n(0);
    for _ in 0..1 + random.below(6) {
        let (x, y) = (1 + random.below(40) as i64, 1 + random.below(40) as i64);
        let times = 1 + random.below(5) as i64;
        let y = if random.below(2) == 0 { y } else { -y };
        for _ in 0..times {
            let next = a.mul(&whole(x), fuel).unwrap().sub(&b.mul(&whole(y), fuel).unwrap());
            b = a.mul(&whole(y), fuel).unwrap().add(&b.mul(&whole(x), fuel).unwrap());
            a = next;
        }
        last = atan(q(y, x));
        sum = sum + n(times) * last.clone();
        let angle = Real::from_rat(Rat::new(whole(y), whole(x), fuel).unwrap().unwrap()).atan();
        digits = digits.add(&angle.mul(&Real::from_rat(Rat::from(whole(times)))));
    }
    let one = match Rat::new(b, a, fuel).unwrap() {
        Some(tangent) => atan(tangent.into()),
        None => pi() / n(2),
    };
    let rest = digits.add(&one.real.neg()).mul(&Real::pi().inv());
    let halves = rest.approx(8, fuel).unwrap().add(&whole(128)).shr(8).to_i64().unwrap();
    let one = one + n(halves) * pi();
    assert_eq!(digits.add(&one.real.neg()).sign_within(660, fuel), Ok(None));
    same_form(sum.clone(), one.clone());
    // One more of the last angle is another number, and the digits say on which side.
    let more = sum + last.clone();
    let side = last.sign(fuel).unwrap();
    assert!(side == Known::Yes(Ordering::Less) || side == Known::Yes(Ordering::Greater));
    assert_eq!((more - one).sign(fuel).unwrap(), side);
}

#[test]
fn sums_of_random_angles() {
    for seed in 0..1000 {
        check(seed);
    }
}

#[test]
fn parts_and_powers_of_such_angles() {
    same_form(atan(q(1, 2)) / n(2) + atan(q(1, 3)) / n(2), pi() / n(8));
    not_same(atan(q(1, 2)) / n(2) + atan(q(1, 3)), pi() / n(8));
    not_same(pow(atan(q(1, 2)), n(2)) + atan(q(1, 3)), pi() / n(4));
}

type Function = fn(Value) -> Value;

/// Tangents and sines of simple fractions of a turn whose own cosines are more than one root: there nothing but the bound tells them from what
/// is close to them.
fn simple_angles() -> [(Function, Value, Value); 8] {
    let fifth = || n(2) / sq(5);
    [
        (atan, sq(2) - n(1), pi() / n(8)),
        (|x| n(2) * atan(x), sq(2) - n(1), atan(n(1))),
        (atan, n(1) - sq(2), pi() / n(-8)),
        (atan, n(2) - sq(3), pi() / n(12)),
        (asin, (sq(6) - sq(2)) / n(4), pi() / n(12)),
        (acos, (sq(6) - sq(2)) / n(4), q(5, 12) * pi()),
        (atan, sqrt(n(1) - fifth()), pi() / n(10)),
        (asin, sqrt(n(2) - sq(2)) / n(2), pi() / n(8)),
    ]
}

#[test]
fn an_angle_next_to_a_simple_one_is_not_that() {
    for (index, (angle, x, simple)) in simple_angles().into_iter().enumerate() {
        same(angle(x.clone()), simple.clone());
        for places in [1, 10, 16, 17, 18, 20, 40, 100, 400, 900] {
            for sign in [1, -1] {
                let near = angle(x.clone() * (n(1) + n(sign) * pow(n(10), n(-places))));
                assert_eq!(is_zero(&(near.clone() - simple.clone())), Known::Yes(false), "{index}: {sign} at {places}");
                agrees(&near);
            }
        }
    }
}

#[test]
fn every_fraction_of_a_turn_is_told_from_its_neighbours() {
    for parts in 3..=30 {
        for part in [1, 2, parts / 2 - 1].into_iter().filter(|&part| part > 0 && 2 * part < parts) {
            let angle = q(part, parts) * pi();
            let little = n(1) + pow(n(10), n(-20 - part - parts));
            same(atan(tan(angle.clone())), angle.clone());
            same(asin(sin(angle.clone())), angle.clone());
            not_same(atan(tan(angle.clone()) * little.clone()), angle.clone());
            not_same(asin(sin(angle.clone()) * little), angle);
        }
    }
}

#[test]
fn the_digits_of_an_angle_are_its_own() {
    let angle = atan((sq(2) - n(1)) * (n(1) + pow(n(10), n(-28))));
    assert_eq!(angle.exact(), None);
    let digits = (angle * pow(n(10), n(40))).real.approx(0, &mut Fuel::unlimited()).unwrap();
    // π/8 goes on with 9099378605246 where this has 9452931995840.
    assert_eq!(digits.to_decimal(&mut Fuel::unlimited()).unwrap(), "3926990816987241548078304229452931995840");
}
