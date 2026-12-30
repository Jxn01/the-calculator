//! The long digits here were agreed on by mpmath and PARI.
use super::*;
use crate::reply::Written;
use num::{Outcome, Rat};
use std::string::ToString;
use std::vec::Vec;

fn q(top: i64, bottom: i64) -> Value {
    Rat::new(Int::from_i64(top), Int::from_i64(bottom), &mut Fuel::unlimited()).unwrap().unwrap().into()
}

fn n(value: i64) -> Value {
    q(value, 1)
}

fn val(outcome: Result<Outcome, Stop>) -> Value {
    match outcome {
        Ok(Outcome::Val(value)) => value,
        _ => panic!("no value"),
    }
}

macro_rules! operations {
    ($($name:ident: $($argument:ident)?;)*) => {$(
        fn $name(x: Value $(, $argument: Value)?) -> Value {
            val(x.$name($(&$argument,)? &mut Fuel::unlimited()))
        }
    )*};
}
operations! { add: y; sub: y; mul: y; div: y; pow: y; exp:; ln:; sin:; cos:; cosh:; atan:; }

fn root(x: Value, index: i64) -> Value {
    val(x.root(&n(index), &mut Fuel::unlimited()))
}

fn sqrt(x: Value) -> Value {
    root(x, 2)
}

/// `10^exponent`
fn ten_to(exponent: i64) -> Value {
    pow(n(10), n(exponent))
}

/// `int.frac`, then `…` if there is more, then `e` and the exponent.
fn text(w: &Written) -> String {
    let mut text = String::from(if w.negative { "-" } else { "" });
    text.push_str(&w.int);
    if !w.frac.is_empty() {
        text.push('.');
        text.push_str(&w.frac);
    }
    if w.more {
        text.push('…');
    }
    if w.e != 0 {
        text.push('e');
        text.push_str(&w.e.to_string());
    }
    text
}

fn write(x: &Value, digits: u32) -> Written {
    let fuel = &mut Fuel::unlimited();
    Shown::new(x, true, fuel).unwrap().write(digits, fuel).unwrap()
}

#[track_caller]
fn shows(x: Value, digits: u32, expected: &str) {
    assert_eq!(text(&write(&x, digits)), expected);
}

/// `n` zeros, or nines.
fn run(digit: &str, n: usize) -> String {
    digit.repeat(n)
}

/// `2 atan(√2) + atan(2√2) − π`, which is zero, and nobody here can tell.
fn hidden_zero() -> Value {
    let twice = |x: Value| mul(n(2), x);
    sub(add(twice(atan(sqrt(n(2)))), atan(twice(sqrt(n(2))))), Value::pi())
}

#[test]
fn fractions_are_cut_and_end_where_they_end() {
    shows(q(3, 10), 20, "0.3");
    shows(q(3, 10), 1, "0.3");
    shows(q(3, 10), 0, "0…");
    shows(q(2, 3), 5, "0.66666…");
    shows(q(-2, 3), 5, "-0.66666…");
    shows(n(0), 5, "0");
    shows(n(-120), 5, "-120");
    shows(q(1, 1024), 10, "0.0009765625");
    shows(q(1, 1024), 9, "0.000976562…");
    shows(q(1, 7), 45, "0.142857142857142857142857142857142857142857142…");
    shows(q(100_000_000_000_000_001, 100_000_000_000_000_000), 17, "1.00000000000000001");
    shows(q(100_000_000_000_000_001, 100_000_000_000_000_000), 16, "1.0000000000000000…");
    // The first digits after the point fill more than one step of the division.
    shows(add(q(1, 3), pow(n(10), n(-40))), 41, &(run("3", 39).as_str().to_string() + "43…").replacen("3", "0.3", 1));
}

