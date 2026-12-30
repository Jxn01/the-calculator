//! One number that was reached in two ways, by other powers of the same sums.
use super::random::Random;
use super::value::{abs, asin, atan, cos, exp, is_zero, ln, n, pi, pow, q, root, same, sin, sq, sqrt};
use crate::value::zeros::is_hidden_zero;
use crate::{Canon, Fuel, Known, Outcome, Stop, Value};
use alloc::vec::Vec;

fn e() -> Value {
    exp(n(1))
}

/// `√2 + ln 6` and others, where one is under a root.
fn sum(random: &mut Random) -> Value {
    let piece = |random: &mut Random| match random.below(8) {
        0 => n(2),
        1 => q(1, 3),
        2 => sq(2),
        3 => sq(5),
        4 => pi(),
        5 => e(),
        6 => ln(n(5)),
        _ => ln(n(6)),
    };
    let (a, b, c) = (piece(random), piece(random), piece(random));
    match random.below(4) {
        0 => a + b,
        1 => a + sqrt(b + c),
        2 => a - sqrt(b + c),
        _ => a + root(3, b + c),
    }
}

/// `x^a · y^b`, one multiplication after another in some order.
fn product(random: &mut Random, parts: &[(&Value, u64)]) -> Value {
    let mut factors = Vec::new();
    for &(x, mut times) in parts {
        while times > 0 {
            let part = 1 + random.below(times);
            factors.push(pow(x.clone(), n(part as i64)));
            times -= part;
        }
    }
    let mut result = n(1);
    while !factors.is_empty() {
        let next = random.below(factors.len() as u64) as usize;
        result = result * factors.swap_remove(next);
    }
    result
}

const FUNCTIONS: [fn(Value) -> Value; 8] =
    [|x| x, cos, sin, atan, exp, |x| ln(abs(x)), |x| sqrt(abs(x)), |x| asin(x / n(1_000_000_000))];

#[test]
fn the_way_to_a_power_makes_no_difference() {
    let x = sq(2) + ln(n(6));
    same(pow(x.clone(), n(5)) * pow(x.clone(), n(5)) * pow(x.clone(), n(5)), pow(x, n(15)));
    let x = ln(n(6)) + sqrt(pi() + n(4));
    same(pow(x.clone(), n(6)) * x.clone(), pow(x, n(7)));
    let x = n(2) + pi();
    same(cos(pow(x.clone(), n(5)) / (pow(x.clone(), n(6)) * pow(x.clone(), n(5)))), cos(n(1) / pow(x, n(6))));
    let x = e() + sqrt(e() + n(2));
    same(cos(pow(x.clone(), n(3)) / x.clone()), cos(pow(x, n(2))));
}

/// `x^a · x^b = x^(a + b)`, `x^a ÷ x^b = x^(a − b)`, `(x^a)^b = x^(a b)` and `(x y)^a = x^a · y^a`, bare and in functions, and never what is only
/// close to that.
#[test]
fn powers_follow_their_laws_in_every_function() {
    let (mut found, mut all) = (0, 0);
    for seed in 0..100 {
        let random = &mut Random::new(seed);
        let (x, y) = (sum(random), sum(random));
        if [&x, &y].iter().any(|sum| is_zero(sum) == Known::Yes(true)) {
            continue;
        }
        let (a, b, c) = (1 + random.below(8), random.below(5), random.below(4));
        let (left, right) = if seed % 4 == 0 {
            (pow(pow(x.clone(), n(a as i64)), n(b as i64)), product(random, &[(&x, a * b)]))
        } else {
            let left = product(random, &[(&x, a + b), (&y, c)]) / product(random, &[(&x, b), (&y, c)]);
            (left, pow(x, n(a as i64)))
        };
        let f = FUNCTIONS[random.below(FUNCTIONS.len() as u64) as usize];
        let little = pow(n(10), n(-(random.below(1500) as i64) - 20));
        let near = f(left.clone()) - f(right.clone() + little);
        assert_ne!(near.is_zero(&mut Fuel::new(1 << 29)), Ok(Known::Yes(true)), "seed {seed}");
        all += 1;
        match (f(left) - f(right)).is_zero(&mut Fuel::new(1 << 29)) {
            Ok(Known::Yes(true)) => found += 1,
            other => assert_ne!(other, Ok(Known::Yes(false)), "seed {seed}"),
        }
    }
    assert!(found * 100 >= all * 95, "{found} of {all}");
}

