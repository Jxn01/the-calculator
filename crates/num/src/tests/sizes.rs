//! Numbers far smaller than any fixed number of digits shows. Their form tells the sign, or how deep to look for it.
use super::bound::hidden_zeros;
use super::value::{
    asin, atan, cos, e_to, exp, fact, hidden_zero, is_zero, ln, n, name, pi, pow, q, same_form, sin, sinh, sq, sqrt,
    tanh, unseen,
};
use crate::{Fuel, Int, Known, Outcome, Stop, Value};
use core::cmp::Ordering;

/// Enough for any of these; a sign that needs all digits down to the number would take more.
const ENOUGH: u64 = 20_000_000;

#[track_caller]
fn above_zero(x: Value) {
    assert_eq!(x.sign(&mut Fuel::new(ENOUGH)), Ok(Known::Yes(Ordering::Greater)), "{:?}", x.canon);
    assert_eq!(x.neg().sign(&mut Fuel::new(ENOUGH)), Ok(Known::Yes(Ordering::Less)), "{:?}", x.canon);
}

#[track_caller]
fn unknown(x: Value) {
    assert_eq!(x.sign(&mut Fuel::unlimited()), Ok(Known::Unknown), "{:?}", x.canon);
}

fn tiny() -> Value {
    e_to(-3000)
}

#[test]
fn factors_with_a_sign_give_the_product_one() {
    for exponent in [-1000, -3000, -10_000, -1_000_000, i64::MIN] {
        above_zero(e_to(exponent));
    }
    above_zero(tiny() * sq(2) * pi() / n(7));
    above_zero(pi() / fact(n(500)));
    above_zero(tiny() * cos(n(1)));
    above_zero(tiny() * (n(0) - cos(n(4))));
    above_zero(tiny() * ln(pi() / n(4)) * ln(pi() / n(5)));
    above_zero(tiny() * atan(pi() - n(3)));
    above_zero(tiny() * asin(n(3) - pi()) * (pi() - n(4)));
    above_zero(tiny() / (n(4) - pi()));
    above_zero(tiny() / pow(pi() - n(4), n(2)));
    above_zero(tiny() / pow(pi() - n(4), n(3)) * (pi() - n(4)));
    above_zero(sqrt(tiny() * sq(2)));
    // Sums that are below zero themselves, though their first term is not. The high power is too long to be multiplied out.
    above_zero(tiny() / (pi() - n(3)));
    above_zero(tiny() * pow(n(3) - pi(), n(100_000)));
    above_zero(tiny() * pow(n(3) - pi(), n(-2)));
    above_zero(tiny() * pow(pi() - n(3), n(-3)));
}

#[test]
fn sums_of_one_sign_have_that_sign() {
    above_zero(tiny() + e_to(-4000));
    above_zero(tiny() / pi() + tiny() * sq(2) - tiny() * cos(n(4)));
}

#[test]
fn sums_of_both_signs_are_looked_at_below_their_largest_term() {
    above_zero(tiny() - e_to(-3001));
    above_zero(tiny() - n(2) * e_to(-3001));
    above_zero(n(3) * e_to(-3001) - tiny());
    above_zero(e_to(-1_000_000) - n(2) * e_to(-1_000_001));
    above_zero(e_to(-1_000_000_000_000) - n(2) * e_to(-1_000_000_000_001));
    above_zero(tiny() - tiny() * q(355, 113) / pi() + tiny() / n(1_000_000));
    above_zero(tiny() * (n(1) + hidden_zero()));
}

#[test]
fn functions_of_tiny_numbers_have_the_sign_of_their_argument() {
    let little = || pow(n(10), n(-1200));
    for x in [tiny(), little(), tiny() - e_to(-3001)] {
        above_zero(sin(x.clone()));
        above_zero(atan(x.clone()));
        above_zero(asin(x.clone()));
        above_zero(n(0) - sin(pi() + x));
    }
    for x in [tiny(), tiny() - e_to(-3001)] {
        above_zero(ln(n(1) + x.clone()));
        above_zero(n(0) - ln(n(1) - x));
    }
    above_zero(n(1) / sin(little()));
}

