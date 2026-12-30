//! Every rule for rewriting forms holds under a condition. Here is a number for each of them where the rule would give another number without it.
use super::value::{
    abs, acos, agrees, asin, atan, cos, exp, hidden_zero, is_zero, ln, n, name, not_same, pi, pow, q, root, sin, sq,
    sqrt, tan, unseen,
};
use crate::{Fuel, Known, Real, Sign, Value};

/// Forms stand for the same numbers as the digits, which know nothing of rules.
#[track_caller]
fn all_agree<const N: usize>(numbers: [Value; N]) {
    numbers.iter().for_each(agrees);
}

/// `√(a + b√c)` opens for a fraction `a`, a fraction `b` and a square root of a whole number only.
#[test]
fn only_square_roots_open_a_root() {
    let two = || n(2);
    all_agree([
        sqrt(n(3) + two() * root(3, n(2))),
        sqrt(n(3) + two() * sq(2) * sqrt(pi())),
        sqrt(n(3) * sq(2) + sq(5)),
        sqrt(n(3) * pi() + two() * sq(2)),
        sqrt(n(3) - two() * sq(2)),
        sqrt(two() * sq(3) - n(3)),
        sqrt(n(3) + n(3) * sq(2)),
    ]);
    not_same(sqrt(n(3) + two() * root(3, n(2))), n(1) + sq(2));
}

/// Bases that can be below zero, each with a number that is.
fn below_zero() -> [Value; 9] {
    [
        ln(pi() / n(4)),
        ln(ln(n(2))),
        cos(n(4)),
        sin(n(4)),
        atan(pi() - n(4)),
        atan(n(3) - pi()),
        asin(n(3) - pi()),
        pi() - n(4),
        n(3) - pi(),
    ]
}

#[test]
fn a_base_below_zero_never_gets_a_fraction_as_its_exponent() {
    for x in below_zero() {
        for even in [2, -2, 4] {
            let power = pow(x.clone(), n(even));
            all_agree([sqrt(power.clone()), root(3, power.clone()), ln(power.clone()), pow(power, q(-3, 4))]);
        }
        let minus = n(0) - x.clone();
        all_agree([
            sqrt(minus.clone()),
            ln(minus.clone()),
            root(3, x.clone()),
            pow(x.clone(), q(2, 3)),
            exp(ln(minus)),
        ]);
        for y in below_zero() {
            all_agree([sqrt(x.clone() * y.clone()), ln(x.clone() * y.clone()), ln(x.clone() / y.clone())]);
            all_agree([sqrt(n(0) - x.clone() * pow(y, n(2)))]);
        }
        not_same(sqrt(pow(x.clone(), n(2))), x);
    }
}

#[test]
fn an_unknown_number_may_be_below_zero() {
    let x: Value = Real::from_rat(q(-3, 2).as_rat().unwrap().clone()).into();
    not_same(sqrt(pow(x.clone(), n(2))), x.clone());
    not_same(ln(pow(x.clone(), n(2))), n(1));
    not_same(root(3, pow(x.clone(), n(3))), n(0) - x);
}

#[test]
fn only_a_square_has_a_simple_root() {
    let wave = || cos(n(2));
    all_agree([
        sqrt(n(1) + n(5) * pi() + pi() * pi()),
        sqrt(n(1) - n(2) * pi() + pi() * pi()),
        sqrt(n(4) + n(4) * pi() + pi() * pi()),
        sqrt(n(2) * pi() + pi() * pi() - n(1)),
        sqrt(n(1) + n(2) * pi() - q(1, 4) * pi() * pi()),
        sqrt(pi() + wave()),
        sqrt(n(3) + wave()),
        sqrt(n(3) + n(3) * wave()),
        sqrt(n(3) - n(3) * wave()),
        sqrt(n(3) + n(3) * sin(n(2))),
        sqrt(n(3) - n(3) * cos(n(8))),
        sqrt(n(3) + n(3) * cos(n(8))),
    ]);
}

#[test]
fn an_angle_comes_back_from_its_own_sine_and_tangent_only() {
    // With 1 a wrong angle would be a fraction, which replaces the digits that it is compared with.
    let (one, two) = (|| sq(2), || sq(5));
    all_agree([
        atan(sin(two()) / cos(one())),
        atan(cos(two()) / sin(one())),
        atan(n(2) * tan(one())),
        atan(n(1) / (n(2) * tan(one()))),
        atan(n(0) - tan(one())),
        atan(n(1) / tan(n(0) - one())),
        atan(tan(one()) * tan(one())),
        atan(pow(cos(one()), n(-2)) * sin(one())),
        atan(pow(sin(one()), n(-2)) * cos(one())),
        atan(tan(two())),
        atan(tan(n(5))),
        asin(sin(one()) / n(2)),
        asin(cos(one()) / n(2)),
        asin(n(0) - sin(one())),
        asin(n(0) - cos(two())),
        asin(sin(two())),
        asin(sin(n(4))),
        asin(sin(n(8))),
        acos(cos(n(4))),
        acos(sin(one()) * sin(one())),
    ]);
    not_same(atan(sin(two()) / cos(one())), one());
}

