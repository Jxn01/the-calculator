//! Numbers made of roots are shown as a person would write them: no function where roots will do, none below the line, and what comes apart does.
use super::random::Random;
use super::texts::check_text;
use super::value::{atan, cos, exp, ln, n, pi, pow, q, root, same, sin, sq, sqrt, tan};
use crate::canon::{Base, Canon, Term, ratio};
use crate::value::digits::real_of;
use crate::{Fuel, Real, Value};
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::iter;

fn text(x: &Value) -> Option<String> {
    check_text(x);
    x.exact().map(|text| text.to_string())
}

/// `√(a + b√c)`
fn nested(a: i64, b: i64, c: i64) -> Value {
    sqrt(n(a) + n(b) * sq(c))
}

/// `top π ÷ bottom`
fn turn(top: i64, bottom: i64) -> Value {
    q(top, bottom) * pi()
}

#[test]
fn nested_roots_over_the_same_root_are_one() {
    let (eighth, tenth) = (|k| turn(k, 8), |k| turn(k, 10));
    let cases = [
        (tan(eighth(1)), "√2 − 1"),
        (tan(eighth(1)) + n(1), "√2"),
        (tan(eighth(3)), "1 + √2"),
        (cos(eighth(1)) / sin(eighth(1)), "1 + √2"),
        (tan(eighth(5)), "−1 − √2"),
        (tan(tenth(1)), "√(25 − 10 √5) ÷ 5"),
        (tan(tenth(3)), "√(25 + 10 √5) ÷ 5"),
        (tan(tenth(2)), "√(5 − 2 √5)"),
        (tan(tenth(4)), "√(5 + 2 √5)"),
        (tan(tenth(6)), "−√(5 + 2 √5)"),
        (n(1) / sin(eighth(1)), "√(4 + 2 √2)"),
        (n(1) / sin(tenth(2)), "√(50 + 10 √5) ÷ 5"),
        (nested(2, 1, 2) / nested(2, -1, 2), "1 + √2"),
        (nested(2, 1, 2) * nested(2, -1, 2), "√2"),
        (n(1) / nested(2, 1, 2), "√(4 − 2 √2) ÷ 2"),
        (n(-3) / nested(2, 1, 2), "−3 √(4 − 2 √2) ÷ 2"),
        // The sum in front has the sign, and the number under the root does not show it.
        ((n(1) + sq(2)) / nested(2, 1, 2), "√(4 + 2 √2) ÷ 2"),
        ((n(1) - sq(2)) / nested(2, 1, 2), "−√(20 − 14 √2) ÷ 2"),
        ((n(3) - n(2) * sq(2)) / nested(2, 1, 2), "√(116 − 82 √2) ÷ 2"),
        ((sq(2) - sq(3)) / nested(5, 1, 6), "−√(703 − 285 √6) ÷ 19"),
        (sqrt(pow(nested(8, 2, 2) / nested(3, 1, 2), n(2))), "√(140 − 14 √2) ÷ 7"),
        (nested(9, -2, 7) / (n(6) + sq(7)), "√(555 − 194 √7) ÷ 29"),
        ((n(1) + sq(2)) * nested(2, 1, 2), "√(10 + 7 √2)"),
        (sqrt(sq(3) + sq(2)) / sqrt(sq(3) - sq(2)), "√2 + √3"),
        (cos(eighth(1)) * sq(3), "√(6 + 3 √2) ÷ 2"),
        (pow(sin(eighth(1)), n(3)), "√(20 − 14 √2) ÷ 8"),
        (pow(cos(eighth(1)), n(-3)), "4 √(10 − 7 √2)"),
        (cos(eighth(1)) + sin(eighth(1)) + sq(2), "(2 √2 + √(4 + 2 √2)) ÷ 2"),
        (sin(eighth(1)) - cos(eighth(1)), "−√(4 − 2 √2) ÷ 2"),
        (nested(2, 1, 2) + nested(2, -1, 2), "√(4 + 2 √2)"),
        (tan(tenth(1)) + tan(tenth(3)), "√(50 + 10 √5) ÷ 5"),
        (tan(tenth(1)) + n(1), "(5 + √(25 − 10 √5)) ÷ 5"),
        (cos(eighth(1)) + cos(tenth(1)), "(2 √(2 + √2) + √(10 + 2 √5)) ÷ 4"),
        // What is left is a fraction.
        (tan(eighth(1)) - sq(2) + q(4, 3), "1/3"),
        (sq(2) - tan(eighth(1)) - n(1), "0"),
        // Beside other pieces, and inside them
        (pi() * tan(eighth(1)), "√2 π − π"),
        (ln(n(2)) / sin(eighth(1)), "√(4 + 2 √2) ln(2)"),
        (sin(n(1)) * cos(eighth(1)), "√(2 + √2) sin(1) ÷ 2"),
        (cos(eighth(1)) / sin(n(1)), "√(2 + √2) ÷ (2 sin(1))"),
        (sin(n(1)) * tan(tenth(1)), "√(25 − 10 √5) sin(1) ÷ 5"),
        (tan(tenth(1)) / sin(n(1)), "√(25 − 10 √5) ÷ (5 sin(1))"),
        (exp(tan(eighth(1))), "e^(√2 − 1)"),
        (sin(tan(tenth(2))), "sin(√(5 − 2 √5))"),
        (root(3, n(7)) / sin(eighth(1)), "∛7 √(4 + 2 √2)"),
        (root(3, n(2)) * cos(eighth(1)), "∛2 √(2 + √2) ÷ 2"),
    ];
    for (index, (x, expected)) in cases.iter().enumerate() {
        assert_eq!(text(x).as_deref(), Some(*expected), "{index}: {:?}", x.canon);
    }
}