/// Cosines of numbers like 10^−600 are not 1, and powers of e only for the exponent 0.
#[test]
fn what_comes_close_to_one_is_on_its_own_side_of_it() {
    let little = || pow(n(10), n(-1200));
    let half = || pi() / n(2);
    for x in [little(), little().neg(), sq(2) * little(), little() * (sq(3) - sq(2))] {
        above_zero(n(1) - cos(x.clone()));
        above_zero(n(1) + cos(pi() + x.clone()));
        above_zero(n(1) - sin(half() + x.clone()));
        above_zero(n(1) + sin(x.clone() - half()));
        above_zero(pow(sin(x.clone()), n(2)));
        above_zero(n(3) - n(2) * cos(x.clone()) - sin(half() + x));
    }
    above_zero(n(1) - cos(pi() * little()));
    above_zero(n(1) - sin(half() - pi() * little()));
    for x in [little(), pi() * little(), tiny(), tiny() - e_to(-3001)] {
        above_zero(exp(x.clone()) - n(1));
        above_zero(q(2, 3) - q(2, 3) * exp(x.neg()));
        above_zero(sinh(x.clone()));
        above_zero(exp(sq(2)) - exp(sq(2) - x));
    }
}

/// The factors in front count as much as the exponents, whichever of the two is further from 1.
#[test]
fn powers_beside_factors_close_to_one_have_a_sign() {
    let little = |exponent| pow(n(10), n(exponent));
    for x in [
        n(1) + little(-1100) - exp(little(-1200)),
        exp(little(-1200)) - n(1) - little(-1300),
        exp(sq(2) - little(-1200)) - exp(sq(2)) * (n(1) - little(-1100)),
        exp(sq(2)) * (n(1) - little(-1300)) - exp(sq(2) - little(-1200)),
        // 2 · 10^6000 times this is nearly 1.
        exp(little(-3000)) - n(1) - little(-3000),
        n(1) + little(-1100) - pow(n(2), little(-1200)),
        // The two exponents have next to nothing in common.
        n(1) - pow(n(1) - little(-1100), little(-1200)) * pow(n(1) + little(-1200), little(-1201)),
        pow(n(1) - little(-1100), little(-1900)) * pow(n(1) + little(-1200), little(-1200)) - n(1),
        pow(n(2), little(-1200)) - n(1) - little(-1300),
        pow(q(18, 5), little(-1200)) * exp(little(-1300)) - n(1),
        cos(little(-700)) - cos(little(-600)),
        (n(1) + little(-1100)) * cos(little(-600)) - n(1),
        pi() - pi() * pow(q(1, 2), little(-3000)),
        n(1) - pow(q(18, 5), little(-1200)) * exp(n(0) - little(-1100)),
        sq(2) * pow(q(2, 3), n(0) - little(-1200)) - sq(2),
    ] {
        // This takes logarithms of numbers with more than a thousand digits.
        assert_eq!(x.sign(&mut Fuel::new(100 * ENOUGH)), Ok(Known::Yes(Ordering::Greater)), "{:?}", x.canon);
        assert_eq!(x.neg().sign(&mut Fuel::new(100 * ENOUGH)), Ok(Known::Yes(Ordering::Less)), "{:?}", x.canon);
    }
}

/// Close to 1, but on the other side, or perhaps not beside it at all.
#[test]
fn what_may_be_one_or_beyond_is_not_taken_for_less() {
    // A quarter turn, and nobody here can tell.
    let quarter = n(2) * atan(sq(2) / n(2)) + atan(sq(2) / n(4));
    for x in [
        n(1) - (n(1) + exp(n(-12000))) * cos(unseen()),
        n(1) - cos(pow(hidden_zero(), n(2))),
        n(1) - exp(pow(hidden_zero(), n(2))),
        // These cosines are 1: of zero, and of a whole turn.
        n(1) - cos(hidden_zero() * sq(2)),
        n(1) - cos(n(16) * pow(quarter, n(3)) / pow(pi(), n(2))),
    ] {
        unknown(x);
    }
    // The bound of an algebraic number shows that this is the cosine of zero.
    let zero = cos(pi() / n(7)) - cos(n(2) * pi() / n(7)) + cos(n(3) * pi() / n(7)) - q(1, 2);
    assert_eq!((n(1) - cos(zero)).sign(&mut Fuel::unlimited()), Ok(Known::Yes(Ordering::Equal)));
}

#[test]
fn what_needs_a_sign_works_for_tiny_numbers() {
    same_form(n(1) / tiny(), e_to(3000));
    same_form(n(1) / e_to(-2400), e_to(2400));
    same_form(ln(e_to(-2400)), n(-2400));
    same_form(ln(n(2) * tiny()), ln(n(2)) - n(3000));
    same_form(n(1) / (pi() / fact(n(500))), fact(n(500)) / pi());
    same_form(sqrt(pow(tiny() - e_to(-3001), n(2))), tiny() - e_to(-3001));
    assert!(matches!(tiny().neg().ln(&mut Fuel::unlimited()), Ok(Outcome::NotReal)));
}

