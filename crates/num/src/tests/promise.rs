//! What every approximation promises, tried on random expressions: `|x · 2^bits − approx(bits)| ≤ 1`.
use super::random::Random;
use crate::{Fuel, Int, Real, Sign};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use std::io::{BufWriter, Write};
use std::{env, fs::File};

/// Numbers made from one another, so that many of them share operands, and how each was made.
struct Family {
    numbers: Vec<Real>,
    steps: Vec<String>,
}

impl Family {
    fn new(random: &mut Random) -> Family {
        let mut family = Family { numbers: Vec::new(), steps: Vec::new() };
        for _ in 0..3 + random.below(10) {
            family.grow(random);
        }
        family
    }

    fn push(&mut self, number: Real, step: String) -> (usize, Real) {
        self.numbers.push(number.clone());
        self.steps.push(step);
        (self.numbers.len() - 1, number)
    }

    fn any(&self, random: &mut Random) -> (usize, Real) {
        // The newest ones more often, to get deep expressions too.
        let count = self.numbers.len();
        let index = if random.below(2) == 0 { count - 1 } else { random.below(count as u64) as usize };
        (index, self.numbers[index].clone())
    }

    fn grow(&mut self, random: &mut Random) {
        let kind = random.below(16);
        if self.numbers.is_empty() || kind < 3 {
            if kind == 0 {
                self.push(Real::pi(), "pi".into());
            } else {
                let most = [4, 12, 200][random.below(3) as usize];
                let rat = random.rat(most);
                let text = format!("fraction({:?}, {:?})", rat.num(), rat.den());
                self.push(Real::from_rat(rat), text);
            }
            return;
        }
        let ((i, x), (j, y)) = (self.any(random), self.any(random));
        let fuel = &mut Fuel::unlimited();
        // The preconditions, and sizes at which an answer takes no more than a moment.
        let sign = x.sign_within(300, fuel).unwrap();
        let top = x.msb(-300, fuel).unwrap().unwrap_or(-300);
        let (p, positive) = match sign {
            Some(Sign::Negative) if kind >= 11 => self.push(x.neg(), format!("-x[{i}]")),
            _ => (i, x.clone()),
        };
        match kind {
            3..=4 => self.push(x.add(&y), format!("x[{i}] + x[{j}]")),
            5 => self.push(x.neg(), format!("-x[{i}]")),
            6..=7 if top < 1000 => self.push(x.mul(&y), format!("x[{i}] * x[{j}]")),
            8 if top < 1000 => self.push(x.sin(), format!("sin(x[{i}])")),
            9 if top < 1000 => self.push(x.cos(), format!("cos(x[{i}])")),
            10 if top < 9 => self.push(x.exp(), format!("exp(x[{i}])")),
            11 if sign.is_some() => self.push(positive.inv(), format!("1 / x[{p}]")),
            12..=13 if sign.is_some() => self.push(positive.ln(), format!("log(x[{p}])")),
            14 if sign.is_some() => {
                let k = [2, 2, 3, 5, 20, 21, 100][random.below(7) as usize];
                self.push(positive.root(k), format!("root(x[{p}], {k})"))
            }
            _ => self.push(x.atan(), format!("atan(x[{i}])")),
        };
    }
}

/// Two approximations of one number, `more` digits apart, are at most as far from each other as both together may be from the number.
fn agree(short: &Int, long: &Int, more: u64) -> bool {
    let unit = Int::ONE.shl(more, &mut Fuel::unlimited()).unwrap();
    let short = short.mul(&unit, &mut Fuel::unlimited()).unwrap();
    short.sub(long).abs() <= unit.add(&Int::ONE)
}

fn check(seed: u64) {
    let random = &mut Random::new(seed);
    let fuel = &mut Fuel::unlimited();
    let family = Family::new(random);
    for (index, x) in family.numbers.iter().enumerate().rev().take(3) {
        let bits = [random.below(20) as i64 - 10, random.below(400) as i64 - 60][random.below(2) as usize];
        let short = x.approx(bits, fuel).unwrap();
        let long = x.approx(bits + 200, fuel).unwrap();
        let steps = || family.steps[..=index].join("; ");
        assert!(agree(&short, &long, 200), "seed {seed}, {bits} bits, number {index}: {}", steps());
        // From here on the answers come from memory.
        let less = random.below(200);
        let short = x.approx(bits + 200 - less as i64, fuel).unwrap();
        assert!(agree(&short, &long, less), "seed {seed}, {bits} bits + 200 - {less}, number {index}: {}", steps());
        if let Some(bit) = x.msb(-bits - 100, fuel).unwrap() {
            let size = x.approx(4 - bit, fuel).unwrap().abs().to_i64().unwrap();
            assert!(
                (15..=65).contains(&size),
                "seed {seed}: 2^{bit} against {size}/16 of it, number {index}: {}",
                steps()
            );
        }
    }
}

fn run(part: u64) {
    for seed in part * 5_000..(part + 1) * 5_000 {
        check(seed);
    }
}

#[test]
fn approximations_agree_part_one() {
    run(0);
}

#[test]
fn approximations_agree_part_two() {
    run(1);
}

#[test]
fn approximations_agree_part_three() {
    run(2);
}

#[test]
fn approximations_agree_part_four() {
    run(3);
}

#[test]
#[ignore = "run by tests/against_mpmath.py, which names the file"]
fn write_approximations() {
    let mut out = BufWriter::new(File::create(env::var_os("NUM_CASES").unwrap()).unwrap());
    let fuel = &mut Fuel::unlimited();
    for seed in 1_000_000..1_004_000 {
        let random = &mut Random::new(seed);
        let family = Family::new(random);
        for (x, step) in family.numbers.iter().zip(&family.steps) {
            let most = if seed % 50 == 0 { 4000 } else { 300 };
            let bits = random.below(most) as i64 - 40;
            writeln!(out, "{seed}\t{step}\t{bits}\t{:?}", x.approx(bits, fuel).unwrap()).unwrap();
        }
    }
    out.flush().unwrap();
}