#[test]
fn small_numbers_are_scientific_from_the_thirteenth_place_on() {
    shows(pow(n(10), n(-12)), 20, "0.000000000001");
    shows(pow(n(10), n(-13)), 20, "1e-13");
    shows(pow(n(10), n(-30)), 50, "1e-30");
    shows(pow(n(2), n(-40)), 5, "9.09494…e-13");
    shows(mul(n(-1), pow(n(2), n(-40))), 5, "-9.09494…e-13");
    shows(q(999_999, 1_000_000_000_000_000_000), 50, "9.99999e-13");
    shows(mul(q(1, 3), pow(n(10), n(-9999))), 3, "3.333…e-10000");
    shows(pow(n(10), n(-10)), 5, "0.00000…");
    shows(exp(n(-27)), 30, "0.000000000001879528816539083294…");
    shows(exp(n(-28)), 30, "6.914400106940203009412584658741…e-13");
    shows(exp(n(-30)), 30, "9.357622968840174604915832223378…e-14");
    shows(mul(sqrt(n(2)), pow(n(10), n(-13))), 20, "1.41421356237309504880…e-13");
    shows(mul(sqrt(n(2)), pow(n(10), n(-12))), 30, "0.000000000001414213562373095048…");
    shows(mul(n(-1), exp(n(-30))), 0, "-9…e-14");
}

#[test]
fn real_numbers_are_cut_and_go_on() {
    shows(sin(n(1)), 40, "0.8414709848078965066525023216302989996225…");
    shows(exp(mul(Value::pi(), sqrt(n(163)))), 12, "262537412640768743.999999999999…");
    shows(exp(mul(Value::pi(), sqrt(n(163)))), 40, "262537412640768743.9999999999992500725971981856888793538563…");
    shows(sub(Value::pi(), n(4)), 10, "-0.8584073464…");
    shows(exp(n(9)), 0, "8103…");
    let large = write(&exp(n(1000)), 20);
    assert_eq!(
        (large.int.len(), &large.int[..20], &large.int[415..]),
        (435, "19700711140170469938", "89509050047074217568")
    );
    assert_eq!(large.frac, "22675780833081020706");
    assert!(write(&sqrt(n(2)), 1000).frac.ends_with("82152128229518488472"));
}

#[test]
fn a_run_of_nines_or_zeros_is_followed_until_it_ends() {
    shows(sub(n(1), exp(n(-40))), 17, "0.99999999999999999…");
    shows(sub(n(1), exp(n(-40))), 25, "0.9999999999999999957516457…");
    shows(cos(pow(n(10), n(-20))), 30, &("0.".to_string() + &run("9", 30) + "…"));
    shows(cosh(pow(n(10), n(-20))), 30, &("1.".to_string() + &run("0", 30) + "…"));
    shows(add(n(1), exp(n(-200))), 50, &("1.".to_string() + &run("0", 50) + "…"));
    assert!(write(&add(n(1), exp(n(-200))), 95).frac.ends_with("000000138389652"));
    shows(sub(n(1), exp(n(-2000))), 868, &("0.".to_string() + &run("9", 868) + "…"));
}

#[test]
fn what_cannot_be_told_from_a_round_number_is_shown_as_one_with_more_to_come() {
    shows(add(hidden_zero(), n(1)), 30, &("1.".to_string() + &run("0", 30) + "…"));
    shows(sub(hidden_zero(), n(1)), 30, &("-1.".to_string() + &run("0", 30) + "…"));
    shows(add(hidden_zero(), q(1, 4)), 5, "0.25000…");
    shows(hidden_zero(), 4, "0.0000…");
    assert_eq!(write(&add(hidden_zero(), n(1)), 2000).frac, run("0", 2000));
    // The digits next to a round number are looked at as deep as those of the number itself.
    let small = mul(add(hidden_zero(), n(1)), pow(n(10), n(-900)));
    shows(small, 10, "1.0000000000…e-900");
}

#[test]
fn of_a_number_without_a_function_nothing_is_shown_that_is_not_proven() {
    let fuel = &mut Fuel::unlimited();
    for x in [add(hidden_zero(), n(1)), add(hidden_zero(), q(1, 4)), sub(hidden_zero(), n(1))] {
        assert_eq!(Shown::new(&x, false, fuel).unwrap().write(30, fuel), Err(Stop::TooBig));
    }
    // The digits themselves tell on which side these are.
    let near = add(n(1), exp(n(-2000)));
    assert_eq!(Shown::new(&near, false, fuel).unwrap().write(30, fuel), Ok(write(&near, 30)));
}

/// Next to three times a power of ten, and next to one where nobody knows on which side.
#[test]
fn digits_that_are_proven_are_shown_wherever_they_begin() {
    let small = |exponent, factor| mul(factor, ten_to(exponent));
    let x = || add(add(hidden_zero(), small(-1500, n(3))), small(-3500, sqrt(n(2))));
    let row = "3.".to_string() + &run("0", 1999) + "1414213562373095048801688…e-1500";
    for digits in [3000, 5000] {
        let shown = Shown::new(&x(), false, &mut Fuel::unlimited()).unwrap().write(digits, &mut Fuel::unlimited());
        assert_eq!(text(&shown.unwrap())[..2020], row[..2020]);
    }
}

