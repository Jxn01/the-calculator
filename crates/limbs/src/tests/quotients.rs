//! Division by blocks against the schoolbook one, which finds its digits one by one.
use super::{Random, row};
use crate::Fuel;
use crate::div::{difference, div_rem, div_rem_plain};
use crate::limb::{Limb, trim};
use crate::mul::mul;
use alloc::vec;
use alloc::vec::Vec;

fn compare(a: &[Limb], b: &[Limb], name: core::fmt::Arguments) {
    assert!(div_rem(a, b, &mut Fuel::unlimited()).unwrap() == div_rem_plain(a, b), "{name}");
}

/// A number of exactly so many limbs.
fn number(random: &mut Random, limbs: usize) -> Vec<Limb> {
    let mut number = row(random, limbs);
    if let Some(top) = number.last_mut() {
        *top = [1, (*top).max(1), Limb::MAX, 1 << 31][random.below(4) as usize];
    }
    number
}

/// `a ≥ b`, and in one case of three `a` is a multiple of `b`, or one less.
fn pair(random: &mut Random, digits: usize, length: usize) -> (Vec<Limb>, Vec<Limb>) {
    let b = number(random, length);
    let mut a = number(random, digits + length);
    if random.below(3) == 0 {
        a = mul(&number(random, digits), &b, &mut Fuel::unlimited()).unwrap();
        if random.below(2) == 0 {
            a = crate::limb::sub(&a, &[1]);
        }
    }
    (a, b)
}

fn around_the_threshold(part: u64) {
    for seed in part * 2500..(part + 1) * 2500 {
        let random = &mut Random::new(seed);
        let (digits, length) = (50 + random.below(250) as usize, 50 + random.below(250) as usize);
        let (a, b) = pair(random, digits, length);
        compare(&a, &b, format_args!("seed {seed}: {digits} digits, divisor of {length}"));
    }
}

#[test]
fn around_the_threshold_part_one() {
    around_the_threshold(0);
}

#[test]
fn around_the_threshold_part_two() {
    around_the_threshold(1);
}

#[test]
fn around_the_threshold_part_three() {
    around_the_threshold(2);
}

#[test]
fn around_the_threshold_part_four() {
    around_the_threshold(3);
}

#[test]
fn long_ones_in_every_proportion() {
    let random = &mut Random::new(5);
    for (digits, length) in
        [(1000, 1000), (3000, 300), (300, 3000), (200, 5000), (5000, 200), (2047, 2048), (2048, 2047)]
    {
        for _ in 0..8 {
            let (a, b) = pair(random, digits, length);
            compare(&a, &b, format_args!("{digits} digits, divisor of {length}"));
        }
        let (a, b) = (vec![Limb::MAX; digits + length], vec![Limb::MAX; length]);
        compare(&a, &b, format_args!("{digits} digits, divisor of {length}, ones"));
        let (mut a, mut b) = (vec![0; digits + length], vec![0; length]);
        (a[digits + length - 1], b[length - 1]) = (1, 1);
        compare(&a, &b, format_args!("{digits} digits, divisor of {length}, powers of two"));
        trim(&mut a);
        a = crate::limb::sub(&a, &[1]);
        compare(&a, &b, format_args!("{digits} digits, divisor of {length}, one less than a power of two"));
    }
}

/// Modulo `2^64 − 1`, where a row of only ones is another zero.
#[test]
fn differences_that_wrap_around() {
    const ONES: Limb = Limb::MAX;
    assert_eq!(difference(&[7, 9], vec![5, 9]), [2, 0]);
    assert_eq!(difference(&[5, 0, 1], vec![6, 0]), [0, 0]);
    assert_eq!(difference(&[ONES, ONES], vec![0, 0]), [0, 0]);
    assert_eq!(difference(&[3, 0, 1], vec![ONES, ONES]), [4, 0]);
    assert_eq!(difference(&[0, 0, 0, 1], vec![1, 0]), [ONES, 0]);
    assert_eq!(difference(&[ONES, ONES, 1], vec![ONES, 0]), [1, ONES]);
}
