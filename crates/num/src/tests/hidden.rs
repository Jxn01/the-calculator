//! Numbers that are simpler than the way they were entered, and others that only look so.
use super::value::{
    agrees, cos, exp, hidden_zero, ln, n, not_same, pi, pow, q, root, same, same_form, sin, sq, sqrt, val,
};
use crate::{Fuel, Int, Known, Outcome, Rat, Stop, Value};
use alloc::format;
use alloc::vec::Vec;
use core::cmp::Ordering;

fn e() -> Value {
    exp(n(1))
}

fn log(base: i64, x: Value) -> Value {
    ln(x) / ln(n(base))
}

/// Numbers whose text would be cut off after some digits if nobody saw what they are.
#[test]
fn a_common_factor_cancels_against_a_denominator() {
    same_form(pow(n(10), log(10, n(7))), n(7));
    same_form(pow(n(6), log(6, n(5))), n(5));
    same_form(pow(n(12), log(12, q(5, 7)) * n(3)), q(125, 343));
    same_form(sin((pi() * pi() + pi()) / (pi() + n(1))), n(0));
    same_form((exp(n(2)) + e()) / (e() + n(1)), e());
    same_form((exp(n(1)) + exp(n(-1))) / (exp(n(2)) + n(1)), exp(n(-1)));
    same_form((ln(n(2)) * pi() + ln(n(2)) * ln(n(3))) / (pi() + ln(n(3))), ln(n(2)));
    same_form(sq(2) * (pi() * sq(3) + sq(5)) / (pi() * sq(3) + sq(5)), sq(2));
}

#[test]
fn powers_of_a_sum_cancel_against_each_other() {
    let quotient = |x: &Value, up: i64, down: i64| pow(x.clone(), n(up)) * pow(x.clone(), n(-down));
    for x in [n(1) - e(), n(1) + pi(), pi() - ln(n(2)) * sq(3), pi() + e() + sq(2), n(1) + pi() * pi() - e()] {
        for (up, down) in [(1, 1), (2, 1), (2, 2), (3, 2), (2, 3), (3, 3), (4, 3), (4, 4)] {
            same_form(quotient(&x, up, down), pow(x.clone(), n(up - down)));
        }
    }
    // √(1 + π) twice is a sum, so a power can divide where the sum itself does not seem to.
    for x in [pi() + sqrt(n(1) + pi()), e() + sqrt(n(1) + e()), ln(n(2)) + sqrt(n(1) + e())] {
        for (up, down) in [(2, 2), (3, 2), (3, 3), (4, 2), (4, 4)] {
            same_form(quotient(&x, up, down), pow(x.clone(), n(up - down)));
        }
        same(quotient(&x, 4, 3), x);
    }
    // Products of sines and cosines become sums, so other powers are seen only when the denominators are cleared.
    for x in [n(1) + cos(n(1)), n(2) + sin(n(1)) + cos(sq(2))] {
        for (up, down) in [(1, 1), (2, 2), (3, 3), (2, 3)] {
            same_form(quotient(&x, up, down), pow(x.clone(), n(up - down)));
        }
        same(quotient(&x, 3, 2), x.clone());
    }
    // The same with one kind of such pieces alone.
    for (x, times) in [(n(1) + sq(2) + sq(3), 3), (cos(n(2) * pi() / n(7)) + e(), 2), (sin(n(2)) + e(), 2)] {
        same_form(quotient(&x, times, times), n(1));
    }
    same_form(ln(pow(n(1) - e(), n(2)) * pow(n(1) - e(), n(-2))), n(0));
    same_form((n(1) + pi()) / root(2, n(1) + pi()), root(2, n(1) + pi()));
}

/// `a² b` divides `(a b)²` and not `a b`.
#[test]
fn a_denominator_may_cancel_only_after_a_power() {
    let (a, b) = (n(1) + pi(), n(1) + e());
    let (once, denominator) = (a.clone() * b.clone(), a.clone() * a * b.clone());
    let quotient = once / denominator.clone();
    same_form(pow(quotient.clone() + sq(2), n(2)), b.clone() / denominator + n(2) * sq(2) * quotient + n(2));
    // Here the powers come from roots and stand beside the denominator.
    let a = pi() + cos(n(1));
    let x = pow(b.clone() * b.clone(), n(-1)) * pow(a.clone(), q(2, 3)) * root(3, a.clone() * b.clone());
    same_form(pow(x, n(3)), pow(a, n(3)) / pow(b, n(5)));
}

