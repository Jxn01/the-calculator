//! When two numbers are the same, when they are not, and when nobody here can tell.
use crate::value::digits::real_of;
use crate::value::is_one_number;
use crate::{Fuel, Int, Known, Outcome, Rat, Stop, Value};
use alloc::string::ToString;
use core::cmp::Ordering;

pub fn q(top: i64, bottom: i64) -> Value {
    Rat::new(Int::from_i64(top), Int::from_i64(bottom), &mut Fuel::unlimited()).unwrap().unwrap().into()
}

pub fn n(value: i64) -> Value {
    q(value, 1)
}

pub fn pi() -> Value {
    Value::pi()
}

pub fn val(outcome: Result<Outcome, Stop>) -> Value {
    match outcome {
        Ok(Outcome::Val(value)) => value,
        other => panic!("no value but {}", name(&other.unwrap())),
    }
}

pub fn name(outcome: &Outcome) -> &'static str {
    match outcome {
        Outcome::Val(_) => "Val",
        Outcome::Undefined => "Undefined",
        Outcome::CantTell => "CantTell",
        Outcome::NotReal => "NotReal",
        Outcome::NotBuilt => "NotBuilt",
    }
}

macro_rules! operators {
    ($($name:ident $method:ident $of:ident),*) => {$(
        impl core::ops::$name for Value {
            type Output = Value;
            fn $method(self, other: Value) -> Value {
                val(Value::$of(&self, &other, &mut Fuel::unlimited()))
            }
        }
    )*};
}
operators!(Add add add, Sub sub sub, Mul mul mul, Div div div);

macro_rules! functions {
    ($($name:ident),*) => {$(
        pub fn $name(x: Value) -> Value {
            val(x.$name(&mut Fuel::unlimited()))
        }
    )*};
}
functions!(exp, ln, sin, cos, tan, asin, acos, atan, sinh, cosh, tanh, asinh, acosh, atanh, fact, abs);

pub fn pow(x: Value, y: Value) -> Value {
    val(x.pow(&y, &mut Fuel::unlimited()))
}

pub fn root(index: i64, x: Value) -> Value {
    val(x.root(&n(index), &mut Fuel::unlimited()))
}

pub fn sqrt(x: Value) -> Value {
    root(2, x)
}

pub fn sq(value: i64) -> Value {
    sqrt(n(value))
}

pub fn is_zero(x: &Value) -> Known<bool> {
    x.is_zero(&mut Fuel::unlimited()).unwrap()
}

#[track_caller]
pub fn same(a: Value, b: Value) {
    assert_eq!(is_zero(&(a - b)), Known::Yes(true));
}

/// The same, and seen by the form alone.
#[track_caller]
pub fn same_form(a: Value, b: Value) {
    assert_eq!(a.canon, b.canon);
    same(a, b);
}

#[track_caller]
pub fn not_same(a: Value, b: Value) {
    assert_eq!(is_zero(&(a - b)), Known::Yes(false));
}

#[test]
fn equal_numbers_are_found_to_be_equal() {
    same_form((sq(2) + n(1)) * (sq(2) - n(1)), n(1));
    same_form(sqrt(n(3) + n(2) * sq(2)), n(1) + sq(2));
    same_form(sin(n(1)) * sin(n(1)) + cos(n(1)) * cos(n(1)), n(1));
    same_form(pow(sin(n(1)), n(2)) + pow(cos(n(1)), n(2)), n(1));
    same_form(cos(n(2)), n(1) - n(2) * pow(sin(n(1)), n(2)));
    same_form(sin(pi() / n(6)), q(1, 2));
    same(cos(pi() / n(7)) - cos(n(2) * pi() / n(7)) + cos(n(3) * pi() / n(7)), q(1, 2));
    same_form(ln(n(8)) / ln(n(2)), n(3));
    same_form(exp(ln(n(5))), n(5));
    same_form(n(4) * atan(n(1)), pi());
    same_form(root(3, n(-8)), n(-2));
    same_form(pow(n(0), n(0)), n(1));
    same_form(sq(2) * sq(3), sq(6));
}