/// `x` twice, with the same value and in two forms.
fn twins() -> (Value, Value) {
    let (x, y) = (e() + sqrt(e() + n(2)), sq(7) + sqrt(sq(5) + pi()));
    let twin = pow(y.clone(), n(3)) * pow(x.clone(), n(7)) / (pow(x.clone(), n(3)) * pow(y, n(3)));
    let x = pow(x, n(4));
    assert_ne!(x.canon, twin.canon);
    (x, twin)
}

/// The same number, whose form does not show it.
fn hidden(x: &Value) -> Value {
    let y = sq(7) + sqrt(sq(5) + pi());
    let twin = pow(y.clone(), n(3)) * pow(x.clone(), n(7)) / (pow(x.clone(), n(6)) * pow(y, n(3)));
    assert_ne!(x.canon, twin.canon);
    twin
}

fn is_found(form: &Canon) -> bool {
    is_hidden_zero(form, &mut Fuel::unlimited()).unwrap_or(false)
}

/// Every way to find a zero, with a number that is one and one that only looks like it. Digits would show most of the others, so it is asked
/// for the forms alone.
#[test]
fn a_hidden_zero_is_told_from_what_looks_like_one() {
    let (x, y) = twins();
    let little = || pow(n(10), n(-1200));
    let shared = |of| {
        let (p, q) = (n(8209), n(8219));
        (root(of, pow(p.clone(), n(of - 1)) * q.clone()) * root(of, p.clone()) - p * root(of, q)) * pi()
    };
    let nested = || (sqrt(n(2) + sq(2)) * sqrt(n(3) + sq(2)) - sqrt(n(8) + n(5) * sq(2))) * pi();
    let turn = |quarters| q(quarters, 2) * pi();
    let zeros = [
        x.clone() - y.clone(),
        // One argument for the other, and for a known one
        cos(x.clone()) - cos(y.clone()),
        // The π in the factor is no part of a turn.
        atan(pi() / n(4)) * cos(x.clone()) - atan(pi() / n(4)) * cos(y.clone()),
        sin(x.clone()) - sin(y.clone()),
        sin(x.clone()) + sin(n(0) - y.clone()),
        cos(x.clone() + turn(1)) + sin(y.clone()),
        sin(x.clone() + turn(3)) + cos(y.clone()),
        cos(x.clone() + q(1, 3) * pi()) - cos(y.clone() + q(1, 3) * pi()),
        cos(x.clone() + q(1, 8) * pi()) - cos(y.clone() + q(1, 8) * pi()),
        atan(x.clone()) - atan(y.clone()),
        atan(x.clone()) + atan(n(0) - y.clone()),
        asin(x.clone() / n(1000)) - asin(y.clone() / n(1000)),
        exp(x.clone()) - exp(y.clone()),
        exp(x.clone()) * exp(n(0) - y.clone()) - n(1),
        sin(x.clone() - y.clone()),
        cos(x.clone() - y.clone()) - n(1),
        ln(n(1) + x.clone() - y.clone()),
        // Three terms and more, of which no two alone are zero
        exp(x.clone() - y.clone()) + exp(y.clone() - x.clone()) - n(2),
        exp(n(1) + x.clone() - y.clone()) - exp(y.clone() - x.clone() - n(1)) - e() + exp(n(-1)),
        // Neither power of e can be divided out.
        exp(x.clone()) - exp(y.clone()) + cos(x.clone()) - cos(y.clone()),
        // Sums of logarithms
        ln(x.clone()) - ln(y.clone()),
        q(1, 3) * ln(x.clone()) + q(2, 3) * ln(y.clone()) - ln(x.clone()),
        ln(x.clone() * exp(sq(2))) - ln(y.clone()) - sq(2),
        // Powers of e that differ by a factor outside
        exp(x.clone() + ln(n(3)) * n(2)) - n(9) * exp(y.clone()),
        // The exponent is a logarithm that does not show.
        exp(hidden(&(ln(n(2)) + e()))) - n(2) * exp(e()),
        // Roots, also with other numbers beside them
        sqrt(x.clone()) - sqrt(y.clone()),
        root(3, x.clone()) - root(3, y.clone()),
        sqrt(n(1) + x.clone()) * pi() - sqrt((n(1) + y.clone()) * pi() * pi()),
        // Two roots with a prime number in common that is too large to be found
        shared(2),
        shared(3),
        // Two pairs of them, where the logarithm of a quotient says nothing
        (sqrt(n(8209 * 8219)) + sqrt(n(8209 * 8233))) / sqrt(n(8209)) * pi() - (sqrt(n(8219)) + sqrt(n(8233))) * pi(),
        exp(shared(2)) - n(1),
        // Roots of sums that go together
        nested(),
        cos(nested()) - n(1),
    ];
    for (index, zero) in zeros.iter().enumerate() {
        assert!(is_found(&zero.canon), "zero {index}");
    }
    let others = [
        x.clone() + y.clone(),
        x.clone() - y.clone() + little(),
        cos(x.clone()) + cos(y.clone()),
        cos(x.clone()) - sin(y.clone()),
        sin(x.clone()) + sin(y.clone()),
        sin(x.clone()) - sin(n(0) - y.clone()),
        cos(x.clone() + turn(1)) - sin(y.clone()),
        sin(x.clone() + turn(3)) - cos(y.clone()),
        cos(x.clone() + q(1, 3) * pi()) - cos(y.clone() - q(1, 3) * pi()),
        cos(x.clone() + little()) - cos(y.clone()),
        cos(x.clone()) - cos(y.clone() + q(1, 8) * pi()),
        cos(x.clone() + q(1, 8) * pi() + pow(n(10), n(-30))) - cos(y.clone() + q(1, 8) * pi()),
        cos(x.clone() + pow(n(10), n(-30))) - cos(y.clone()),
        sin(x.clone() + q(1, 12) * pi()) - sin(y.clone() + q(1, 12) * pi() + pow(n(10), n(-20))),
        sin(x.clone() + turn(1) + pow(n(10), n(-40))) - cos(y.clone()),
        atan(x.clone()) + atan(y.clone()),
        atan(x.clone()) - atan(n(0) - y.clone()),
        asin(x.clone() / n(1000)) + asin(y.clone() / n(1000)),
        exp(x.clone()) - exp(n(0) - y.clone()),
        exp(x.clone()) + exp(y.clone()),
        exp(x.clone() - y.clone()) + exp(y.clone() - x.clone()) - n(1),
        exp(x.clone() - y.clone() + little()) + exp(y.clone() - x.clone()) - n(2),
        exp(n(1) + x.clone() - y.clone()) - exp(y.clone() - x.clone() - n(1)) - e() - exp(n(-1)),
        exp(x.clone()) - exp(n(0) - y.clone()) + cos(x.clone()) - cos(y.clone()),
        exp(hidden(&(ln(n(2)) + e()))) - n(3) * exp(e()),
        exp(hidden(&(ln(n(2)) + e()))) - n(2) * exp(e()) + little(),
        cos(x.clone() - y.clone()) + n(1),
        cos(x.clone() - y.clone()),
        ln(n(2) + x.clone() - y.clone()),
        ln(x.clone()) + ln(y.clone()),
        ln(x.clone()) - ln(y.clone()) + little(),
        q(1, 3) * ln(x.clone()) + q(1, 3) * ln(y.clone()) - ln(x.clone()),
        exp(x.clone() + ln(n(3)) * n(2)) + n(9) * exp(y.clone()),
        exp(x.clone() + ln(n(3)) * n(2)) - n(8) * exp(y.clone()),
        // Their squares are the same.
        sqrt(x.clone()) + sqrt(y.clone()),
        n(0) - sqrt(x.clone()) - sqrt(y.clone()),
        root(3, x.clone()) + root(3, y.clone()),
        sqrt(x.clone()) - sqrt(y.clone()) + little(),
        shared(2) + little(),
        shared(3) + little(),
        nested() + little(),
        exp(nested()) - n(1) + little(),
    ];
    for (index, other) in others.iter().enumerate() {
        assert!(!is_found(&other.canon), "other {index}");
    }
}

