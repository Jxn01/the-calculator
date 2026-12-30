//! Random calculations, done twice: by values with their exact forms, and by digits alone. Whatever a form says has to agree with the digits.
//!
//! This guards every rule for rewriting forms, above all its condition: a wrong sign or a wrong quadrant shows up here.
use super::random::Random;
use super::texts::check_text;
use super::value::{n, name, q};
use crate::value::digits::real_of;
use crate::{Fuel, Int, Known, Outcome, Rat, Real, Sign, Stop, Value};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::ops::Range;

/// Two numbers that differ, differ within so many binary digits; those that are the same agree in all of them.
const DIGITS: i64 = 400;

/// A number in three ways.
#[derive(Clone)]
struct Entry {
    value: Value,
    /// Built from the definitions of the functions, without any form.
    digits: Real,
    text: String,
}

type Function = (&'static str, fn(&Value, &mut Fuel) -> Result<Outcome, Stop>, fn(&Real) -> Real);

fn one() -> Real {
    Real::from_rat(Rat::from(Int::ONE))
}

fn minus(a: &Real, b: &Real) -> Real {
    a.add(&b.neg())
}

fn half(x: &Real) -> Real {
    x.mul(&Real::from_rat(q(1, 2).as_rat().unwrap().clone()))
}

fn asin(x: &Real) -> Real {
    x.mul(&minus(&one(), &x.mul(x)).root(2).inv()).atan()
}

const FUNCTIONS: [Function; 15] = [
    ("exp", Value::exp, Real::exp),
    ("ln", Value::ln, Real::ln),
    ("sin", Value::sin, Real::sin),
    ("cos", Value::cos, Real::cos),
    ("tan", Value::tan, |x| x.sin().mul(&x.cos().inv())),
    ("atan", Value::atan, Real::atan),
    ("asin", Value::asin, asin),
    ("acos", Value::acos, |x| minus(&half(&Real::pi()), &asin(x))),
    ("sinh", Value::sinh, |x| half(&minus(&x.exp(), &x.neg().exp()))),
    ("cosh", Value::cosh, |x| half(&x.exp().add(&x.neg().exp()))),
    ("tanh", Value::tanh, |x| minus(&x.exp(), &x.neg().exp()).mul(&x.exp().add(&x.neg().exp()).inv())),
    ("asinh", Value::asinh, |x| x.add(&x.mul(x).add(&one()).root(2)).ln()),
    ("acosh", Value::acosh, |x| x.add(&minus(&x.mul(x), &one()).root(2)).ln()),
    ("atanh", Value::atanh, |x| half(&minus(&one().add(x).ln(), &minus(&one(), x).ln()))),
    ("abs", Value::abs, |x| x.mul(x).root(2)),
];

/// What every pool starts with. The numbers in it say how they came about, in a notation that a Python shell with mpmath can check.
fn leaves(is_algebraic: bool) -> Vec<Entry> {
    let mut leaves = Vec::new();
    for (top, bottom) in [(1, 1), (2, 1), (3, 1), (1, 2), (2, 3), (-1, 1), (5, 1), (-3, 4), (6, 1)] {
        let value = q(top, bottom);
        let digits = Real::from_rat(value.as_rat().unwrap().clone());
        leaves.push(Entry { value, digits, text: format!("(mpf({top})/{bottom})") });
    }
    if !is_algebraic {
        for _ in 0..3 {
            leaves.push(Entry { value: Value::pi(), digits: Real::pi(), text: "pi".into() });
        }
    }
    leaves
}

/// One more number from those in the pool, or none if there is no such number.
fn step(pool: &[Entry], is_algebraic: bool, random: &mut Random) -> Option<Entry> {
    let fuel = &mut Fuel::new(200_000_000);
    let pick = |random: &mut Random| &pool[random.below(pool.len() as u64) as usize];
    let (a, b) = (pick(random), pick(random));
    let (outcome, digits, text) = match random.below(if is_algebraic { 12 } else { 22 }) {
        0 | 1 => (a.value.add(&b.value, fuel), a.digits.add(&b.digits), format!("({} + {})", a.text, b.text)),
        2 | 3 => (a.value.sub(&b.value, fuel), minus(&a.digits, &b.digits), format!("({} - {})", a.text, b.text)),
        4 | 5 => (a.value.mul(&b.value, fuel), a.digits.mul(&b.digits), format!("({} * {})", a.text, b.text)),
        6 | 7 => (a.value.div(&b.value, fuel), a.digits.mul(&b.digits.inv()), format!("({} / {})", a.text, b.text)),
        8 => {
            // Powers with a fraction, of either sign.
            let (top, bottom): (i64, i64) =
                [(1, 3), (2, 1), (3, 1), (-1, 1), (-2, 1), (3, 2), (-1, 2), (2, 3), (-5, 3)][random.below(9) as usize];
            let is_negative = matches!(a.value.sign(fuel), Ok(Known::Yes(Ordering::Less)));
            let base = if is_negative { a.digits.neg() } else { a.digits.clone() };
            let base = if top < 0 { base.inv() } else { base };
            let size = (1..top.unsigned_abs()).fold(base.clone(), |power, _| power.mul(&base)).root(bottom as u32);
            let digits = if is_negative && top % 2 != 0 { size.neg() } else { size };
            (a.value.pow(&q(top, bottom), fuel), digits, format!("power({}, {top}, {bottom})", a.text))
        }
        9 | 10 => (a.value.root(&n(2), fuel), a.digits.root(2), format!("sqrt({})", a.text)),
        11 => {
            let (top, bottom) = (random.below(40) as i64 - 20, 1 + random.below(12) as i64);
            let turn = Value::pi().mul(&q(top, bottom), fuel).ok()?;
            let Outcome::Val(turn) = turn else { return None };
            (turn.cos(fuel), turn.real.cos(), format!("cos(pi*{top}/{bottom})"))
        }
        12 => {
            let digits = a.digits.ln().mul(&b.digits).exp();
            if !matches!(a.value.sign(fuel), Ok(Known::Yes(Ordering::Greater))) {
                return None;
            }
            (a.value.pow(&b.value, fuel), digits, format!("({} ** {})", a.text, b.text))
        }
        _ => {
            let (name, function, by_digits) = FUNCTIONS[random.below(FUNCTIONS.len() as u64) as usize];
            (function(&a.value, fuel), by_digits(&a.digits), format!("{name}({})", a.text))
        }
    };
    let Ok(Outcome::Val(value)) = outcome else { return None };
    // Numbers of an everyday size keep the test quick.
    let size = digits.msb(-40, &mut Fuel::new(100_000_000)).ok()?;
    let is_handy = size.is_none_or(|size| size < 12) && text.len() < 400;
    is_handy.then_some(Entry { value, digits, text })
}

/// What a run has come across, so that a test that checks nothing cannot pass.
#[derive(Default, Debug)]
struct Seen {
    forms: u32,
    fractions: u32,
    texts: u32,
    zeros: u32,
    unknown: u32,
    stopped: u32,
}

fn check(entry: &Entry, seen: &mut Seen) {
    let Entry { value, digits, text } = entry;
    let fuel = &mut Fuel::unlimited();
    let mut shown = |bits| {
        let sign = digits.sign_within(bits, fuel).unwrap();
        sign.map(|sign| if sign == Sign::Negative { Ordering::Less } else { Ordering::Greater })
    };
    if let Some(form) = real_of(&value.canon) {
        let difference = minus(&form, digits).sign_within(DIGITS, &mut Fuel::unlimited()).unwrap();
        assert!(difference.is_none(), "{text} is not {:?}", value.canon);
        seen.forms += 1;
        seen.fractions += u32::from(value.as_rat().is_some());
        // A fraction has replaced the digits, so its text would only be compared with itself.
        seen.texts += u32::from(value.as_rat().is_none() && check_text(value));
    }
    match value.sign(&mut Fuel::new(1_000_000_000)) {
        Ok(Known::Yes(Ordering::Equal)) => {
            assert_eq!(shown(DIGITS), None, "{text} is not zero");
            seen.zeros += 1;
        }
        Ok(Known::Yes(sign)) => {
            assert_eq!(shown(10 * DIGITS), Some(sign), "{text}");
            if let Some(bits) = value.canon.separation(&mut Fuel::unlimited()).unwrap().filter(|&bits| bits < 5000) {
                assert_eq!(shown(bits as i64 + 2), Some(sign), "{text} is smaller than 2^-{bits}");
            }
        }
        Ok(Known::Unknown) => {
            assert_eq!(shown(DIGITS), None, "{text} has a sign");
            seen.unknown += 1;
        }
        Err(_) => seen.stopped += 1,
    }
}

fn run(seeds: Range<u64>, is_algebraic: bool) -> Seen {
    let mut seen = Seen::default();
    for seed in seeds {
        let random = &mut Random::new(seed);
        let mut pool = leaves(is_algebraic);
        for _ in 0..40 {
            let Some(entry) = step(&pool, is_algebraic, random) else { continue };
            check(&entry, &mut seen);
            // Two ways to the same number are what forms are for.
            let is_like =
                |like: &&Entry| minus(&like.digits, &entry.digits).sign_within(80, &mut Fuel::unlimited()) == Ok(None);
            if let Some(like) = pool.iter().rev().find(is_like)
                && let Ok(Outcome::Val(value)) = entry.value.sub(&like.value, &mut Fuel::new(1_000_000_000))
            {
                let digits = minus(&entry.digits, &like.digits);
                let text = format!("({} - {})", entry.text, like.text);
                check(&Entry { value, digits, text }, &mut seen);
            }
            pool.push(entry);
        }
    }
    seen
}

/// Four parts that run side by side.
fn run_part(part: u64, is_algebraic: bool) {
    let seen = run(100 * part..100 * part + 100, is_algebraic);
    assert!(
        seen.forms > 3500 && seen.fractions > 800 && seen.zeros > 500 && seen.texts > 500,
        "too little to test anything: {seen:?}"
    );
    assert!(seen.unknown * 1000 < seen.forms, "too many that nobody can tell: {seen:?}");
    assert!(!is_algebraic || seen.unknown == 0, "{seen:?}");
}

#[test]
fn forms_agree_with_the_digits_1() {
    run_part(0, false);
}

#[test]
fn forms_agree_with_the_digits_2() {
    run_part(1, false);
}

#[test]
fn forms_agree_with_the_digits_3() {
    run_part(2, false);
}

#[test]
fn algebraic_numbers_are_always_settled() {
    run_part(3, true);
}

type Call<'a> = &'a dyn Fn(&mut Fuel) -> Result<Outcome, Stop>;

/// The same calculations with less and less to spend: either the same answer or none.
#[test]
fn a_budget_decides_whether_there_is_an_answer_but_never_which() {
    let mut stopped = 0;
    for seed in 0..40 {
        let random = &mut Random::new(seed);
        let mut pool = leaves(false);
        for _ in 0..25 {
            pool.extend(step(&pool, false, random));
        }
        let (a, b) = (&pool[pool.len() - 1].value, &pool[pool.len() - 2].value);
        let calls: [Call; 6] = [
            &|fuel| a.sub(b, fuel),
            &|fuel| a.mul(b, fuel),
            &|fuel| a.div(b, fuel),
            &|fuel| a.pow(b, fuel),
            &|fuel| a.tan(fuel),
            &|fuel| a.asin(fuel),
        ];
        for (index, call) in calls.iter().enumerate() {
            let whole = call(&mut Fuel::new(1_000_000_000)).map(|outcome| name(&outcome));
            for units in [0, 100, 1000, 10_000] {
                let part = call(&mut Fuel::new(units)).map(|outcome| name(&outcome));
                assert!(
                    part == whole || part == Err(Stop::Budget),
                    "seed {seed}, call {index}, {units} units: {part:?}"
                );
                stopped += usize::from(part.is_err());
            }
        }
    }
    assert!(stopped > 300, "the budgets were too generous to test anything: {stopped}");
}