/// What was typed is no news, and what is no shorter has no text.
#[test]
fn a_nested_root_alone_is_only_repeated() {
    for x in [
        nested(5, -2, 5),
        nested(2, 1, 2),
        n(1) + nested(2, 1, 2),
        nested(1, 1, 2) * nested(1, 1, 3),
        nested(2, 1, 2) * (n(1) + sq(3)),
        nested(2, 1, 2) * (n(1) + sq(2) + sq(3)),
        nested(2, 1, 2) * sq(3),
        nested(1, 1, 2) / nested(1, 1, 3),
        n(1) / sqrt(n(1) + root(3, n(2))),
        n(1) / sqrt(n(1) + pi()),
        nested(2, 1, 2) / sqrt(n(1) + pi()),
        sqrt(n(1) + cos(turn(1, 8))) / nested(2, 1, 2),
        // The square is √8, but under each of the roots are three terms.
        sqrt(n(1) + sq(2) + sq(3)) * sqrt(n(1) + sq(2) - sq(3)),
        // The square is 3 + 2 ∜2.
        sqrt(n(1) + sq(2)) + sqrt(n(2) - sq(2)),
        // Under one of the roots is another root of a sum.
        sqrt(n(2) + nested(2, 1, 2)) * nested(3, 1, 2),
    ] {
        assert_eq!(text(&x), None, "{:?}", x.canon);
    }
}

/// A sum of whole numbers under a root never leaves a fraction before it, so with a fraction something else was typed.
#[test]
fn a_root_of_a_sum_of_fractions_is_written_with_whole_numbers() {
    for (x, expected) in [
        (sqrt(n(1) - n(2) / sq(5)), "√(25 − 10 √5) ÷ 5"),
        (sqrt(q(1, 2) + sq(2) / n(4)), "√(2 + √2) ÷ 2"),
        (sqrt(q(1, 2) + sq(2) / n(4)) * pi(), "√(2 + √2) π ÷ 2"),
        (sqrt(q(1, 2) + sq(2)) + sqrt(q(1, 2) + sq(3)), "(√(2 + 4 √2) + √(2 + 4 √3)) ÷ 2"),
        (exp(sqrt(n(1) - n(2) / sq(5))), "e^(√(25 − 10 √5) ÷ 5)"),
        ((sqrt(n(1) + sq(2)) + sqrt(n(2) - sq(2))) / n(2), "(√(1 + √2) + √(2 − √2)) ÷ 2"),
    ] {
        assert_eq!(text(&x).as_deref(), Some(expected));
    }
}

