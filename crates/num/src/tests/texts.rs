//! Exact forms as text, read back by a small reader that shares nothing with the writer: every text has to mean the number it was made from.
use super::random::Random;
use super::value::{asin, atan, cos, exp, ln, n, pi, pow, q, root, sin, sq, sqrt};
use crate::{Fuel, Int, Rat, Real, Value};
use alloc::string::ToString;
use alloc::vec::Vec;

fn whole(value: i64) -> Real {
    Real::from_rat(Rat::from(Int::from_i64(value)))
}

/// The number that a text stands for, or none if it is not in the notation.
pub fn read(text: &str) -> Option<Real> {
    let mut reader = Reader { rest: text };
    let value = reader.sum()?;
    reader.rest.is_empty().then_some(value)
}

struct Reader<'a> {
    rest: &'a str,
}

impl Reader<'_> {
    fn take(&mut self, token: &str) -> bool {
        self.rest.strip_prefix(token).map(|rest| self.rest = rest).is_some()
    }

    fn sum(&mut self) -> Option<Real> {
        let is_negative = self.take("−");
        let first = self.quotient()?;
        let mut sum = if is_negative { first.neg() } else { first };
        loop {
            sum = match () {
                () if self.take(" + ") => sum.add(&self.quotient()?),
                () if self.take(" − ") => sum.add(&self.quotient()?.neg()),
                () => return Some(sum),
            };
        }
    }

    /// A division takes one factor only; more of them stand in brackets.
    fn quotient(&mut self) -> Option<Real> {
        let mut product = self.power()?;
        loop {
            let has_sign = self.take(" × ");
            if !has_sign && self.rest.strip_prefix(' ').is_none_or(|rest| rest.starts_with(['+', '−', '÷'])) {
                break;
            }
            if !has_sign {
                self.take(" ");
            }
            product = product.mul(&self.power()?);
        }
        Some(if self.take(" ÷ ") { product.mul(&self.power()?.inv()) } else { product })
    }

    fn power(&mut self) -> Option<Real> {
        let base = self.factor()?;
        if !self.take("^") {
            return Some(base);
        }
        let exponent = self.factor()?;
        // All exponents that are fractions have a small denominator.
        let shown = exponent.approx(40, &mut Fuel::unlimited()).unwrap().to_i64()?;
        Some(if shown % (1 << 40) == 0 {
            let times = shown >> 40;
            let base = if times < 0 { base.inv() } else { base };
            (0..times.abs()).fold(whole(1), |power, _| power.mul(&base))
        } else {
            base.ln().mul(&exponent).exp()
        })
    }

    fn factor(&mut self) -> Option<Real> {
        for (name, function) in
            [("ln(", Real::ln as fn(&Real) -> Real), ("cos(", Real::cos), ("sin(", Real::sin), ("(", Real::clone)]
        {
            if self.take(name) {
                let inner = self.sum()?;
                return self.take(")").then(|| function(&inner));
            }
        }
        for (sign, index) in [("√", 2), ("∛", 3), ("∜", 4)] {
            if self.take(sign) {
                return Some(self.factor()?.root(index));
            }
        }
        if self.take("π") {
            return Some(Real::pi());
        }
        if self.take("e") {
            return Some(whole(1).exp());
        }
        let top = self.digits()?;
        Some(if self.take("/") { top.mul(&self.digits()?.inv()) } else { top })
    }

    fn digits(&mut self) -> Option<Real> {
        let end = self.rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(self.rest.len());
        let (digits, rest) = self.rest.split_at(end);
        self.rest = rest;
        let value = Int::parse(digits, &mut Fuel::unlimited()).ok()??;
        Some(Real::from_rat(Rat::from(value)))
    }
}

#[test]
fn the_reader_reads_what_it_is_meant_to() {
    let cases = [
        ("−1 − √2 + 2 √3 π ÷ 5", -1.0 - 2f64.sqrt() + 2.0 * 3f64.sqrt() * core::f64::consts::PI / 5.0),
        ("(√6 − √2) ÷ (4 π^2)", (6f64.sqrt() - 2f64.sqrt()) / (4.0 * core::f64::consts::PI.powi(2))),
        ("√(2 + √2) ÷ 2", (2.0 + 2f64.sqrt()).sqrt() / 2.0),
        ("4^(1 ÷ 5) × 3^(1 ÷ 7) cos(2/3)^(−2)", 4f64.powf(0.2) * 3f64.powf(1.0 / 7.0) / (2.0 / 3f64).cos().powi(2)),
        ("e^(−1) ln(3)^2 sin(π ÷ 7)", (-1f64).exp() * 3f64.ln().powi(2) * (core::f64::consts::PI / 7.0).sin()),
        ("7/3", 7.0 / 3.0),
    ];
    for (text, expected) in cases {
        let value = read(text).expect(text).approx(40, &mut Fuel::unlimited()).unwrap().to_i64().unwrap();
        assert!((value as f64 / (1_u64 << 40) as f64 - expected).abs() < 1e-9, "{text}");
    }
    for text in ["", "2 +", "√", "(1", "1)", "2 ÷ 3 ÷ 4", "x", "1 + + 1"] {
        assert!(read(text).is_none(), "{text}");
    }
}

