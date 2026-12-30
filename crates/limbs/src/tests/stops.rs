//! Work stops when the budget is used up, wherever it has come to.
use super::Random;
use crate::div::{div_rem, div_rem_plain};
use crate::gcd::gcd;
use crate::limb::{self, Limb};
use crate::mul::{mul, mul_plain};
use crate::radix::{from_decimal, to_decimal, to_decimal_plain};
use crate::{Fuel, Stop};
use alloc::string::String;
use alloc::vec::Vec;

type Work<'a, T> = &'a dyn Fn(&mut Fuel) -> Result<T, Stop>;

/// Numbers of some thousand limbs, where every fast way has begun its work when the budget ends: in a transform, in an inverse, between
/// two blocks of a quotient or two levels of a conversion. The right answers come from the steps by single limbs.
#[test]
fn fast_ways_stop_midway_and_answer_with_the_whole_budget() {
    let random = &mut Random::new(10);
    let mut number = |limbs: usize| -> Vec<Limb> { (0..limbs).map(|_| random.next() as Limb | 1).collect() };
    let (a, b, c) = (number(5000), number(3000), number(60));
    let digits = to_decimal_plain(&a);
    let product = |a: &[Limb], b: &[Limb]| {
        let mut product = alloc::vec![0; a.len() + b.len()];
        mul_plain(&mut product, a, b);
        limb::trim(&mut product);
        product
    };
    let shared = [product(&number(1200), &b[..1000]), product(&number(900), &b[..1000])];
    type Answer = (Vec<Limb>, Vec<Limb>);
    let text = |text: String| (text.bytes().map(Limb::from).collect(), Vec::new());
    let work: [(&str, Work<Answer>, Answer); 9] = [
        ("product", &|fuel| Ok((mul(&a, &b, fuel)?, Vec::new())), (product(&a, &b), Vec::new())),
        ("square", &|fuel| Ok((mul(&a, &a, fuel)?, Vec::new())), (product(&a, &a), Vec::new())),
        (
            "product in pieces",
            &|fuel| Ok((mul(&a, &b[..130], fuel)?, Vec::new())),
            (product(&a, &b[..130]), Vec::new()),
        ),
        ("quotient", &|fuel| div_rem(&a, &b, fuel), div_rem_plain(&a, &b)),
        ("quotient by a short one", &|fuel| div_rem(&a, &c, fuel), div_rem_plain(&a, &c)),
        ("short quotient", &|fuel| div_rem(&a, &a[100..], fuel), div_rem_plain(&a, &a[100..])),
        ("divisor", &|fuel| Ok((gcd(&shared[0], &shared[1], fuel)?, Vec::new())), (gcd_plain(&shared), Vec::new())),
        ("digits", &|fuel| to_decimal(&a, fuel).map(text), text(digits.clone())),
        ("value", &|fuel| Ok((from_decimal(digits.as_bytes(), fuel)?, Vec::new())), (a.clone(), Vec::new())),
    ];
    for (name, work, right) in &work {
        let mut fuel = Fuel::new(u64::MAX);
        assert!(work(&mut fuel).as_ref() == Ok(right), "{name}");
        let cost = u64::MAX - fuel.left();
        for part in (0..64).map(|part| cost * part / 64).chain([cost - 1]) {
            assert!(work(&mut Fuel::new(part)) == Err(Stop::Budget), "{name} with {part} of {cost} units");
            assert!(work(&mut Fuel::new(cost)).as_ref() == Ok(right), "{name} after a stop at {part} of {cost} units");
        }
    }
}

/// Euclid's algorithm in single steps.
fn gcd_plain([a, b]: &[Vec<Limb>; 2]) -> Vec<Limb> {
    let (mut a, mut b) = (a.clone(), b.clone());
    while b.len() > 1 {
        let rest = if limb::cmp(&a, &b).is_lt() { a } else { div_rem_plain(&a, &b).1 };
        a = core::mem::replace(&mut b, rest);
    }
    match b[..] {
        [] => a,
        [last] => {
            gcd(&div_rem(&a, &[last], &mut Fuel::unlimited()).unwrap().1, &[last], &mut Fuel::unlimited()).unwrap()
        }
        _ => unreachable!(),
    }
}