/// `e` stands below the line only if nothing is added in its exponent, as that is written.
#[test]
fn a_power_of_e_stands_on_the_side_that_its_exponent_shows() {
    let small = || (n(3) - n(2) * sq(2)) * nested(2, 1, 2);
    for (x, expected) in [
        (exp(small()), "e^(√(10 − 7 √2))"),
        (exp(n(0) - small()), "1 ÷ e^(√(10 − 7 √2))"),
        (exp(small()) * pi() + n(1), "1 + π e^(√(10 − 7 √2))"),
        (exp(nested(2, 1, 2) * nested(3, 1, 2)), "e^(√(8 + 5 √2))"),
        (exp(n(0) - nested(2, 1, 2) * nested(3, 1, 2)), "1 ÷ e^(√(8 + 5 √2))"),
        (exp(sq(2) - n(1)), "e^(√2 − 1)"),
        (exp(n(1) - sq(2)), "e^(1 − √2)"),
        (exp(n(0) - n(1) - sq(2)), "1 ÷ e^(1 + √2)"),
        (exp(pi() - n(4)) * sq(2), "√2 e^(π − 4)"),
    ] {
        assert_eq!(text(&x).as_deref(), Some(expected));
    }
}

/// The digits of a very small sum show its sign late. If they do not in time, its square cannot stand for it.
#[test]
fn the_sign_of_a_small_sum_is_looked_for_up_to_a_limit() {
    let small = |times: i64| pow(n(1) - sq(2), n(times)) * nested(2, 1, 2);
    for times in [79, 80, 201] {
        let x = small(times);
        let sign = if times % 2 == 0 { "" } else { "−" };
        assert!(text(&x).expect("a root").starts_with(&[sign, "√("].concat()), "{times}");
    }
    assert_eq!(text(&small(251)), None);
}

/// The root of each prime number goes up by the conjugate that has its other sign.
#[test]
fn no_sum_of_roots_stays_below_the_line() {
    let over = |x: Value| n(1) / x;
    let cases = [
        (over(n(1) + sq(2) + sq(3)), "(2 + √2 − √6) ÷ 4"),
        (over(sq(2) + sq(3) + sq(5)), "(3 √2 + 2 √3 − √30) ÷ 12"),
        (over(sq(2) + sq(3) - sq(5)), "(3 √2 + 2 √3 + √30) ÷ 12"),
        (over(sq(5) - sq(2) - sq(3)), "(−3 √2 − 2 √3 − √30) ÷ 12"),
        (over(n(1) - sq(2) + sq(3)), "(2 − √2 + √6) ÷ 4"),
        (over(sq(2) + sq(3) + sq(7)), "(4 √2 + 3 √3 − √7 − √42) ÷ 10"),
        (over(n(3) + n(2) * sq(2) + sq(5)), "(1 + √2 + √5 − √10) ÷ 12"),
        (over(n(1) + sq(2) + sq(3) + sq(6)), "(1 − √2 − √3 + √6) ÷ 2"),
        ((sq(2) + sq(3)) / (n(1) + sq(2) + sq(3)), "(2 − √2 + √6) ÷ 4"),
        (pow(n(1) + sq(2) + sq(3), n(-2)), "(3 + √2 − √3 − √6) ÷ 4"),
        (pow(cos(turn(7, 24)), n(-2)), "16 − 10 √2 − 8 √3 + 6 √6"),
        (pi() / (n(1) + sq(2) + sq(3)), "(2 π + √2 π − √6 π) ÷ 4"),
        (sq(2) / (n(1) + sq(2) + sq(3)) + sq(3) / n(2), "(1 + √2) ÷ 2"),
        (exp(over(n(1) + sq(2) + sq(3))), "e^((2 + √2 − √6) ÷ 4)"),
    ];
    for (index, (x, expected)) in cases.iter().enumerate() {
        assert_eq!(text(x).as_deref(), Some(*expected), "{index}: {:?}", x.canon);
    }
    // Too many terms above the line, or something that is no square root below it.
    for x in [
        over(sq(2) + sq(3) + sq(5) + sq(7)),
        over(n(1) + sq(2) + sq(3) + sq(5) + sq(7) + sq(11) + sq(13) + sq(17)),
        over(n(1) + sq(2) + root(3, n(2))),
        over(n(1) + sq(2) + pi()),
        over(sqrt(n(1) + sq(2) + sq(3))),
    ] {
        assert_eq!(text(&x), None, "{:?}", x.canon);
    }
}