/// What the reply is depends on the number and on how many digits are wanted, and not on what was asked before.
#[test]
fn a_refusal_does_not_depend_on_what_was_asked_before() {
    let x = || add(add(hidden_zero(), n(1)), mul(sqrt(n(2)), ten_to(-1500)));
    let mut kept = Shown::new(&x(), false, &mut Fuel::unlimited()).unwrap();
    for (digits, is_shown) in [(20, false), (3000, true), (20, false), (1400, true), (0, false), (3000, true)] {
        let said = kept.write(digits, &mut Fuel::unlimited());
        assert_eq!(said.is_ok(), is_shown, "{digits} digits");
        let alone = Shown::new(&x(), false, &mut Fuel::unlimited()).unwrap().write(digits, &mut Fuel::unlimited());
        assert_eq!(said, alone, "{digits} digits");
    }
}

#[test]
fn a_round_number_in_disguise_has_no_more_digits() {
    let wave = |k| cos(div(mul(n(k), Value::pi()), n(7)));
    let half = add(sub(wave(1), wave(2)), wave(3));
    assert!(half.as_rat().is_none(), "this one is no test any more");
    shows(half.clone(), 30, "0.5");
    shows(half.clone(), 0, "0…");
    assert_eq!(write(&half, 30).exact, None);
    shows(mul(half, n(14)), 30, "7");
}

#[test]
fn the_exact_form_stands_beside_digits_that_do_not_say_it_all() {
    let exact = |x: Value, digits| write(&x, digits).exact;
    assert_eq!(exact(q(1, 3), 10).as_deref(), Some("1/3"));
    assert_eq!(exact(q(-1, 1 << 40), 10).as_deref(), Some("−1/1099511627776"));
    assert_eq!(exact(add(n(1), sqrt(n(2))), 10).as_deref(), Some("1 + √2"));
    assert_eq!(exact(q(1, 4), 10), None);
    assert_eq!(exact(q(1, 4), 1).as_deref(), Some("1/4"));
    assert_eq!(exact(n(7), 0), None);
    assert_eq!(exact(add(hidden_zero(), n(1)), 10), None);
}

#[test]
fn asking_again_goes_on_from_what_is_known() {
    let fuel = &mut Fuel::unlimited();
    for x in [sin(n(1)), q(1, 7), exp(n(-30)), div(n(1), pow(n(7), n(300)))] {
        let mut shown = Shown::new(&x, true, fuel).unwrap();
        let steps: Vec<Written> = [10, 300, 0, 299, 1000].map(|digits| shown.write(digits, fuel).unwrap()).into();
        for (step, digits) in steps.iter().zip([10, 300, 0, 299, 1000]) {
            assert_eq!(step, &write(&x, digits));
        }
        // What was worked out before costs nothing.
        assert!(shown.write(1000, &mut Fuel::new(0)).is_ok());
    }
    let mut third = Shown::new(&q(1, 3), true, fuel).unwrap();
    third.write(100_000, fuel).unwrap();
    let few = &mut Fuel::new(2000);
    assert!(third.write(100_100, few).is_ok(), "a division goes on where it stopped");
}