#[test]
fn different_numbers_are_found_to_be_different() {
    not_same(exp(pi() * sq(163)), n(262_537_412_640_768_744));
    not_same(sq(2) + sq(3), sqrt(q(98_989_794_855_663, 10_000_000_000_000)));
    not_same(q(355, 113), pi());
}

#[test]
fn what_no_rule_covers_is_unknown_and_never_a_no() {
    let hidden_zero = hidden_zero();
    assert_eq!(is_zero(&hidden_zero), Known::Unknown);
    assert_eq!(hidden_zero.sign(&mut Fuel::unlimited()), Ok(Known::Unknown));
    let outcomes = |x: &Value, fuel: &mut Fuel| {
        [
            n(1).div(x, fuel),
            x.ln(fuel),
            x.root(&n(2), fuel),
            x.pow(&n(-1), fuel),
            x.pow(&sq(2), fuel),
            n(-2).pow(&(x.clone() + q(1, 3)), fuel),
            (n(1) + x.clone()).asin(fuel),
            (n(1) + x.clone()).acosh(fuel),
            (n(1) + x.clone()).atanh(fuel),
            (n(3) + x.clone()).fact(fuel),
            (n(3) + x.clone()).rem(&n(3), fuel),
            n(2).log(&(n(1) + x.clone()), fuel),
        ]
    };
    for (index, outcome) in outcomes(&hidden_zero, &mut Fuel::unlimited()).into_iter().enumerate() {
        assert_eq!(name(&outcome.unwrap()), "CantTell", "number {index}");
    }
    // These have a value all the same.
    for x in [abs(hidden_zero.clone()), exp(hidden_zero.clone()), root(3, n(1) + hidden_zero.clone())] {
        assert!(x.real.approx(10, &mut Fuel::unlimited()).is_ok());
    }
    assert_eq!(is_zero(&(hidden_zero.clone() - hidden_zero)), Known::Yes(true));
}

#[test]
fn what_has_no_value_says_why() {
    let fuel = &mut Fuel::unlimited();
    let cases = [
        ("1/0", n(1).div(&n(0), fuel), "Undefined"),
        ("0/0", n(0).div(&n(0), fuel), "Undefined"),
        ("ln 0", n(0).ln(fuel), "Undefined"),
        ("tan(pi/2)", (pi() / n(2)).tan(fuel), "Undefined"),
        ("tan(-7pi/2)", (n(-7) * pi() / n(2)).tan(fuel), "Undefined"),
        ("0^-1", n(0).pow(&n(-1), fuel), "Undefined"),
        ("0^(-1/3)", n(0).pow(&q(-1, 3), fuel), "Undefined"),
        ("0^-sqrt2", n(0).pow(&(n(0) - sq(2)), fuel), "Undefined"),
        ("0th root", n(5).root(&n(0), fuel), "Undefined"),
        ("(-1)!", n(-1).fact(fuel), "Undefined"),
        ("log_1 5", n(5).log(&n(1), fuel), "Undefined"),
        ("atanh 1", n(1).atanh(fuel), "Undefined"),
        ("5 mod 0", n(5).rem(&n(0), fuel), "Undefined"),
        ("1/(1 - x/x)", n(1).div(&(n(1) - pi() / pi()), fuel), "Undefined"),
        ("sqrt -1", n(-1).root(&n(2), fuel), "NotReal"),
        ("(-8)^(1/6)", n(-8).pow(&q(1, 6), fuel), "NotReal"),
        ("(-2)^sqrt2", n(-2).pow(&sq(2), fuel), "NotReal"),
        ("(-2)^pi", n(-2).pow(&pi(), fuel), "NotReal"),
        ("ln -1", n(-1).ln(fuel), "NotReal"),
        ("log_-2 8", n(8).log(&n(-2), fuel), "NotReal"),
        ("asin 2", n(2).asin(fuel), "NotReal"),
        ("acos -pi", (n(0) - pi()).acos(fuel), "NotReal"),
        ("acosh 1/2", q(1, 2).acosh(fuel), "NotReal"),
        ("atanh -2", n(-2).atanh(fuel), "NotReal"),
        ("(1/2)!", q(1, 2).fact(fuel), "NotBuilt"),
        ("pi!", pi().fact(fuel), "NotBuilt"),
    ];
    for (entry, outcome, expected) in cases {
        assert_eq!(name(&outcome.unwrap()), expected, "{entry}");
    }
}