/// Three roots under one more are harder to read than the name of the function.
#[test]
fn an_angle_whose_root_is_long_keeps_its_name() {
    let cases = [
        (cos(turn(1, 24)), "cos(π ÷ 24)"),
        (tan(turn(1, 24)), "sin(π ÷ 24) ÷ cos(π ÷ 24)"),
        (pow(sin(turn(1, 48)), n(2)), "(1 − cos(π ÷ 24)) ÷ 2"),
    ];
    for (x, expected) in cases {
        assert_eq!(text(&x).as_deref(), Some(expected));
    }
}

/// `sin(π ÷ 7)^(−1)` is only for sums in which nothing is a root.
#[test]
fn a_function_below_the_line_and_a_root_make_no_sum() {
    let wave = || sin(turn(1, 7));
    for x in [
        n(1) + sq(2) / wave(),
        sq(2) + n(1) / wave(),
        root(3, n(2)) + n(1) / cos(n(1)),
        n(1) / wave() + sin(turn(1, 8)),
        pi() + sq(2) + pow(sin(n(1)), n(-2)),
        n(1) + sq(2) / ln(n(3)),
    ] {
        assert_eq!(text(&x), None, "{:?}", x.canon);
    }
    let cases = [
        (n(1) + n(1) / wave(), "1 + sin(π ÷ 7)^(−1)"),
        (sq(2) / wave(), "√2 ÷ sin(π ÷ 7)"),
        (n(1) + sq(2) * wave(), "1 + √2 sin(π ÷ 7)"),
        (sq(2) + n(1) / pi(), "√2 + π^(−1)"),
    ];
    for (x, expected) in cases {
        assert_eq!(text(&x).as_deref(), Some(expected));
    }
}

/// No function's name, no root below the line, and one root of a sum in a term.
#[track_caller]
fn is_plain(text: &str) {
    assert!(!text.contains(['s', 'n', '^']), "a function in {text}");
    let below = text.rsplit_once(" ÷ ").map_or("1", |(_, below)| below);
    assert!(below.chars().all(|c| c.is_ascii_digit()), "a root below the line in {text}");
    assert!(text.split([')', '+', '−']).all(|term| term.matches('√').count() <= 2), "too many roots in {text}");
}

/// The same number in the ways that people may type it.
#[test]
fn every_simple_angle_has_the_same_form_whichever_way_it_was_typed() {
    for (top, bottom) in [8, 10, 12].into_iter().flat_map(|bottom| (1..2 * bottom).map(move |top| (top, bottom))) {
        let angle = || turn(top, bottom);
        let rest = || turn(bottom - 2 * top, 2 * bottom);
        let back = || turn(top - 2 * bottom, bottom);
        let numbers = [
            Vec::from([sin(angle()), cos(rest()), sin(back()), n(0) - sin(n(0) - angle())]),
            Vec::from([cos(angle()), sin(rest()), cos(back()), cos(n(0) - angle())]),
        ];
        let is_whole = |k: i64| 2 * top % bottom == 0 && 2 * top / bottom % 2 == k;
        for (index, ways) in numbers.iter().enumerate() {
            let texts: Vec<_> = ways.iter().map(text).collect();
            assert!(texts.iter().all(|text| *text == texts[0]), "{top}/{bottom}: {texts:?}");
            is_plain(texts[0].as_ref().unwrap());
            if is_whole(index as i64) {
                continue;
            }
            let other = &numbers[1 - index];
            let inverse = ways.iter().map(|x| text(&(n(1) / x.clone())));
            let square = ways.iter().map(|x| text(&(x.clone() / (x.clone() * x.clone()))));
            let texts: Vec<_> = inverse.chain(square).collect();
            assert!(texts.iter().all(|text| *text == texts[0]), "1 over {top}/{bottom}: {texts:?}");
            is_plain(texts[0].as_ref().unwrap());
            let quotients = ways.iter().zip(other).map(|(x, y)| text(&(y.clone() / x.clone())));
            let products = ways.iter().zip(other).map(|(x, y)| text(&(y.clone() * (n(1) / x.clone()))));
            // tan(π/2 − x) = cos x ÷ sin x
            let same = tan(if index == 0 { rest() } else { angle() });
            let texts: Vec<_> = quotients.chain(products).chain(iter::once(text(&same))).collect();
            assert!(texts.iter().all(|text| *text == texts[0]), "a quotient at {top}/{bottom}: {texts:?}");
            is_plain(texts[0].as_ref().unwrap());
        }
    }
}