#[test]
fn arcs_have_the_sign_and_the_side_of_their_number() {
    all_agree([
        atan(n(0) - pi()),
        atan(pi()),
        atan(q(-1, 3)),
        atan(n(-3)),
        atan(pi() - n(3)),
        atan(pi() - n(5)),
        asin(q(-1, 3)),
        asin(n(0) - n(1) / pi()),
        acos(q(-1, 3)),
        cos(n(3) * atan(n(-2))),
        sin(n(3) * atan(n(-2))),
        sin(n(-3) * atan(q(1, 2))),
        cos(asin(n(-1) / pi()) + n(1)),
        sin(n(0) - asin(n(1) / pi()) - n(1)),
        sin(n(-2)),
        sin(sq(2) - n(3)),
        cos(sq(2) - n(3)),
    ]);
}

/// Every angle up to two whole turns whose cosine has a value in the table, and some that have none.
#[test]
fn cosines_of_fractions_of_a_turn_are_right() {
    for bottom in [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 15, 20] {
        for top in -2 * bottom..=2 * bottom {
            let angle = pi() * q(top, bottom);
            all_agree([cos(angle.clone()), sin(angle.clone()), cos(angle.clone() + n(1)), sin(angle - n(1))]);
        }
    }
}

#[test]
fn products_of_waves_are_right() {
    let waves =
        [cos(n(1)), sin(n(1)), cos(n(3)), sin(n(3)), cos(sq(2)), sin(sq(2)), cos(pi() / n(7)), cos(n(3) * pi() / n(7))];
    for x in &waves {
        for y in &waves {
            all_agree([x.clone() * y.clone(), x.clone() * x.clone() * y.clone(), x.clone() / y.clone()]);
        }
    }
}

/// A power of a negative number is refused only when its exponent is certainly no fraction with an odd denominator.
#[test]
fn an_exponent_that_may_be_a_fraction_is_left_open() {
    let (p, r, s) = (10_007, 10_009, 10_037);
    let large_roots = sq(p * r) * sq(r * s) - n(r) * sq(p * s);
    let large_logarithms = ln(n(p * r)) - ln(n(p)) - ln(n(r));
    let cosines = cos(pi() / n(7)) - cos(n(2) * pi() / n(7)) + cos(n(3) * pi() / n(7));
    let digits_alone: Value = Real::from_rat(q(1, 3).as_rat().unwrap().clone()).into();
    let open = [
        ("roots of numbers that share a factor", large_roots + q(1, 3)),
        ("e to a hidden zero", exp(hidden_zero())),
        ("e to different numbers", exp(sq(2)) * exp(n(1)) - exp(sq(2) + n(1) + hidden_zero()) + n(1)),
        ("cosines that add up to a fraction", cosines * q(2, 3)),
        ("π and e together", pi() + exp(n(1))),
        ("digits without a form", digits_alone),
    ];
    let power = |exponent: &Value| name(&n(-2).pow(exponent, &mut Fuel::unlimited()).unwrap());
    for (entry, exponent) in open {
        assert_eq!(power(&exponent), "CantTell", "{entry}");
    }
    assert_eq!(power(&(large_logarithms + n(1))), "Val", "logarithms of numbers that share a factor");
    let none = [
        sq(2),
        sq(2) + root(3, n(5)) - n(1),
        pi(),
        sq(2) * pi() * pi() - pi() + sq(3),
        ln(n(2)) * ln(n(2)) + sq(2),
        ln(n(p * r)),
        exp(q(1, 2)) - n(3) * exp(n(2)),
    ];
    for exponent in none {
        assert_eq!(power(&exponent), "NotReal", "{:?}", exponent.canon);
    }
}

/// What is taken out of a denominator is not zero, though nobody could tell.
#[test]
fn nothing_is_divided_by_what_may_be_zero() {
    let hidden = ln(n(1) + n(4) * hidden_zero());
    agrees(&(n(1) / (n(1) + sqrt(n(1) - hidden))));
}

/// Numbers so small that only the form times its denominators decides, and it is not zero.
#[test]
fn a_denominator_multiplies_every_term() {
    let little = pow(n(10), n(-30));
    let bottom = n(1) + pi() * little;
    not_same(pi() / bottom.clone(), pi());
    not_same(pi() / bottom.clone() + n(1) / (n(1) + pi()), pi() + n(1) / (n(1) + pi()));
    not_same(n(1) / bottom.clone() + n(1) / pow(bottom, n(2)), n(2));
}

#[test]
fn sums_cancel_only_against_themselves() {
    let sum = || n(1) + pi() + sq(2);
    all_agree([
        sum() / (n(1) + pi() - sq(2)),
        (n(0) - sum()) / sum(),
        (n(2) * sum() + pi()) / sum(),
        (n(1) + n(2) * pi() + sq(2)) / sum(),
        n(1) / (n(4) - pi()),
        n(1) / (pi() - n(4)),
        n(1) / (sq(2) + pi()),
        n(1) / (sq(5) - n(3)),
        abs(n(1) / (sq(5) - n(3))),
    ]);
}

/// Both are below zero, and too close to it for that to be seen. The first has digits further down, and of the second none can be had.
#[test]
fn a_number_is_not_taken_for_its_size() {
    let tiny: Value = unseen().real.neg().into();
    let twice = abs(tiny.clone()) - tiny;
    assert_eq!(is_zero(&twice), Known::Unknown);
    assert_eq!(twice.real.sign_within(5000, &mut Fuel::unlimited()), Ok(Some(Sign::Positive)));
    let smaller: Value = Value::almost_zero().real.neg().into();
    assert_eq!(is_zero(&(abs(smaller.clone()) - smaller)), Known::Unknown);
}