/// The form of `cos(2 + π/2)` is that of `−sin 2`, but not where the quarter turn does not show.
#[test]
fn a_quarter_turn_that_does_not_show_is_found() {
    for (quarters, cos_is, sin_is) in [(1, n(0) - sin(n(2)), cos(n(2))), (-1, sin(n(2)), n(0) - cos(n(2)))] {
        let angle = hidden(&(n(2) + q(quarters, 2) * pi()));
        for (x, simple) in [(cos(angle.clone()), cos_is), (sin(angle), sin_is)] {
            assert!(is_found(&(x.clone() - simple.clone()).canon), "{quarters}");
            assert!(!is_found(&(x + simple).canon), "{quarters}");
        }
    }
}

/// Which of the two signs an angle is written with depends on its form.
#[test]
fn an_angle_is_known_with_either_sign() {
    for x in [e() - ln(n(2)), ln(n(2)) - e(), sq(2) - pi() * ln(n(3)), pi() * ln(n(3)) - sq(2), n(1) - e(), e() - n(1)]
    {
        let twin = hidden(&x);
        assert!(is_found(&(sin(x.clone()) - sin(twin.clone())).canon));
        assert!(is_found(&(atan(x.clone()) - atan(twin.clone())).canon));
        assert!(!is_found(&(sin(x.clone()) + sin(twin.clone())).canon));
        assert!(!is_found(&(atan(x) + atan(twin)).canon));
    }
}