/// What is left of a function near a place where it is zero, by the first terms of its series.
struct NearZero {
    name: &'static str,
    /// The value for a small `h`.
    value: fn(Value) -> Value,
    /// The first digits for an `h` of 10^−k, whether the value is negative, and its exponent, which is `−order · k − below`.
    above: (&'static str, bool, i64),
    /// The same for −10^−k.
    below: (&'static str, bool, i64),
    order: i64,
}

const NEAR_ZERO: [NearZero; 8] = [
    // h − h²/2
    NearZero {
        name: "ln(1 + h)",
        value: |h| ln(add(n(1), h)),
        above: ("9999999999", false, 1),
        below: ("1000000000", true, 0),
        order: 1,
    },
    // h + h²/2
    NearZero {
        name: "e^h − 1",
        value: |h| sub(exp(h), n(1)),
        above: ("1000000000", false, 0),
        below: ("9999999999", true, 1),
        order: 1,
    },
    // h/2 − h²/8
    NearZero {
        name: "√(1 + h) − 1",
        value: |h| sub(sqrt(add(n(1), h)), n(1)),
        above: ("4999999999", false, 1),
        below: ("5000000000", true, 1),
        order: 1,
    },
    // h/4 − h²/64
    NearZero {
        name: "√(4 + h) − 2",
        value: |h| sub(sqrt(add(n(4), h)), n(2)),
        above: ("2499999999", false, 1),
        below: ("2500000000", true, 1),
        order: 1,
    },
    // h/12 − h²/288
    NearZero {
        name: "∛(8 + h) − 2",
        value: |h| sub(root(add(n(8), h), 3), n(2)),
        above: ("8333333333", false, 2),
        below: ("8333333333", true, 2),
        order: 1,
    },
    // −h²/2 + h⁴/24
    NearZero {
        name: "cos h − 1",
        value: |h| sub(cos(h), n(1)),
        above: ("4999999999", true, 1),
        below: ("4999999999", true, 1),
        order: 2,
    },
    // −h³/6 + h⁵/120
    NearZero {
        name: "sin h − h",
        value: |h| sub(sin(h.clone()), h),
        above: ("1666666666", true, 1),
        below: ("1666666666", false, 1),
        order: 3,
    },
    // h/2 − h²/8
    NearZero {
        name: "ln(2 + h) − ln 2",
        value: |h| sub(ln(add(n(2), h)), ln(n(2))),
        above: ("4999999999", false, 1),
        below: ("5000000000", true, 1),
        order: 1,
    },
];

/// However close to zero, there are a sign and digits, and never those of the round number beside it.
#[test]
fn next_to_zero_every_digit_is_right() {
    for NearZero { name, value, above, below, order } in NEAR_ZERO {
        for k in [20, 333, 500, 1001, 1100, 1500] {
            for (h, (first, is_negative, less)) in [(ten_to(-k), above), (ten_to(-k).neg(), below)] {
                let e = -order * k - less;
                let mut kept = Shown::new(&value(h.clone()), true, &mut Fuel::unlimited()).unwrap();
                for digits in [20, 1520, 700, 0] {
                    // Numbers remember what was worked out of them, so this one is new.
                    let w = write(&value(h.clone()), digits);
                    let what = std::format!("{name} for ±10^−{k}, with {digits} digits: {}", text(&w));
                    assert!(w.more && w.int.len() == 1 && w.frac.len() == digits as usize, "{what}");
                    let written = w.int.clone() + &w.frac;
                    assert!(written.bytes().all(|digit| digit.is_ascii_digit()), "{what}");
                    let common = written.len().min(10);
                    assert!(w.e == e && written[..common] == first[..common], "{what}");
                    assert_eq!(w.negative, is_negative, "{what}");
                    assert_eq!(kept.write(digits, &mut Fuel::unlimited()).unwrap(), w, "{what}, after others");
                }
            }
        }
    }
}

/// 1/2 − 10^−1500 + 0, where nobody knows of the zero, which is 2 atan √2 + atan(2√2) − π, and so not with 20 digits that this is below 1/2.
#[test]
fn next_to_a_round_number_it_does_not_matter_what_was_asked_before() {
    let zero = || sub(add(mul(n(2), atan(sqrt(n(2)))), atan(mul(n(2), sqrt(n(2))))), Value::pi());
    let x = || add(sub(zero(), ten_to(-1500)), q(1, 2));
    let mut kept = Shown::new(&x(), true, &mut Fuel::unlimited()).unwrap();
    for (digits, start) in [(20, "0.50"), (600, "0.49"), (400, "0.50"), (1600, "0.49"), (550, "0.49"), (0, "0…")] {
        let w = kept.write(digits, &mut Fuel::unlimited()).unwrap();
        assert!(text(&w).starts_with(start), "{digits} digits");
        assert_eq!(w, write(&x(), digits), "{digits} digits");
    }
}

#[test]
fn no_number_before_the_mark_is_longer_than_a_million_digits() {
    let fuel = &mut Fuel::new(10_000_000);
    assert_eq!(Shown::new(&exp(n(3_000_000)), true, fuel).err(), Some(Stop::TooBig));
    let long = Value::from(Rat::new(Int::ONE.shl(3_400_000, fuel).unwrap(), Int::from_i64(3), fuel).unwrap().unwrap());
    assert!(matches!(Shown::new(&long, true, fuel), Err(Stop::TooBig)));
}