#[test]
fn a_hyperbolic_tangent_never_reaches_one() {
    let half = |x: Value| x / n(2);
    for x in [n(30), sq(2) * n(100_000), pow(n(10), n(13)), e_to(100), pow(n(3), n(1_000_000_000))] {
        let fuel = &mut Fuel::new(ENOUGH);
        for (y, sign) in [(tanh(x.clone()), Ordering::Less), (n(0) - tanh(n(0) - x.clone()), Ordering::Less)] {
            assert_eq!((y - n(1)).sign(fuel), Ok(Known::Yes(sign)), "{:?}", x.canon);
        }
        assert_eq!((tanh(x.clone()) + tanh(n(0) - x)).is_zero(fuel), Ok(Known::Yes(true)));
    }
    same_form(tanh(ln(n(2))), q(3, 5));
    same_form(tanh(n(0) - ln(n(2))), q(-3, 5));
    // The size of what is missing: 2 ÷ (e^2x + 1).
    let missing = n(1) - tanh(n(100_000_000));
    assert_eq!(missing.real.msb(i64::MIN, &mut Fuel::new(ENOUGH)), Ok(Some(-288_539_008)));
    // The digits near zero are as they were.
    let x = half(q(1, 1000));
    let by_definition = (exp(x.clone()) - exp(n(0) - x.clone())) / (exp(x.clone()) + exp(n(0) - x.clone()));
    assert_eq!((tanh(x) - by_definition).is_zero(&mut Fuel::new(ENOUGH)), Ok(Known::Yes(true)));
}

/// It is above zero, and that is all there is to know about it.
#[test]
fn a_number_just_above_zero() {
    let x = Value::almost_zero();
    let fuel = &mut Fuel::new(ENOUGH);
    above_zero(x.clone());
    above_zero(e_to(-1000) - x.clone());
    above_zero(pi() / n(2) - (pi() / n(2) - x.clone()));
    assert_eq!(x.real.approx(1 << 30, fuel), Ok(Int::ZERO));
    assert_eq!(x.real.msb(i64::MIN, fuel), Err(Stop::TooBig));
    assert_eq!((x.clone() - x.clone()).is_zero(fuel), Ok(Known::Yes(true)));
    // Two of them need not be the same, and a power of e may be smaller.
    unknown(x.clone() - Value::almost_zero());
    unknown(x - exp(n(0) - pow(n(10), n(30))));
    assert!(fuel.left() > ENOUGH / 2);
}

/// What is left when the rest has cancelled is worked out by itself.
#[test]
fn what_cancels_in_the_form_costs_no_digits() {
    let tiny = || pow(n(3), n(-100_000_000));
    for (x, place) in [
        (n(1) - (n(1) - tiny()), -158_496_251),
        (pi() / n(2) - atan(n(1) / tiny()), -158_496_251),
        (sq(2) + tiny() - sq(2), -158_496_251),
    ] {
        assert_eq!(x.real.msb(i64::MIN, &mut Fuel::new(ENOUGH)), Ok(Some(place)), "{:?}", x.canon);
    }
}

/// Nothing here says that a number is zero, and a factor that may be zero says nothing.
#[test]
fn a_tiny_factor_does_not_hide_that_nobody_can_tell() {
    unknown(tiny() * hidden_zero());
    unknown(tiny() * pow(hidden_zero(), n(2)));
    // Too long to be multiplied out: an even power is still not above zero when its base is zero.
    unknown(tiny() * pow(hidden_zero(), n(100_000)));
    unknown(pow(hidden_zero(), n(100_001)));
    unknown(tiny() * ln(n(1) + n(4) * hidden_zero()));
    unknown(sin(sq(2) * hidden_zero()) * tiny());
    unknown(tiny() - tiny() * (n(1) + hidden_zero()));
    unknown(unseen());
    let nothing = n(1).div(&(tiny() * hidden_zero()), &mut Fuel::unlimited());
    assert!(matches!(nothing, Ok(Outcome::CantTell)));
    let ones = pow(sin(n(1)), n(2)) + pow(cos(n(1)), n(2));
    assert_eq!(is_zero(&(tiny() * (ones - n(1)))), Known::Yes(true));
}

#[test]
fn a_size_beyond_all_reach_is_not_needed_for_a_sign() {
    let beyond = exp(n(0) - pow(n(10), n(30)));
    above_zero(beyond.clone());
    above_zero(beyond.clone() * sq(2) + beyond);
}