/// The form does not show that this is zero, so its sign has to.
#[test]
fn powers_of_a_hidden_zero() {
    let (x, y) = twins();
    let zero = cos(x) - cos(y);
    assert!(!zero.canon.is_zero());
    let power = |exponent: Value| zero.pow(&exponent, &mut Fuel::unlimited()).unwrap();
    for exponent in [q(1, 2), sq(2)] {
        let Outcome::Val(root) = power(exponent) else { panic!("a power of zero") };
        assert!(root.canon.is_zero());
    }
    for exponent in [n(-1), q(-1, 2), q(-1, 3), n(0) - sq(2)] {
        assert!(matches!(power(exponent), Outcome::Undefined));
    }
}

/// Clearing this form costs more than its digits do. Fuel that does not last for both is too little, and never an answer that more would change.
#[test]
fn a_search_that_takes_all_the_fuel_is_no_answer() {
    let x = pi() + e() + sq(2) + ln(n(3));
    let over = |little: Value| pow(x.clone(), n(9)) / (pow(x.clone(), n(4)) + n(1) + little);
    let near = over(q(1, 1_000_000_000_000_000)) - over(q(1, 1_000_000_000_000_001));
    let fuel = &mut Fuel::new(1 << 40);
    near.canon.cleared(fuel).unwrap();
    let cost = (1 << 40) - fuel.left();
    assert!(cost < 1 << 26, "{cost}");
    assert_eq!(near.is_zero(&mut Fuel::new(cost)), Err(Stop::Budget));
    assert_eq!(near.is_zero(&mut Fuel::new(2 * cost)), Ok(Known::Yes(false)));
}

/// Clearing a form loses no fraction, and only what is not zero or makes no difference.
#[test]
fn what_is_cleared_is_zero_only_with_the_number() {
    let cleared = |x: Value| x.canon.cleared(&mut Fuel::unlimited()).unwrap();
    assert_eq!(cleared(n(3)), Canon::whole(3));
    assert_eq!(cleared(n(0)), Canon::whole(0));
    let x = n(2) + sqrt(n(1) + pi());
    for exponent in [q(1, 2), n(1), q(-1, 2), n(-3), n(20), n(-20)] {
        let power = pow(x.clone(), exponent);
        assert!(!cleared(power.clone()).is_zero());
        assert!(!cleared(power.clone() * pi() - power).is_zero());
    }
}
