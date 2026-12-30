//! Fast products against the schoolbook ones, which take their numbers one by one.
use super::{Random, row};
use crate::limb::{Limb, add_mul, trim};
use crate::mul::{Factor, mul, mul_plain, square_plain};
use crate::{Fuel, Stop, ntt};
use alloc::vec;
use alloc::vec::Vec;

/// The product, one row for each limb of `b`.
fn schoolbook(a: &[Limb], b: &[Limb]) -> Vec<Limb> {
    let mut out = vec![0; a.len() + b.len()];
    for (i, &factor) in b.iter().enumerate() {
        out[i + a.len()] = add_mul(&mut out[i..i + a.len()], a, factor);
    }
    out
}

fn fast(a: &[Limb], b: &[Limb]) -> Vec<Limb> {
    let mut product = mul(a, b, &mut Fuel::unlimited()).unwrap();
    product.resize(a.len() + b.len(), 0);
    product
}

#[test]
fn four_rows_at_a_time_are_four_rows() {
    let random = &mut Random::new(1);
    for a in 0..40 {
        for b in 0..40 {
            let (x, y) = (row(random, a), row(random, b));
            let mut product = vec![0; a + b];
            mul_plain(&mut product, &x, &y);
            assert!(product == schoolbook(&x, &y), "{a} by {b} limbs");
        }
        for _ in 0..20 {
            let x = row(random, a);
            let mut square = vec![0; 2 * a];
            square_plain(&mut square, &x);
            assert!(square == schoolbook(&x, &x), "{a} limbs squared");
        }
    }
}

/// Every shape of transform there is up to 1,000 limbs, each with the largest sums it can meet.
#[test]
fn transforms_of_every_length() {
    let random = &mut Random::new(2);
    for whole in 2..1000 {
        for short in [1, whole / 3, whole / 2] {
            let (a, b) = (whole - short, short);
            let ones = (vec![Limb::MAX; a], vec![Limb::MAX; b]);
            for (x, y) in [ones, (row(random, a), row(random, b))] {
                assert!(ntt::mul(&x, &y) == schoolbook(&x, &y), "{a} by {b} limbs");
            }
        }
        let x = row(random, whole / 2);
        assert!(ntt::mul(&x, &x) == schoolbook(&x, &x), "{whole} limbs from a square");
    }
}

/// Lengths from half to twice those at which transforms take over, and long factors on one side.
fn around_the_thresholds(part: u64) {
    for seed in part * 2500..(part + 1) * 2500 {
        let random = &mut Random::new(seed);
        let short = 60 + random.below(200) as usize;
        let long = short + if seed % 4 == 0 { random.below(3000) } else { random.below(100) } as usize;
        let (a, b) = (row(random, long), row(random, short));
        assert!(fast(&a, &b) == schoolbook(&a, &b), "seed {seed}");
        assert!(fast(&a[..short], &a[..short]) == schoolbook(&a[..short], &a[..short]), "seed {seed}, square");
    }
}

#[test]
fn around_the_thresholds_part_one() {
    around_the_thresholds(0);
}

#[test]
fn around_the_thresholds_part_two() {
    around_the_thresholds(1);
}

#[test]
fn around_the_thresholds_part_three() {
    around_the_thresholds(2);
}

#[test]
fn around_the_thresholds_part_four() {
    around_the_thresholds(3);
}

#[test]
fn a_long_factor_by_pieces() {
    let random = &mut Random::new(3);
    for (long, short) in [(1000, 100), (100_000, 100), (30_000, 3000), (60_000, 60)] {
        let (a, b) = (row(random, long), row(random, short));
        assert!(fast(&a, &b) == schoolbook(&a, &b), "{long} by {short} limbs");
        let (a, b) = (vec![Limb::MAX; long], vec![Limb::MAX; short]);
        assert!(fast(&b, &a) == schoolbook(&a, &b), "{long} by {short} limbs of ones");
    }
}