#[test]
fn short_forms_can_be_shown() {
    let cases = [
        (n(1) / (sq(2) - n(1)), "1 + √2"),
        (n(1) / sq(2), "√2 ÷ 2"),
        (atan(n(1)), "π ÷ 4"),
        (atan(q(1, 2)) + atan(q(1, 3)) + sq(2), "(4 √2 + π) ÷ 4"),
        (n(1) / n(3), "1/3"),
        (ln(n(9)), "2 ln(3)"),
        (acos(q(-1, 2)), "2 π ÷ 3"),
        (sinh(ln(n(3))), "4/3"),
        // Too long to be written out.
        (pow(sq(2), n(-1_000_000_001)), "1 ÷ 2^(1000000001/2)"),
        (pow(n(6), n(-1_000_000_000)) * sq(2) * exp(pi()), "√2 e^π ÷ (2^1000000000 × 3^1000000000)"),
        (sq(2) + pow(n(9), n(-387_420_489)), "√2 + 3^(−774840978)"),
        (n(1) - pow(q(2, 7), n(1_000_000_000)), "1 − 2^1000000000 × 7^(−1000000000)"),
    ];
    for (value, text) in cases {
        assert_eq!(value.exact().unwrap().to_string(), text);
    }
    for value in [sq(2) + sq(3) + sq(5) + sq(7) + sq(11), atan(n(2)), root(5, n(1) + pi())] {
        assert_eq!(value.exact(), None);
    }
}

#[test]
fn powers_and_roots_follow_the_real_ones() {
    same_form(pow(n(-8), q(1, 3)), n(-2));
    same_form(pow(n(-8), q(2, 3)), n(4));
    same_form(pow(n(-8), q(-1, 3)), q(-1, 2));
    same_form(root(-3, n(-8)), q(-1, 2));
    same_form(pow(pow(n(2), sq(2)), sq(2)), n(4));
    same_form(pow(n(9), q(-3, 2)), q(1, 27));
    same_form(pow(n(0), sq(2)), n(0));
    same_form(pow(n(1), pi()), n(1));
    same_form(root(4, n(17) + n(12) * sq(2)), n(1) + sq(2));
    // The exponent is a whole number, though its form does not show it.
    let three = n(6) * (cos(pi() / n(7)) - cos(n(2) * pi() / n(7)) + cos(n(3) * pi() / n(7)));
    same_form(pow(n(-2), three.clone()), n(-8));
    same_form(fact(three), n(6));
    same_form(sqrt(n(1) - pow(sin(n(1)), n(2))), cos(n(1)));
    same_form(sqrt(n(1) - pow(sin(n(2)), n(2))), n(0) - cos(n(2)));
    same_form(sqrt(pow(sin(n(4)), n(2))), abs(sin(n(4))));
}

