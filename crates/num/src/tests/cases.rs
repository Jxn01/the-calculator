//! Writes random operations with this crate's answers to a file, for `tests/against_gmp.py` to work out again.
use super::random::Random;
use crate::{Fuel, Nat};
use std::io::{BufWriter, Write};
use std::{env, fs::File};

#[test]
#[ignore = "run by tests/against_gmp.py, which names the file"]
fn write_cases() {
    let mut out = BufWriter::new(File::create(env::var_os("NUM_CASES").unwrap()).unwrap());
    let fuel = &mut Fuel::unlimited();
    for seed in 0..600 {
        let random = &mut Random::new(1_000_000 + seed);
        let most = [60, 300, 3000, 20_000][seed as usize % 4];
        let (a, b, c) = (random.int(most), random.int(most), random.nat(most.min(600)));
        let (m, n) = (a.magnitude(), b.magnitude());
        let mut line = |name: &str, given: &dyn core::fmt::Debug, got: &dyn core::fmt::Debug| {
            writeln!(out, "('{name}', {seed}, {given:?}, {got:?})").unwrap();
        };
        line("add", &(&a, &b), &a.add(&b));
        line("sub", &(&a, &b), &a.sub(&b));
        line("mul", &(&a, &b), &a.mul(&b, fuel).unwrap());
        line("square", &(&a, &a), &m.mul(&m, fuel).unwrap());
        line("gcd", &(&a, &b), &a.gcd(&b, fuel).unwrap());
        let shift = random.below(300);
        line("shr", &(&a, shift), &a.shr(shift));
        line("shl", &(&a, shift), &a.shl(shift, fuel).unwrap());
        if !b.is_zero() {
            line("trunc", &(&a, &b), &a.div_rem(&b, fuel).unwrap().unwrap());
            line("floor", &(&a, &b), &a.div_rem_floor(&b, fuel).unwrap().unwrap());
            let long = a.mul(&b, fuel).unwrap().add(&random.int(most));
            line("floor", &(&long, &b), &long.div_rem_floor(&b, fuel).unwrap().unwrap());
        }
        if !c.is_zero() {
            let exponent = random.nat(300);
            line("mod_pow", &(&a, &exponent, &c), &a.mod_pow(&exponent, &c, fuel).unwrap().unwrap());
        }
        let k = 1 + random.below(60) as u32;
        line("root", &(&m, k), &m.root(k, fuel).unwrap().unwrap());
        line("root", &(&n, 2), &n.root(2, fuel).unwrap().unwrap());
        let exponent = random.below(40);
        line("pow", &(&c, exponent), &c.pow(exponent, fuel).unwrap());
        line("factorial", &(seed * 7,), &Nat::factorial(seed * 7, fuel).unwrap());
        let digits = a.to_decimal(fuel).unwrap();
        line("decimal", &(&a,), &digits);
        let (x, y) = (random.rat(most.min(2000)), random.rat(most.min(2000)));
        let power = random.below(13) as i64 - 6;
        line("rat_add", &(&x, &y), &x.add(&y, fuel).unwrap());
        line("rat_sub", &(&x, &y), &x.sub(&y, fuel).unwrap());
        line("rat_mul", &(&x, &y), &x.mul(&y, fuel).unwrap());
        line("rat_floor", &(&x,), &x.floor(fuel).unwrap());
        if !y.is_zero() {
            line("rat_div", &(&x, &y), &x.div(&y, fuel).unwrap().unwrap());
            line("rat_pow", &(&y, power), &y.pow(power, fuel).unwrap().unwrap());
        }
    }
    out.flush().unwrap();
}