/// Products and quotients of roots of sums over one root, with a sum in front that may be below zero.
#[test]
fn random_products_of_nested_roots_mean_their_numbers() {
    let mut found = 0;
    for seed in 0..1500 {
        let random = &mut Random::new(seed);
        let below = |random: &mut Random, end: u64| random.below(end) as i64;
        let c = [2, 3, 5, 6, 7][random.below(5) as usize];
        let mut x = n(1 + below(random, 5)) - n(below(random, 5)) * sq(c);
        for _ in 0..1 + random.below(3) {
            let b = below(random, 9) - 4;
            let least = (1..).find(|a| a * a > b * b * c).unwrap();
            let factor = nested(least + below(random, 4), b, c);
            x = if random.below(2) == 0 { x / factor } else { x * factor };
        }
        if let Some(text) = text(&x) {
            is_plain(&text);
            found += 1;
        } else {
            // Only where the entry says the same.
            let is_typed = |term: &Term| {
                let sums = term.powers.iter().filter(|power| matches!(power.base, Base::Sum(_)));
                sums.map(|power| power.exponent.signum()).eq([1])
            };
            assert!(x.canon.sum_terms().iter().any(is_typed), "none for {seed}: {:?}", x.canon);
        }
    }
    assert!(found > 1000, "only {found}");
}

/// `1 ÷ (a + b√p + c√q)` has never more than four terms, so there is always a form.
#[test]
fn random_sums_of_three_go_above_the_line() {
    for seed in 0..600 {
        let random = &mut Random::new(seed);
        let mut factor = || [-7, -3, -2, -1, 1, 2, 5, 12][random.below(8) as usize];
        let (a, b, c) = (factor(), factor(), factor());
        let (p, q) = [(2, 3), (2, 5), (3, 5), (6, 10), (6, 7), (2, 15)][random.below(6) as usize];
        let text = text(&(n(1) / (n(a) + n(b) * sq(p) + n(c) * sq(q))));
        is_plain(&text.unwrap_or_else(|| panic!("none for 1 ÷ ({a} + {b} √{p} + {c} √{q})")));
    }
}

/// The simpler fraction has the name; of two that are as simple, the smaller one.
#[test]
fn an_angle_has_one_name_whichever_was_typed() {
    let cases = [
        (sin(turn(1, 24)), "sin(π ÷ 24)"),
        (cos(turn(11, 24)), "sin(π ÷ 24)"),
        (cos(turn(5, 24)), "cos(5 π ÷ 24)"),
        (sin(turn(7, 24)), "cos(5 π ÷ 24)"),
        (sin(turn(7, 16)), "cos(π ÷ 16)"),
        (sin(turn(3, 16)), "sin(3 π ÷ 16)"),
        (cos(turn(2, 7)), "cos(2 π ÷ 7)"),
        (sin(turn(3, 14)), "cos(2 π ÷ 7)"),
        (sin(turn(3, 7)), "sin(3 π ÷ 7)"),
        (cos(turn(1, 14)), "sin(3 π ÷ 7)"),
        (cos(turn(4, 9)), "cos(4 π ÷ 9)"),
        (pow(sin(turn(1, 8)), q(1, 2)), "sin(π ÷ 8)^(1 ÷ 2)"),
    ];
    for (x, expected) in cases {
        assert_eq!(text(&x).as_deref(), Some(expected));
    }
}

/// Taking the factors of a long number apart would use up all the fuel before there is a text.
#[test]
fn long_factors_stay_in_front() {
    let long = |more: i64| pow(n(2), n(4000)) + n(more);
    let digits = |x: Value| text(&x).expect("a whole number");
    for (x, before, roots, after) in [
        (tan(turn(1, 10)) * long(3) / long(7), long(3), " √(25 − 10 √5) ÷ ", long(7) * n(5)),
        (n(1) / nested(2, 1, 2) * long(3) / long(7), long(3), " √(4 − 2 √2) ÷ ", long(7) * n(2)),
        (cos(turn(1, 8)) * long(3) * pi(), long(3), " √(2 + √2) π ÷ ", n(2)),
    ] {
        assert_eq!(text(&x), Some([&digits(before), roots, &digits(after)].concat()));
    }
}