/// Whether there was a text to check.
#[track_caller]
pub fn check_text(x: &Value) -> bool {
    let Some(text) = x.exact().map(|text| text.to_string()) else { return false };
    let number = read(&text).unwrap_or_else(|| panic!("cannot read {text}"));
    let difference = number.add(&x.real.neg()).sign_within(200, &mut Fuel::new(500_000_000));
    assert_eq!(difference, Ok(None), "{text} is another number than {:?}", x.canon);
    true
}

#[test]
fn what_has_no_notation_has_no_text() {
    for x in [
        ln(pi() + n(1)),
        ln(pi()) + n(1),
        atan(n(2)),
        // This is π ÷ 4 − atan(1 ÷ 2), which is no simpler.
        atan(q(1, 3)),
        asin(n(1) / pi()),
        n(1) / (n(1) + pi()),
        sqrt(n(1) + sq(2)),
        sq(2).real.into(),
    ] {
        assert!(x.exact().is_none(), "{:?}", x.exact());
    }
}

/// Everything that has a notation, with the exponents it can have.
fn factor(random: &mut Random) -> Value {
    let below = |random: &mut Random, end: u64| random.below(end) as i64;
    let small = |random: &mut Random| q(below(random, 9) - 4, 1 + below(random, 3));
    let bottom = 5 + below(random, 13);
    match random.below(12) {
        0..=2 => root([2, 2, 3, 3, 4, 5, 6][random.below(7) as usize], n(2 + below(random, 14))),
        3 => pow(pi(), n(below(random, 5) - 2)),
        4 => pow(pi(), q(1 + below(random, 4), 2 + below(random, 2))),
        5 => pow(ln(n(2 + below(random, 4))), n([-2, -1, 1, 1, 2][random.below(5) as usize])),
        6 => exp([small(random), pi(), sq(2), n(0) - pi(), pi() / n(2)][random.below(5) as usize].clone()),
        7 => cos(small(random) + if random.below(2) == 0 { sq(2) } else { n(0) }),
        8 => sin(small(random)),
        9 | 10 => cos(q(1 + below(random, bottom as u64), bottom) * pi()),
        _ => cos(q(1 + 2 * below(random, 8), [8, 10, 16][random.below(3) as usize]) * pi()),
    }
}

/// A sum of a few products; numbers that turn out to be zero are not divided by.
fn sum(random: &mut Random) -> Value {
    (0..1 + random.below(3)).fold(n(0), |sum, _| {
        let start = q(random.below(13) as i64 - 6, 1 + random.below(6) as i64);
        sum + (0..random.below(4)).fold(start, |product, _| {
            let factor = factor(random);
            let is_not_zero = factor.is_zero(&mut Fuel::unlimited()) == Ok(crate::Known::Yes(false));
            if is_not_zero && random.below(3) == 0 { product / factor } else { product * factor }
        })
    })
}

fn run_part(part: u64) {
    let texts: Vec<bool> = (0..1500).map(|seed| check_text(&sum(&mut Random::new(1500 * part + seed)))).collect();
    let read = texts.iter().filter(|&&is_read| is_read).count();
    assert!(read > 1000, "only {read} texts");
}

#[test]
fn random_texts_mean_their_numbers_1() {
    run_part(0);
}

#[test]
fn random_texts_mean_their_numbers_2() {
    run_part(1);
}

#[test]
fn every_text_with_a_rule_of_its_own_means_its_number() {
    let turn = |top, bottom| cos(pi() * q(top, bottom));
    let mut texts = Vec::from([
        sq(2) * root(3, n(3)),
        root(4, n(3)) * root(3, n(3)) * root(5, n(7)),
        root(3, n(4)) + sq(2),
        exp(n(-2)) * pi(),
        exp(pi() - n(4)) + n(1),
        n(1) / (exp(n(1)) * pi()),
        pow(pi(), q(1, 2)),
        pow(pi(), q(1, 3)),
        pow(pi(), q(3, 2)),
        pow(pi(), q(-1, 2)),
        n(1) / n(7) / pi(),
        n(10) * sq(2) + pi() / n(3) - q(1, 4),
        n(2) - sq(3) - sq(5) + pi(),
        n(0) - pi() - sq(3),
        n(3) * root(5, n(4)),
        pi() * ln(n(2)) / ln(n(3)),
        sin(n(1)) / cos(n(1)),
    ]);
    for (top, bottom) in [(1, 8), (3, 8), (1, 10), (3, 10), (1, 7), (5, 14), (1, 16), (7, 16), (2, 15)] {
        let x = || turn(top, bottom);
        texts.extend([
            x(),
            n(1) / x(),
            n(3) / (n(5) * x() * pi()),
            x() / (n(7) * pi()),
            x() + n(1),
            n(1) - sq(3) * x(),
            sq(2) * x(),
        ]);
        texts.push(x() / turn(1, 9));
    }
    for x in &texts {
        assert!(check_text(x), "no text for {:?}", x.canon);
    }
}