/// Whether two numbers are the same modulo `2^(32·size) − 1`, where the limbs above come back in below.
fn same_modulo(size: usize, a: Vec<Limb>, b: Vec<Limb>) -> bool {
    let [a, b] = [a, b].map(|mut row| {
        while row.len() > size {
            let above = row.split_off(size);
            row = crate::limb::add(&row, &above);
        }
        if row.len() == size && row.iter().all(|&limb| limb == Limb::MAX) {
            row.clear();
        }
        trim(&mut row);
        row
    });
    a == b
}

#[test]
fn products_that_wrap_around() {
    let random = &mut Random::new(4);
    for seed in 0..2000 {
        let size = ntt::round(1 + random.below(300) as usize);
        let (a, b) = (row(random, 1 + seed % size), row(random, size - seed % 7));
        let wrapped = ntt::Split::new(&a, size, true).times(&b);
        assert!(same_modulo(size, wrapped, schoolbook(&a, &b)), "round {seed}");
    }
}

/// A kept factor meets rows that are longer than announced: the split one takes them in pieces.
#[test]
fn a_split_factor_takes_rows_of_any_length() {
    let random = &mut Random::new(8);
    for (short, promised) in [(1, 1), (20, 12), (100, 28), (100, 156), (300, 700)] {
        let b = row(random, short);
        let factor = ntt::Split::new(&b, short + promised, false);
        for long in [1, promised, promised + 1, 2 * promised, 5 * promised + 3, 4000] {
            let a = row(random, long);
            let mut product = factor.times(&a);
            trim(&mut product);
            let mut right = schoolbook(&a, &b);
            trim(&mut right);
            assert!(product == right, "{long} limbs by {short}, made for {promised}");
        }
    }
    let b = row(random, 200);
    let factor = ntt::Split::new(&b, 256, true);
    for long in [257, 511, 512, 513, 3000] {
        let a = row(random, long);
        assert!(same_modulo(256, factor.times(&a), schoolbook(&a, &b)), "{long} limbs, wrapped");
    }
}

/// The product would not be what the caller counts on, neither the whole one nor one of that size.
#[test]
fn a_factor_refuses_rows_longer_than_announced() {
    let random = &mut Random::new(9);
    let mut wrapped = 0;
    for (length, other) in [(10, 10), (60, 40), (300, 300), (1000, 130), (400, 200), (1000, 1000)] {
        for least in [0, length + 1, length + other, 2 * (length + other)] {
            let (a, b) = (row(random, length), row(random, other + 1));
            let factor = Factor::new(&a, other, least, &mut Fuel::unlimited()).unwrap();
            let mut fuel = Fuel::new(1 << 40);
            assert_eq!(factor.times(&b, &mut fuel), Err(Stop::TooBig), "{length} limbs by {other} and one more");
            assert!(fuel.left() < 1 << 40);
            for shorter in [0, 1, other - 1, other] {
                let product = factor.times(&b[..shorter], &mut fuel).unwrap();
                assert_eq!(product.len(), factor.size);
                assert!(
                    same_modulo(factor.size, product, schoolbook(&a, &b[..shorter])),
                    "{length} limbs by {shorter}"
                );
            }
            wrapped += usize::from(factor.size < length + other);
        }
    }
    assert!(wrapped > 3, "no size here is one that wraps around: {wrapped}");
}

/// Wrapped around at a small length, so many products would meet in one coefficient that the primes cannot hold it.
#[test]
fn a_factor_never_wraps_around_below_its_own_length() {
    let ones = vec![Limb::MAX; 30_000];
    let factor = Factor::new(&ones, ones.len(), 0, &mut Fuel::unlimited()).unwrap();
    let product = factor.times(&ones, &mut Fuel::unlimited()).unwrap();
    assert!(same_modulo(factor.size, product, fast(&ones, &ones)));
}

/// `(2^n − 1)² = 2^2n − 2^(n+1) + 1` at the largest length there is, where every coefficient is as large as it can be.
#[test]
fn the_largest_square() {
    let half = ntt::LONGEST / 2;
    let square = ntt::mul(&vec![Limb::MAX; half], &vec![Limb::MAX; half]);
    assert_eq!((square[0], square[half]), (1, Limb::MAX - 1));
    assert!(square[1..half].iter().all(|&limb| limb == 0));
    assert!(square[half + 1..].iter().all(|&limb| limb == Limb::MAX));
}