/// 35 digits of π and one more in the last place: beyond half a turn the sine is below zero although the angle is above it.
#[test]
fn next_to_other_zeros_a_sine_goes_its_own_way() {
    let above_pi = (n(314_159_265_358_979_323) * pow(n(10), n(17)) + n(84_626_433_832_795_029)) / pow(n(10), n(34));
    above_zero(n(0) - sin(above_pi.clone()));
    above_zero(sin(n(0) - above_pi.clone()));
    above_zero(n(0) - tiny() * sin(above_pi.clone()));
    above_zero(tiny() * sin(n(0) - above_pi.clone()));
    above_zero(n(0) - cos(above_pi.clone() / n(2)));
    above_zero(n(0) - tiny() * cos(above_pi / n(2)));
    // As far below −π, and its first term is above zero.
    let c = (n(929_250_928_094_465_836) * pow(n(10), n(17)) + n(75_163_841_160_788_373)) / pow(n(10), n(34));
    let below_minus_pi = n(10) - c * sq(2);
    above_zero(sin(below_minus_pi.clone()));
    above_zero(tiny() * sin(below_minus_pi));
}

/// Here digits prove that a factor is zero, and so the product is not above it.
#[test]
fn a_factor_that_is_zero_gives_no_sign() {
    for (name, zero) in hidden_zeros() {
        let x = tiny() * ln(n(1) + zero);
        assert_ne!(x.sign(&mut Fuel::unlimited()), Ok(Known::Yes(Ordering::Greater)), "{name}");
        assert_ne!(x.sign(&mut Fuel::unlimited()), Ok(Known::Yes(Ordering::Less)), "{name}");
    }
}

/// `e^x − 1` is a fraction here, and on the same side of 0 as `x`. No digit can be seen of `x` itself.
#[test]
fn a_sum_of_logarithms_is_judged_by_what_they_are_of() {
    let fuel = &mut Fuel::new(ENOUGH);
    let far = pow(n(10), n(1100));
    let third = |k| q(1, 3) * ln(far.clone() + n(k));
    for x in [third(3) - third(1), ln(far.clone() + n(1)) - n(1100) * ln(n(10)), ln(n(1) + sqrt(n(2)) / far.clone())] {
        above_zero(x);
    }
    let (p, r) = (10_007, 10_009);
    let zero = ln(n(p * r)) - ln(n(p)) - ln(n(r));
    assert_eq!(zero.sign(fuel), Ok(Known::Yes(Ordering::Equal)));
    assert_eq!(name(&n(-2).pow(&(zero + n(1)), fuel).unwrap()), "Val");
}

/// The logarithm of a factorial is of a size that anyone can see, though no digit of the factorial can be had. Without it one would be asked
/// whether `n! > 1`, and for that whether `ln n! > 0`, and so on for ever.
#[test]
fn a_factorial_is_compared_by_its_logarithm() {
    let long =
        Value::long_factorial(&pow(n(2), n(70)).as_rat().unwrap().to_int().unwrap().clone(), &mut Fuel::new(ENOUGH));
    let long = long.unwrap();
    above_zero(long.clone() - n(2));
    above_zero(n(1) / (long.clone() - n(1)));
    above_zero(long.clone() / (long.clone() - n(2)) - n(1));
    above_zero(ln(long) - n(1));
}

/// The search for the size of a term ends long before the budget does.
#[test]
fn a_size_that_is_hard_to_find_is_given_up() {
    let deep = |exponent| ln(n(1) + e_to(exponent));
    let fuel = &mut Fuel::new(1 << 28);
    assert_eq!((deep(-1_000_000) * unseen() - deep(-1_000_001)).visible_sign(fuel), Ok(Known::Unknown));
    assert!(fuel.left() > 1 << 27);
    above_zero(deep(-1_000_000) - deep(-1_000_001));
}

/// A digit of the unknown number at the depth of the tiny one would never be reached.
#[test]
fn a_tiny_number_does_not_send_the_others_into_the_deep() {
    let far = || e_to(-1_000_000_000_000);
    let hidden: Value = hidden_zero().real.into();
    for x in [
        hidden_zero() + far(),
        hidden + far(),
        ln(n(1) + n(4) * hidden_zero()) + far(),
        ln(n(1) + far()) * hidden_zero() + far(),
        ln(n(1) + unseen()) - far(),
    ] {
        assert_eq!(x.sign(&mut Fuel::new(ENOUGH * 4)), Ok(Known::Unknown), "{:?}", x.canon);
    }
}

/// More terms than this are no help in finding out anything, and every step goes through all of them.
#[test]
fn a_sum_of_more_than_256_terms_is_only_a_number() {
    let sum = |terms: i64| (1..=terms).fold(n(0), |sum, k| sum + pow(pi(), n(k)));
    assert_eq!(sum(256).canon, sum(256).canon);
    assert_ne!(sum(257).canon, sum(257).canon);
}