#[test]
fn long_division_that_comes_out_even_is_carried_out() {
    let x = pi;
    same_form((x() * x() - n(1)) / (x() + n(1)), x() - n(1));
    same_form((pow(x(), n(3)) + n(1)) / (x() * x() - x() + n(1)), x() + n(1));
    same_form((pow(x(), n(9)) - n(1)) / (x() - n(1)), (1..9).fold(n(1), |sum, k| sum + pow(x(), n(k))));
    same_form((exp(n(2)) - exp(n(-2))) / (e() - exp(n(-1))), e() + exp(n(-1)));
    same_form((exp(pi()) - n(1)) / (exp(pi() / n(2)) + n(1)), exp(pi() / n(2)) - n(1));
    same_form((x() * x() - ln(n(3)) * ln(n(3))) / (x() - ln(n(3))) / (x() + ln(n(3))), n(1));
    same_form((n(1) - n(1) / (x() * x())) / (n(1) - n(1) / x()), n(1) + n(1) / x());
}

/// `(π + 1) ÷ S + (π + 1) ÷ S²` for `S = π + 1`, put together so that neither half cancels before the other is there.
#[test]
fn different_powers_of_a_denominator_are_not_mixed_up() {
    let over = |x: Value, times: i64| x * pow(pi() + n(1), n(-times));
    for (first, second) in [(1, 2), (2, 3), (1, 3)] {
        let (a, b) = (over(pi(), first) + over(n(1), second), over(n(1), first) + over(pi(), second));
        let sum = a + b;
        agrees(&sum);
        same(sum, pow(pi() + n(1), n(1 - first)) + pow(pi() + n(1), n(1 - second)));
    }
}

/// However long the factors are, a sum is divided by one of its divisors.
#[test]
fn long_factors_do_not_hide_a_divisor() {
    for k in [0, 1, 2047, 2048, 4095, 4096, 4097, 8192, 12_289, 100_000] {
        let to = |base: i64| pow(n(base), n(k));
        for divisor in [pi() + n(1), to(2) * pi() + n(1), to(2) * pi() - to(3), pi() * pi() * to(3) + pi() + to(2)] {
            for quotient in [
                to(2) * pi() + n(3),
                pi() / to(2) + q(1, 3),
                pi() * pi() / to(2) - pi() / to(3) + n(1) / to(5),
                to(5) * pi() * pi() - pi() / to(7),
            ] {
                let product = divisor.clone() * quotient.clone();
                let found = product.canon.quotient(&divisor.canon, &mut Fuel::unlimited()).unwrap();
                assert_eq!(found, Some(quotient.canon), "{k}");
            }
        }
    }
}

/// All factors of what is divided are short, and those of the quotient are longer: its denominators have what several of the others have.
#[test]
fn a_quotient_may_have_longer_factors_than_what_is_divided() {
    let quotient = |a: &Value, b: &Value| a.canon.quotient(&b.canon, &mut Fuel::unlimited()).unwrap();
    // (1 − x) (1 − x²) (1 − x³) ÷ (1 − x)³
    let x = pi();
    let to = |k: i64| pow(x.clone(), n(k));
    let product = n(1) - to(1) - to(2) + to(4) + to(5) - to(6);
    let by = n(1) - n(3) * to(1) + n(3) * to(2) - to(3);
    assert_eq!(quotient(&product, &by), Some((n(1) + n(2) * to(1) + n(2) * to(2) + to(3)).canon));
    // Beside each other the factors of the quotient make 1 ÷ 2^k, 1 ÷ 3^k and so on, and in the middle there is one over 2310^k.
    for k in [40, 4_000, 20_000] {
        let (mut factor, mut whole, mut product) = (n(0), n(0), n(0));
        for (place, prime) in [2, 3, 5, 7, 11, 2, 3, 5, 7].into_iter().enumerate() {
            let short = pow(n(prime), n(-k));
            factor = short.clone() - factor;
            whole = whole + factor.clone() * to(place as i64);
            product = product + short * to(place as i64);
        }
        product = product + factor * to(9);
        assert_eq!(quotient(&product, &(x.clone() + n(1))), Some(whole.canon), "{k}");
    }
    // Nearly as long as all numbers together: 1 − (c x)^20 divided by 1 − c x.
    let c = pow(n(3), n(1_000)) * x;
    let steps = (1..20).fold(n(1), |sum, k| sum + pow(c.clone(), n(k)));
    assert_eq!(quotient(&(n(1) - pow(c.clone(), n(20))), &(n(1) - c)), Some(steps.canon));
}