/// Prime factors above 8192 are not looked for, so two bases can share one that neither shows.
#[test]
fn a_large_factor_that_two_roots_share_is_taken_out() {
    let both = || sq(8209 * 8219);
    let angle = |top: i64, bottom: i64| atan(n(top) / n(bottom));
    let angles = angle(1, 131) + angle(1, 237) + angle(135, 298) + angle(139, 182) + angle(313_878_857, 98_489_335);
    for (x, expected) in [
        (both() * sq(8209), "8209 √8219"),
        (both() / sq(8209), "√8219"),
        (both() * sq(8219 * 8221) * sq(8209 * 8221) * pi(), "554668987391 π"),
        (both() + sq(8209) * sq(8219), "2 √67469771"),
        (both() * sq(8209) * pi() + sq(8219), "√8219 + 8209 √8219 π"),
        (both() * sq(3) * n(5), "5 √202409313"),
        (sin(angles), "√2 ÷ 2"),
    ] {
        assert_eq!(text(&x).as_deref(), Some(expected));
    }
}

/// Looking for the factors of a long number once more takes longer than all the rest.
#[test]
fn long_numbers_under_roots_are_not_taken_apart_again() {
    let long = |exponent: i64| sqrt(pow(n(2), n(exponent)) + n(3));
    let sum = long(4000) + long(3998) + long(3996) + long(3994);
    assert_eq!(text(&sum).expect("a text").matches('√').count(), 4);
    let half = || pow(n(2), n(2000)) + n(3);
    assert_eq!(text(&(sqrt(n(8209) * half()) * sq(8209))), text(&(n(8209) * sqrt(half()))));
}

/// What is made of a sum has to know that it is one of roots, not only its own text.
#[test]
fn a_sum_that_comes_down_to_roots_is_one_inside_other_things_too() {
    let (one, three) = (|| tan(turn(1, 8)), || tan(turn(3, 8)));
    for (x, expected) in [
        (n(1) / (n(1) + one()), "√2 ÷ 2"),
        (n(1) / (n(2) + three()), "(3 − √2) ÷ 7"),
        (n(3) / (three() - sq(5)), "(9 + 6 √2 + 3 √5 + 3 √10) ÷ 2"),
        ((one() - sq(3)) / (sq(3) + one()), "(2 − 3 √2 + 2 √3 − √6) ÷ 2"),
        (n(1) / (n(3) + n(1) / sin(turn(1, 8)) * cos(turn(1, 8))), "(4 − √2) ÷ 14"),
        (sqrt(one() - sq(2) + n(3)), "√2"),
        (root(3, n(1) + one()), "2^(1 ÷ 6)"),
        (root(3, n(7) - sq(2) + nested(2, -1, 2) * nested(2, 1, 2)), "∛7"),
        (root(3, n(1) / (n(1) + sq(2) + sq(3)) - (n(2) + sq(2) - sq(6)) / n(4) + n(5)), "∛5"),
        (pow(n(2), one() - sq(2) + q(7, 2)), "4 √2"),
        (exp(n(1) + one()), "e^(√2)"),
        (ln(n(1) + one()), "ln(2) ÷ 2"),
        // A root of a sum that the entry does not show is news, whatever it is made of.
        (one() + nested(5, 1, 2), "√2 − 1 + √(5 + √2)"),
        (sqrt(pow(tan(turn(7, 10)), n(2))), "√(25 + 10 √5) ÷ 5"),
        (sqrt(pow(cos(turn(1, 8)) / pi() / tan(turn(7, 8)), n(2))), "√(10 + 7 √2) ÷ (2 π)"),
    ] {
        assert_eq!(text(&x).as_deref(), Some(expected));
    }
}