#[test]
fn angles_find_their_way_back() {
    for (top, bottom) in [(1, 6), (-1, 4), (2, 5), (3, 8), (1, 10), (5, 12), (-3, 7), (11, 24)] {
        let angle = pi() * q(top, bottom);
        same_form(atan(tan(angle.clone())), angle.clone());
        same_form(asin(sin(angle.clone())), angle.clone());
        same_form(acos(cos(angle.clone())), abs(angle));
    }
    same_form(asin(sin(n(1))), n(1));
    same_form(asin(sin(n(2))), pi() - n(2));
    same_form(asin(sin(n(-5))), n(2) * pi() - n(5));
    same_form(acos(cos(n(5))), n(2) * pi() - n(5));
    same_form(acos(n(0) - cos(n(1))), pi() - n(1));
    same_form(atan(tan(n(4))), n(4) - pi());
    same_form(atan(n(1) / tan(n(1))), pi() / n(2) - n(1));
    same_form(asin(q(1, 3)) + acos(q(1, 3)), pi() / n(2));
    same_form(atan(n(3)) + atan(q(1, 3)), pi() / n(2));
    same_form(atan(pi()) + atan(n(1) / pi()), pi() / n(2));
    same_form(atan(n(0) - pi()), n(0) - atan(pi()));
    same_form(acos(q(1, 3)), atan(n(2) * sq(2)));
    same_form(sin(asin(n(1) / pi())), n(1) / pi());
    same_form(cos(n(2) * acos(q(1, 5))), q(-23, 25));
}

pub fn e_to(exponent: i64) -> Value {
    exp(n(exponent))
}

/// `2 atan(√2) + atan(2√2) − π`, which is zero, and nobody here can tell.
pub fn hidden_zero() -> Value {
    n(2) * atan(sq(2)) + atan(n(2) * sq(2)) - pi()
}

/// `(1 − √2)^3200` as `p − q √2`, without its form: about 10^−1225, and nothing in it tells how small it is.
pub fn unseen() -> Value {
    let (mut p, mut q) = (Int::ONE, Int::ZERO);
    for _ in 0..3200 {
        (p, q) = (p.add(&q).add(&q), p.add(&q));
    }
    (Value::from(p) - Value::from(q) * sq(2)).real.into()
}

/// The form stands for the same number as the digits.
#[track_caller]
pub fn agrees(x: &Value) {
    let form = real_of(&x.canon).expect("a form");
    assert_eq!(form.add(&x.real.neg()).sign_within(200, &mut Fuel::new(100_000_000)), Ok(None), "{:?}", x.canon);
}

#[test]
fn angles_that_are_nearly_simple_are_not_taken_for_simple_ones() {
    let little = pow(n(10), n(-30));
    for (angle, exact) in [
        (atan(n(1) + little.clone()), pi() / n(4)),
        (asin(q(1, 2) + little.clone()), pi() / n(6)),
        (acos(little.clone()), pi() / n(2)),
        (atan(sq(3) - little.clone()), pi() / n(3)),
    ] {
        agrees(&angle);
        not_same(angle, exact);
    }
    // Close to a quarter turn the digits have to say clearly on which side.
    for distance in [q(1, 1_000_000), pow(n(10), n(-15)), little] {
        for near in [pi() / n(2) - distance.clone(), pi() / n(2) + distance.clone(), n(3) * pi() / n(2) - distance] {
            agrees(&atan(tan(near.clone())));
            agrees(&asin(sin(near)));
        }
    }
}

/// Every value made in these tests is looked at in this way.
#[test]
fn a_form_with_the_digits_of_another_number_is_noticed() {
    for x in [pi(), pi() / n(8), cos(n(1)), sq(2) - q(7, 5), pow(n(10), n(-200)) * pi(), pow(n(7), n(300)) * sq(2)] {
        assert!(is_one_number(&x.canon, &x.real));
        for places in [1, 16, 30, 80] {
            let near = x.clone() * (n(1) + pow(n(10), n(-places)));
            assert!(!is_one_number(&x.canon, &near.real), "{places}");
        }
    }
}

/// Tests would see other digits than everybody else if the comparison left some behind.
#[test]
fn the_comparison_leaves_nothing_behind() {
    let x = exp(pow(n(10), n(-1000))) - n(1);
    assert!(is_one_number(&x.canon, &x.real));
    assert_eq!(x.real.sign_at_first_look(&mut Fuel::unlimited()), Ok(None));
}

/// What is left where terms cancel gets its digits from the form, so they are compared with those of the two numbers before.
#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "two numbers")]
fn wrong_digits_are_noticed_even_if_they_are_replaced() {
    let wrong = Value { real: sq(5).real, ..sq(2) + sq(3) };
    drop(wrong - sq(3));
}