/// `1 ÷ (1 − c x)` is no sum: `1 + c x + c² x²` has no end, and every step takes longer than the last one.
#[test]
fn long_division_without_an_end_is_given_up_soon() {
    let c = pow(n(3), n(1_000_000));
    for divisor in [n(1) - c.clone() * e(), c.clone() - e(), c * pi() + n(1)] {
        let x = n(3) + n(3) * pi() * pi();
        assert_eq!(x.canon.quotient(&divisor.canon, &mut Fuel::new(10_000_000)), Ok(None));
    }
}

/// `(c x + 1)^n` is multiplied out to look for a zero only as long as its factors have fewer than 2^24 binary digits.
#[test]
fn powers_of_sums_with_very_long_factors_stay_together() {
    let c = pow(n(2), n(1 << 20));
    for (times, is_long) in [(3, false), (15, false), (16, true), (900, true)] {
        let x = pow(c.clone() * pi() + n(1), n(times)) - e();
        let fuel = &mut Fuel::new(1 << 40);
        let terms = x.canon.cleared(fuel).unwrap().terms().len();
        assert_eq!(terms, if is_long { 2 } else { times as usize + 2 }, "{times}");
        assert!(!is_long || (1 << 40) - fuel.left() < 1 << 20, "{times}: {}", (1_u64 << 40) - fuel.left());
    }
}

/// What may be zero does not get into a denominator, so a quotient is right even then.
#[test]
fn nothing_is_divided_by_a_piece_that_may_be_zero() {
    let quotient = |a: &Value, b: &Value| a.canon.quotient(&b.canon, &mut Fuel::unlimited()).unwrap();
    let z = ln(n(1) + n(4) * hidden_zero());
    assert_eq!(quotient(&pi(), &z), None);
    assert_eq!(quotient(&(pi() * z.clone()), &(z.clone() * z.clone())), None);
    assert_eq!(quotient(&(pi() * z.clone()), &z), Some(pi().canon));
    assert_eq!(quotient(&z, &pi()), Some((z / pi()).canon));
    assert_eq!(quotient(&(pi() + n(1)), &n(0)), None);
    // Already in a denominator, and so not zero.
    let x = ln(pi() + n(1));
    assert_eq!(quotient(&(n(1) / x.clone()), &x), Some(pow(x, n(-2)).canon));
}

/// The quotient has a remainder, however small.
#[test]
fn a_division_with_a_remainder_stays_as_it_is() {
    let little = pow(n(10), n(-50));
    let top = pi() * pi() + pi();
    for change in [little.clone(), n(0) - little.clone(), little.clone() * pi(), little * e()] {
        let x = (top.clone() + change) / (pi() + n(1));
        agrees(&x);
        not_same(x, pi());
    }
    for x in
        [(pi() * pi() + n(1)) / (pi() + n(1)), n(1) / (pi() + n(1)) + pi() / (pi() + n(2)), (e() + pi()) / (e() - pi())]
    {
        agrees(&x);
        assert!(x.as_rat().is_none());
    }
    // Two unknown numbers, of which one may be zero.
    let z = ln(n(1) + n(4) * hidden_zero());
    let x = (z.clone() * pi() + pi()) / (z.clone() + n(1));
    same_form(x, pi());
    assert!(matches!(
        (z.clone() * pi() + z.clone()).div(&(z.clone() * z), &mut Fuel::unlimited()),
        Ok(Outcome::CantTell)
    ));
}

#[test]
fn long_numbers_lose_their_small_factors() {
    same_form(log(10, pow(n(10), n(4099))), n(4099));
    same_form(log(6, pow(n(6), n(5003))), n(5003));
    same_form(log(10, pow(n(10), n(-1_000_003))), n(-1_000_003));
    same(log(15, pow(n(15), n(4099)) * n(49)) - n(4099), n(2) * log(15, n(7)));
    same_form(root(3, pow(n(10), n(12_298))), pow(n(10), n(4099)) * root(3, n(10)));
    // One more is no power of ten any longer.
    let one_more = log(10, pow(n(10), n(4099)) + n(1));
    assert!(one_more.as_rat().is_none());
    assert_eq!((one_more - n(4099)).sign(&mut Fuel::unlimited()), Ok(Known::Unknown));
}