/// One side comes to its roots by itself and the other as it was typed.
#[test]
fn two_ways_to_the_same_roots_are_one_number_inside_other_things_too() {
    let (up, down) = (|| nested(2, 1, 2), || nested(2, -1, 2));
    let cot = || n(1) / tan(turn(1, 8));
    let (short, long) = (|| n(1) / (sq(3) - sq(2)), || sqrt(sq(3) + sq(2)) / sqrt(sq(3) - sq(2)));
    same(sqrt(cot() * (n(2) - sq(3)) + pi()), sqrt(up() / down() * (n(2) - sq(3)) + pi()));
    same(sqrt(cot() * (n(1) + sq(3)) + pi()), sqrt(up() / down() * (n(1) + sq(3)) + pi()));
    same(root(3, cot() * (n(2) - sq(3)) + sin(n(1))), root(3, up() / down() * (n(2) - sq(3)) + sin(n(1))));
    same(atan(short() * down() / up() + exp(n(1))), atan(long() * down() / up() + exp(n(1))));
    same(pow(n(2), short() * cot() + ln(n(5))), pow(n(2), long() / tan(turn(1, 8)) + ln(n(5))));
}

/// A square under the root comes out before a different root would come in, and only then.
#[test]
fn roots_over_different_roots_go_together_if_one_of_them_is_a_square() {
    let long = || sqrt(sq(3) + sq(2)) / sqrt(sq(3) - sq(2));
    for (x, expected) in [
        (tan(turn(1, 8)) * long(), "2 − √2 − √3 + √6"),
        (tan(turn(1, 8)) * (sq(2) + sq(3)), "2 − √2 − √3 + √6"),
        (tan(turn(3, 8)) * nested(5, 1, 3), "√(5 + √3) + √(10 + 2 √3)"),
        (tan(turn(5, 8)) * nested(3, 1, 2) - nested(5, 2, 3), "−√(5 + 2 √3) − √(13 + 9 √2)"),
    ] {
        assert_eq!(text(&x).as_deref(), Some(expected));
    }
    assert_eq!(text(&(nested(5, 1, 3) * nested(3, 1, 2))), None);
}

/// What roots can say has no function's name. Where that is not found there is no text, and other names stay.
#[test]
fn no_angle_that_goes_together_with_a_root_of_a_sum_stands_beside_it() {
    let (eighth, fifth, tenth) = (|| tan(turn(1, 8)), |k| tan(turn(k, 5)), || tan(turn(1, 10)));
    for x in [
        eighth() * fifth(1),
        eighth() * tenth() * fifth(1),
        n(1) / (eighth() * fifth(1) * fifth(2)),
        eighth() * cos(turn(2, 7)),
        sin(turn(8, 7)) * sin(turn(2, 5)) / sin(turn(3, 5)),
        cos(turn(1, 24)) / sin(turn(1, 8)),
        exp(eighth() * fifth(1)),
        pi() + eighth() * fifth(1),
    ] {
        assert_eq!(text(&x), None, "{:?}", x.canon);
    }
    for (x, expected) in [
        (sin(turn(1, 8)) + cos(turn(1, 7)), "(√(2 − √2) + 2 cos(π ÷ 7)) ÷ 2"),
        ((n(1) + sq(5)) * sin(turn(7, 5)) / cos(turn(5, 9)), "√(5 + 2 √5) ÷ cos(4 π ÷ 9)"),
        (sin(turn(1, 8)) * cos(n(1)), "√(2 − √2) cos(1) ÷ 2"),
        (tenth() * fifth(1), "√5 − 2"),
    ] {
        assert_eq!(text(&x).as_deref(), Some(expected));
    }
}

/// How many pieces a form has: the factors, the exponents and what is in them. More than 4096 are not kept.
fn pieces(form: &Canon) -> usize {
    let of_term =
        |term: &Term| 1 + term.powers.iter().map(|power| 1 + power.base.inner().map_or(0, pieces)).sum::<usize>();
    form.terms().iter().map(of_term).sum()
}

/// What is made of the form of a number above zero, against digits that never saw that form. What does not come to an end does not get by with
/// that budget.
#[track_caller]
fn check_what_is_made_of(x: &Value, budget: u64) {
    let fuel = &mut Fuel::new(budget);
    let part = |index| ratio(1, index, &mut Fuel::unlimited()).unwrap();
    let one_over = x.real.inv();
    let made: [(_, Real); 6] = [
        (x.canon.inverse(fuel), one_over.clone()),
        (x.canon.power(-2, fuel), one_over.mul(&one_over)),
        (x.canon.power_of_positive(&part(2), fuel), x.real.root(2)),
        (x.canon.power_of_positive(&part(7), fuel), x.real.root(7)),
        (x.canon.ln(fuel), x.real.ln()),
        (
            x.canon.scale(&part(1 << 40), fuel).and_then(|x| x.exp(fuel)),
            (n(1).real.mul(&x.real)).mul(&q(1, 1 << 40).real).exp(),
        ),
    ];
    for (index, (form, real)) in made.into_iter().enumerate() {
        let form = form.unwrap_or_else(|stop| panic!("{stop:?} for number {index} of {} pieces", pieces(&x.canon)));
        if let Some(own) = real_of(&form) {
            let difference = own.add(&real.neg()).sign_within(200, &mut Fuel::new(1 << 32));
            assert_eq!(difference, Ok(None), "number {index} of {} pieces is {form:?}", pieces(&x.canon));
        }
    }
    check_text(x);
}