/// Written out these would have hundreds of millions of digits.
#[test]
fn a_power_has_a_sign_however_long_it_is() {
    let billion = 1_000_000_000;
    let below_zero = || n(1) - sq(2);
    let cases = [
        ("a root", sq(2), -billion, Ordering::Greater),
        ("a root and a factor", n(3) * sq(2), -billion - 1, Ordering::Greater),
        ("a sum", sq(2) - q(7, 5), billion, Ordering::Greater),
        ("an odd power", below_zero(), billion + 1, Ordering::Less),
        ("an even one", below_zero(), billion, Ordering::Greater),
        ("an odd one below 1", below_zero(), -billion - 1, Ordering::Less),
        ("where much cancels", n(1) - tanh(n(100)), billion, Ordering::Greater),
        ("a function", sin(n(3)), billion, Ordering::Greater),
    ];
    for (name, base, exponent, sign) in cases {
        let fuel = &mut Fuel::new(1 << 22);
        let Ok(Outcome::Val(power)) = base.pow(&n(exponent), fuel) else { panic!("{name}") };
        assert_eq!(power.sign(fuel), Ok(Known::Yes(sign)), "{name}");
        assert!(power.real.msb(i64::MIN, fuel).unwrap().is_some_and(|place| place.abs() > billion / 4), "{name}");
    }
    let nobody_knows = pow(hidden_zero(), n(billion));
    assert_eq!(nobody_knows.sign(&mut Fuel::new(1 << 28)), Ok(Known::Unknown));
}

#[test]
fn a_product_of_roots_is_the_root_of_a_fraction() {
    let root_of = |x: Value| x.as_root(&mut Fuel::unlimited()).unwrap();
    let cases = [
        (sq(2), n(2), 2),
        (n(3) * sq(2), n(18), 2),
        (n(0) - root(3, n(2)), n(-2), 3),
        (sq(2) * root(3, q(3, 5)), q(72, 25), 6),
        (n(1) / root(4, n(8)), q(1, 8), 4),
    ];
    for (x, power, index) in cases {
        assert_eq!(root_of(x), Some((power.as_shared().unwrap().clone(), index)));
    }
    for x in [n(2), q(1, 3), sq(2) + sq(3), pi(), sqrt(pi()), sq(2) * pi(), hidden_zero()] {
        assert_eq!(root_of(x), None);
    }
}

#[test]
fn even_powers_say_nothing_about_the_sign_of_their_base() {
    for x in [pi() - n(4), pi() - n(3), n(4) - pi(), ln(pi() / n(4)), ln(pi() / n(3)), ln(n(4) / pi())] {
        let square = pow(x.clone(), n(-2));
        for y in [pow(square.clone(), q(1, 3)), sqrt(square.clone()), ln(square.clone()), pow(square, q(3, 4))] {
            agrees(&y);
        }
        agrees(&ln(pow(x.clone(), n(2))));
        same_form(sqrt(pow(x.clone(), n(2))), abs(x));
    }
}

#[test]
fn hyperbolic_functions_go_through_e() {
    same_form(cosh(n(2)) * cosh(n(2)) - sinh(n(2)) * sinh(n(2)), n(1));
    same(tanh(n(2)), sinh(n(2)) / cosh(n(2)));
    same_form(tanh(ln(n(2))), q(3, 5));
    same_form(asinh(n(1)), ln(n(1) + sq(2)));
    same_form(asinh(n(-1)), ln(sq(2) - n(1)));
    same_form(acosh(n(3)), n(2) * asinh(n(1)));
    same_form(atanh(q(1, 2)), ln(n(3)) / n(2));
    same_form(sinh(asinh(pi())), pi());
    same_form(cosh(acosh(pi())), pi());
    same(tanh(atanh(n(1) / pi())), n(1) / pi());
    same_form(sinh(n(0)) + asinh(n(0)) + tanh(n(0)) + acosh(n(1)), n(0));
}