#[test]
fn powers_of_one_zero_and_minus_one_need_no_size() {
    let huge = || pow(n(9), pow(n(9), n(9)));
    let limited = |x: Value, y: Value| x.pow(&y, &mut Fuel::new(100_000_000));
    for (x, y, result) in
        [(1, huge(), 1), (1, n(0) - huge(), 1), (0, huge(), 0), (1, hidden_zero(), 1), (1, huge().real.into(), 1)]
    {
        assert!(
            matches!(limited(n(x), y), Ok(Outcome::Val(value)) if value.as_rat() == Some(&Rat::from(Int::from_i64(result)))),
            "{x}"
        );
    }
    assert!(matches!(limited(n(0), n(0) - huge()), Ok(Outcome::Undefined)));
    assert!(matches!(limited(n(0), hidden_zero()), Ok(Outcome::CantTell)));
    assert!(matches!(limited(n(0), n(0) - pi()), Ok(Outcome::Undefined)));
    let long = pow(n(10), n(1000));
    same_form(pow(n(-1), long.clone()), n(1));
    same_form(pow(n(-1), long.clone() + n(1)), n(-1));
    same_form(pow(n(-1), n(0) - long - n(1)), n(-1));
    assert_eq!(limited(n(-1), huge()).map(drop), Err(Stop::TooBig));
    assert!(matches!(limited(n(-1), hidden_zero()), Ok(Outcome::CantTell)));
    assert_eq!(n(1).sign(&mut Fuel::unlimited()), Ok(Known::Yes(Ordering::Greater)));
}

/// Logarithms of 0.3 and 0.7 to the base 10 are quotients of sums. However a product of their powers is written, it takes less than
/// 20 ms, and no more than 16 million units.
#[test]
fn powers_of_a_quotient_of_sums_are_quick() {
    let (x, y) = (log(10, q(3, 10)), log(10, q(7, 10)));
    let mut slow = Vec::new();
    for (a, b) in [(1, 1), (2, 1), (2, 2), (3, 3), (4, 3), (4, 4), (5, 4), (7, 7), (8, 8), (9, 9), (10, 10), (20, 20)] {
        for writing in ["x^a x^b", "x^a y^b", "(x^a)^b", "1 / x^a"] {
            let fuel = &mut Fuel::new(1 << 40);
            let first = val(x.pow(&n(a), fuel));
            val(match writing {
                "x^a x^b" => first.mul(&val(x.pow(&n(b), fuel)), fuel),
                "x^a y^b" => first.mul(&val(y.pow(&n(b), fuel)), fuel),
                "(x^a)^b" => first.pow(&n(b), fuel),
                _ => n(1).div(&first, fuel),
            });
            let millions = ((1_u64 << 40) - fuel.left()) / 1_000_000;
            if millions >= 16 {
                slow.push(format!("{writing} for {a}, {b}: {millions} million units"));
            }
        }
    }
    assert!(slow.is_empty(), "{slow:#?}");
}

/// Short cuts to a common factor may save time, but not lose one: where long division by the whole power leaves nothing, it is found.
#[test]
fn whatever_long_division_finds_is_found() {
    let fuel = &mut Fuel::unlimited();
    let mut found = 0;
    for x in [
        n(1) + pi(),
        n(1) - e(),
        e() + sq(2),
        n(2) + cos(n(1)),
        pi() + sqrt(n(1) + pi()),
        ln(n(2)) + sqrt(n(1) + e()),
        sqrt(pi()) + sqrt(n(1) + e()),
        n(2) - root(3, n(1) + pi()),
    ] {
        for factor in [n(1), sqrt(n(1) + pi())] {
            for (up, down) in [(1, 1), (2, 1), (2, 2), (3, 2), (3, 3), (4, 2), (4, 3), (4, 4), (5, 3)] {
                let top = factor.clone() * pow(x.clone(), n(up));
                if let Some(quotient) = top.canon.quotient(&pow(x.clone(), n(down)).canon, fuel).unwrap() {
                    assert_eq!((top * pow(x.clone(), n(-down))).canon, quotient, "{:?}, {up}, {down}", x.canon);
                    found += 1;
                }
            }
        }
    }
    assert!(found > 100, "{found}");
}