const PRIMES: [i64; 22] = [3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83];

fn sum(terms: impl Iterator<Item = Value>) -> Value {
    terms.reduce(|a, b| a + b).unwrap()
}

/// The square of such a sum is a power of the sum itself, and what asks for that square again never ends.
#[test]
fn what_is_made_of_a_long_sum_of_nested_roots_comes_to_an_end() {
    for count in [2, 8, 9, 10, 11, 12, 13, 40, 80] {
        check_what_is_made_of(&sum((2..2 + count).map(|a| nested(a, 1, 2))), 1 << 25);
    }
    for count in [7, 8, 9, 10] {
        check_what_is_made_of(&(nested(2, 1, 2) * sum(PRIMES.into_iter().take(count).map(sq))), 1 << 25);
    }
}

/// `√(a + √2)` times so many roots, the first of them after others, and times sums whose product has 2 to the power of `sums` terms.
fn long_term(a: i64, others: usize, roots: usize, sums: usize) -> Value {
    let roots = PRIMES.into_iter().skip(others).take(roots).map(sq);
    let sums = PRIMES.into_iter().take(sums).map(|prime| n(1) + sq(prime));
    roots.chain(sums).fold(nested(a, 1, 2), |product, x| product * x)
}

/// A square that is too long to be kept is no number at all, least of all 1.
#[test]
fn what_is_made_of_a_sum_at_the_limit_is_made_of_that_sum() {
    let most = sum((2..5).map(|a| long_term(a, 6, 11, 6)))
        + long_term(5, 5, 5, 5)
        + long_term(6, 0, 11, 0)
        + long_term(7, 11, 11, 0);
    // With one piece more nothing is left of the form but a power of something without a name.
    for (roots, expected) in [(12, 2), (11, 4096), (10, 4095), (9, 4094), (8, 4093)] {
        let x = most.clone() + long_term(8, 0, roots, 0);
        assert_eq!(pieces(&x.canon), expected);
        check_what_is_made_of(&x, 1 << 30);
    }
}

/// Sums of random size close to every limit there is: 32 terms, whose square has too many pairs, 64 terms, 256 of them, and 4096 pieces.
#[test]
fn what_is_made_of_random_sums_near_a_limit_is_made_of_them() {
    let mut random = Random::new(22);
    let mut near = [0; 4];
    for _ in 0..32 {
        let mut below = |most: usize| random.below(most as u64) as usize;
        let mut x = nested(2 + below(9) as i64, 1, 2);
        // The more roots a term has, the sooner there are too many pieces.
        let (most, roots) = [(28 + below(9), 2), (60 + below(9), 2), (250 + below(7), 2), (256, 11)][below(4)];
        while x.canon.len() < most && pieces(&x.canon) < 4040 {
            let left = (most - x.canon.len()).min((4096 - pieces(&x.canon)) / (roots + 5));
            let sums = below(1 + left.max(1).ilog2().min(6) as usize);
            let roots = roots - below(2);
            x = x + long_term(2 + below(40) as i64, sums + below(PRIMES.len() - sums - roots + 1), roots, sums);
        }
        near[0] += usize::from((28..=36).contains(&x.canon.len()));
        near[1] += usize::from((60..=68).contains(&x.canon.len()));
        near[2] += usize::from((250..=256).contains(&x.canon.len()));
        near[3] += usize::from((4040..=4096).contains(&pieces(&x.canon)));
        check_what_is_made_of(&x, 1 << 30);
    }
    assert!(near.iter().all(|&times| times >= 4), "{near:?}");
}