#[test]
fn remainders_have_the_sign_of_the_divisor() {
    let rem = |a: Value, b: Value| val(a.rem(&b, &mut Fuel::unlimited()));
    same_form(rem(n(7), n(3)), n(1));
    same_form(rem(n(-7), n(3)), n(2));
    same_form(rem(n(7), n(-3)), n(-2));
    same_form(rem(q(11, 2), n(2)), q(3, 2));
    same_form(rem(n(5) * sq(2), sq(2)), n(0));
    same_form(rem(n(10), pi()), n(10) - n(3) * pi());
    same_form(rem(n(-10), pi()), n(4) * pi() - n(10));
    let seven = n(14) * (cos(pi() / n(7)) - cos(n(2) * pi() / n(7)) + cos(n(3) * pi() / n(7)));
    same(rem(seven, n(7)), n(0));
}

#[test]
fn numbers_compare() {
    let sign = |x: Value| x.sign(&mut Fuel::unlimited()).unwrap();
    assert_eq!(sign(pi() - q(22, 7)), Known::Yes(Ordering::Less));
    assert_eq!(sign(pi() - q(355, 113)), Known::Yes(Ordering::Less));
    assert_eq!(sign(pi() - q(333, 106)), Known::Yes(Ordering::Greater));
    assert_eq!(sign(sq(6) - sq(2) * sq(3)), Known::Yes(Ordering::Equal));
}

#[test]
fn numbers_far_too_large_to_write_out_still_have_forms() {
    let large = pow(n(9), n(387_420_489));
    same_form(large.clone() / large.clone(), n(1));
    same_form(ln(large.clone()) / ln(n(3)), n(774_840_978));
    assert_eq!((large.clone() - n(1)).sign(&mut Fuel::new(1_000_000)), Ok(Known::Yes(Ordering::Greater)));
    let leading = large.real.approx(-1_228_090_000, &mut Fuel::new(10_000_000)).unwrap();
    assert!(leading.bits() > 100);
}

/// √2 and 1/3 as digits alone.
fn only_digits() -> [Value; 2] {
    [sq(2).real.into(), q(1, 3).real.into()]
}

#[test]
fn a_number_known_by_its_digits_alone_goes_into_everything() {
    let [root, third] = only_digits();
    not_same(root.clone(), q(7, 5));
    assert_eq!(sin(root.clone()).real.approx(100, &mut Fuel::unlimited()), {
        sin(sq(2)).real.approx(100, &mut Fuel::unlimited())
    });
    same_form(root.clone() - root.clone(), n(0));
    same_form((root.clone() + third.clone()) / (third.clone() + root.clone()), n(1));
    assert!(root.exact().is_none() && third.as_rat().is_none());
}

#[test]
fn a_missing_form_says_nothing() {
    for exponent in only_digits() {
        assert_eq!(name(&n(-8).pow(&exponent, &mut Fuel::unlimited()).unwrap()), "CantTell");
    }
    for (one, other) in only_digits().into_iter().zip(only_digits()) {
        assert_ne!(one.canon, other.canon);
        assert_eq!(is_zero(&(one - other)), Known::Unknown);
    }
}

/// The stack of a worker in a browser is small, and nobody limits how far an entry nests.
#[test]
fn long_calculations_need_little_stack() {
    let work = || {
        let nested: [fn(Value, i64) -> Value; 6] = [
            |x, k| sqrt(x + n(k)),
            |x, k| sin(x + n(k)),
            |x, k| ln(x + n(k + 1)),
            |x, k| atan(x + n(k)),
            |x, k| n(1) / (x + n(k) + pi()),
            |x, k| x + sq(k),
        ];
        for (index, step) in nested.into_iter().enumerate() {
            let x = (1..300).fold(n(0), step);
            let sign = x.sign(&mut Fuel::unlimited()).unwrap();
            assert!(matches!(sign, Known::Yes(Ordering::Less | Ordering::Greater)), "chain {index}");
        }
    };
    std::thread::Builder::new().stack_size(256 << 10).spawn(work).unwrap().join().unwrap();
}
