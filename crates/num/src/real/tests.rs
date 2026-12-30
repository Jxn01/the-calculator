//! The error bounds from the inside: each function by itself, and each operation with operands that are off as far as they may be.
use super::functions::{self, Constants};
use super::operations::{Operation, beyond_limit};
use super::{Approximation, Ask, Pause, Real, Work, settle};
use crate::tests::random::Random;
use crate::{Fuel, Int, Rat, Sign, Stop};
use alloc::rc::Rc;

const MORE: u64 = 200;

/// So many random numbers with something tiny in them.
const ROUNDS: u64 = 1500;

/// How far `short` is from `long`, which has [`MORE`] binary digits more, in 1/1000 of the last place of `short`.
fn off(short: &Int, long: &Int) -> i64 {
    let fuel = &mut Fuel::unlimited();
    let difference = short.shl(MORE, fuel).unwrap().sub(long).abs();
    difference.mul(&Int::from_i64(1000), fuel).unwrap().shr(MORE).to_i64().unwrap()
}

/// The largest error over many arguments of all sizes, each taken as exact, against the same function with more digits.
fn furthest_off(
    seed: u64,
    function: impl Fn(&Int, i64, u64, &mut Work) -> Int,
    arguments: impl Fn(&mut Random, u64) -> (Int, i64),
) -> i64 {
    let random = &mut Random::new(seed);
    let fuel = &mut Fuel::unlimited();
    let mut furthest = 0;
    for round in 0..4000 {
        let bits = 1 + random.below(if round % 40 == 0 { 3000 } else { 300 });
        let (x, scale) = arguments(random, bits);
        let mut work = Work { fuel, constants: Constants::default() };
        let short = function(&x, scale, bits, &mut work);
        let x = x.shl(MORE, work.fuel).unwrap();
        let long = function(&x, scale + MORE as i64, bits + MORE, &mut work);
        furthest = furthest.max(off(&short, &long));
    }
    furthest
}

#[test]
fn functions_are_off_by_no_more_than_they_say() {
    let three_more = |random: &mut Random, bits: u64| (random.int(bits + 9), bits as i64 + 3);
    let any_scale = |random: &mut Random, bits: u64| (random.int(bits + 9), random.below(2 * bits + 20) as i64 - 10);
    let above_zero = |random: &mut Random, bits: u64| {
        (random.int(bits + 9).abs().add(&Int::ONE), random.below(2 * bits + 20) as i64 - 10)
    };
    // The result has as many digits before the point as the function is told, so e^x is asked for that many less behind it.
    let exp = |x: &Int, scale: i64, bits: u64, work: &mut Work| {
        let shift = scale - 8;
        let above =
            if shift < 0 { x.shl(shift.unsigned_abs(), work.fuel).unwrap() } else { x.shr(shift.unsigned_abs()) };
        let top = functions::exponent_of_two_above(above.add(&Int::ONE).to_i64().unwrap(), 8);
        functions::exp(x, scale as u64, bits as i64 - top, work).unwrap()
    };
    let cases = [
        ("exp", 625, furthest_off(1, exp, three_more)),
        ("ln", 750, furthest_off(2, |x, scale, bits, work| functions::ln(x, scale, bits, work).unwrap(), above_zero)),
        ("sin", 750, furthest_off(3, |x, _, bits, work| functions::sin(x, bits, work).unwrap(), three_more)),
        ("cos", 750, furthest_off(4, |x, _, bits, work| functions::cos(x, bits, work).unwrap(), three_more)),
        (
            "atan",
            625,
            furthest_off(5, |x, scale, bits, work| functions::atan(x, scale, bits, work).unwrap(), any_scale),
        ),
    ];
    for (name, most, off) in cases {
        assert!((400..=most).contains(&off), "{name}: {off}/1000 of a unit, but {most} are allowed");
    }
}

/// The functions above work with digits to spare, which would hide it if one of these were worse than it says.
#[test]
fn what_the_functions_are_made_of_is_off_by_no_more_than_it_says() {
    let up_to_one = |random: &mut Random, bits: u64| {
        let scale = bits + 4;
        (random.int(scale), scale as i64)
    };
    let up_to_a_half = |random: &mut Random, bits: u64| (random.int(bits + 3), bits as i64 + 4);
    let half_to_one = |random: &mut Random, bits: u64| {
        let half = Int::ONE.shl(bits + 3, &mut Fuel::unlimited()).unwrap();
        (random.int(bits + 3).abs().add(&half), bits as i64 + 4)
    };
    let zero_to_one = |random: &mut Random, bits: u64| (random.int(bits + 4).abs(), bits as i64 + 4);
    let cases = [
        ("series", 16_000, {
            let series = |x: &Int, scale: i64, _, work: &mut Work| functions::series(x, scale as u64, |i| i, work.fuel);
            furthest_off(6, |x, scale, bits, work| series(x, scale, bits, work).unwrap(), up_to_a_half)
        }),
        (
            "exp",
            700,
            furthest_off(7, |x, s, _, work| functions::exp_near_zero(x, s as u64, work.fuel).unwrap(), up_to_one),
        ),
        (
            "cos",
            760,
            furthest_off(8, |x, s, _, work| functions::cos_near_zero(x, s as u64, work.fuel).unwrap(), up_to_one),
        ),
        ("ln", 750, furthest_off(9, |x, s, _, work| functions::ln_from_half(x, s as u64, work).unwrap(), half_to_one)),
        (
            "atan",
            750,
            furthest_off(10, |x, s, _, work| functions::atan_to_one(x, s as u64, work).unwrap(), zero_to_one),
        ),
    ];
    for (name, most, off) in cases {
        assert!((450..=most).contains(&off), "{name}: {off}/1000 of a unit, but {most} are allowed");
    }
}

/// `x` as a sum of `n` equal parts, and with a `more` also that number and its opposite, so that the terms are much larger than the sum.
/// Every number that is added makes what such a sum remembers looser by one unit.
fn as_sum(x: &Rat, n: u64, more: Option<&Rat>) -> Real {
    fn copies(part: &Real, n: u64) -> Real {
        if n == 1 {
            return part.clone();
        }
        let half = copies(part, n / 2);
        let even = half.add(&half);
        if n.is_multiple_of(2) { even } else { even.add(part) }
    }
    let count = Rat::from(Int::from(crate::Nat::from_u64(n)));
    let sum = copies(&Real::from_rat(x.div(&count, &mut Fuel::unlimited()).unwrap().unwrap()), n);
    more.map_or(sum.clone(), |more| sum.add(&Real::from_rat(more.clone())).add(&Real::from_rat(more.neg())))
}

/// An operand, with its exact value beside it.
struct Operand {
    real: Real,
    x: Rat,
}

impl Operand {
    /// The whole numbers that the node may remember for x · 2^bits: from the first to the last.
    fn allowed(&self, bits: i64) -> [Int; 2] {
        let fuel = &mut Fuel::unlimited();
        let scaled = Rat::from(Int::from_i64(2)).pow(bits, fuel).unwrap().unwrap().mul(&self.x, fuel).unwrap();
        let most = Rat::from(Int::from_i64(self.real.0.looseness as i64));
        let last = scaled.add(&most, fuel).unwrap().floor(fuel).unwrap();
        [most.sub(&scaled, fuel).unwrap().floor(fuel).unwrap().neg(), last]
    }

    fn remember(&self, bits: i64, value: Int) {
        *self.real.0.best.borrow_mut() = Some(Approximation { bits, value });
    }

    /// Either end is nearly as far off as the other. The one chosen here is as good as random.
    fn remember_the_worst(&self, bits: i64) {
        let [first, last] = self.allowed(bits);
        self.remember(bits, if (bits ^ self.x.den().bits() as i64) % 2 == 0 { first } else { last });
    }

    /// As if the number were as small as it can be by what is remembered.
    fn remember_the_least(&self, bits: i64) {
        let [first, last] = self.allowed(bits);
        let least = if first.signum() * last.signum() < 0 { Int::ZERO } else { first.abs().min(last.abs()) };
        self.remember(bits, if last.signum() < 0 { least.neg() } else { least });
    }
}

/// Works out one operation. Whenever it asks for an operand, that one answers with exactly the digits asked for, as badly as it may.
fn with_bad_operands(result: &Real, bits: i64, operands: &[Operand]) -> Int {
    let mut work = Work { fuel: &mut Fuel::unlimited(), constants: Constants::default() };
    let Err(Pause::First(_, question)) = result.value(bits) else { panic!("nothing is known yet") };
    loop {
        match result.work_out(question, &mut work) {
            Ok(()) => return result.value(bits).ok().unwrap(),
            Err(Pause::First(asked, Ask::Value(bits))) => {
                operands.iter().find(|operand| operand.real.is_same(asked)).unwrap().remember_the_worst(bits);
            }
            Err(Pause::First(asked, Ask::Top(bits))) => {
                settle(|| asked.first_top(bits), &mut Fuel::unlimited()).unwrap();
            }
            Err(Pause::Stop(stop)) => panic!("{stop:?}"),
        }
    }
}

type Make = fn(&Real, &Real) -> Real;

#[test]
fn operations_keep_the_promise_with_the_worst_operands() {
    let operations: [(&str, Make); 13] = [
        ("sum", Real::add),
        ("opposite", |x, _| x.neg()),
        ("product", Real::mul),
        ("square", |x, _| x.mul(x)),
        ("inverse", |x, _| x.inv()),
        ("square root", |x, _| x.root(2)),
        ("7th root", |x, _| x.root(7)),
        ("50th root", |x, _| x.root(50)),
        ("exp", |x, _| x.exp()),
        ("ln", |x, _| x.ln()),
        ("sin", |x, _| x.sin()),
        ("cos", |x, _| x.cos()),
        ("atan", |x, _| x.atan()),
    ];
    let mut furthest = [0; 13];
    for seed in 0..100_000 {
        let random = &mut Random::new(seed);
        let index = random.below(13) as usize;
        let (name, make) = operations[index];
        let most = if name == "exp" { 6 } else { 70 };
        let (mut x, y) = (random.rat(most), random.rat(70));
        // One times a number is the other number, and nothing is worked out.
        if x.is_zero() || y.is_zero() || x.to_int() == Some(&Int::ONE) {
            continue;
        }
        if name.ends_with("root") || name == "ln" {
            x = x.abs();
        }
        let exact = make(&Real::from_rat(x.clone()), &Real::from_rat(y.clone()));
        let top = exact.msb(-300, &mut Fuel::unlimited()).unwrap().unwrap_or(-300);
        // From one digit before the first of the result to a hundred after it.
        let bits = random.below(100) as i64 - top - 1;
        let operands = [x, y].map(|x| {
            // Half of them are sums, of any looseness up to the largest.
            let real = if random.below(2) == 0 {
                Real::from_rat(x.clone())
            } else {
                let count = random.below(33);
                let more = random.rat(70);
                as_sum(&x, 1 + random.below(1 << count), (random.below(2) == 0).then_some(&more))
            };
            let operand = Operand { real, x };
            // Some have been asked before, for a few digits or for so few that the error is as large as the number.
            let top = operand.x.num().bits() as i64 - operand.x.den().bits() as i64;
            let looseness = super::loose_digits(operand.real.0.looseness);
            settle(|| operand.real.first_top(0), &mut Fuel::unlimited()).unwrap();
            match random.below(4) {
                0 => operand.remember_the_worst(random.below(50) as i64 - top - 5),
                1 => operand.remember_the_least(looseness - top + random.below(6) as i64 - 3),
                _ => {}
            }
            operand
        });
        let short = with_bad_operands(&make(&operands[0].real, &operands[1].real), bits, &operands);
        let long = exact.approx(bits + MORE as i64, &mut Fuel::unlimited()).unwrap();
        let off = off(&short, &long);
        // A result of up to one unit may simply be zero, and sums use up all that is allowed. All others are better than promised, as the
        // comments at each operation say.
        let allowed = if short.is_zero() || name == "sum" || name == "opposite" { 1000 } else { 900 };
        assert!(off <= allowed, "seed {seed}, {name}, {bits} bits: {off}/1000 of a unit");
        if !short.is_zero() {
            furthest[index] = furthest[index].max(off);
        }
    }
    for ((name, _), off) in operations.iter().zip(furthest) {
        assert!(
            off > 500,
            "{name}: at most {off}/1000 of a unit off, so these operands were not bad enough to test anything"
        );
    }
}

/// The limit for exponents, and a number next to it, with everything that may be remembered about them.
#[test]
fn the_limit_for_exponents_does_not_depend_on_what_is_remembered() {
    let fuel = &mut Fuel::unlimited();
    let limit = Rat::from(Int::from_i64(1 << 40));
    let little = Rat::from(Int::from_i64(2)).pow(-62, fuel).unwrap().unwrap();
    for (size, is_beyond) in [(limit.clone(), false), (limit.add(&little, fuel).unwrap(), true)] {
        for (x, parts) in [(size.clone(), 1), (size.neg(), 1), (size.clone(), 1000), (size.neg(), 1000)] {
            let operand = Operand { real: as_sum(&x, parts, None), x };
            settle(|| operand.real.first_top(0), fuel).unwrap();
            for bits in -30..100 {
                for value in operand.allowed(bits) {
                    operand.remember(bits, value);
                    let found = settle(|| beyond_limit(&operand.real), fuel).unwrap();
                    assert_eq!(found.is_some(), is_beyond, "{:?} in {parts} parts, {bits} bits", operand.x);
                }
            }
        }
    }
}

/// Two digits less, and an arctangent to forty decimal digits would take one step more, which is nearly twice the work.
#[test]
fn the_estimate_of_the_arctangent_is_right_to_thirty_digits() {
    let mut work = Work { fuel: &mut Fuel::unlimited(), constants: Constants::default() };
    for x in (0..=4096).map(|i| i << 20) {
        let exact = functions::atan(&Int::from_i64(x), 32, 32, &mut work).unwrap().to_i64().unwrap();
        assert!((functions::estimate_atan(x) - exact).abs() <= 4, "arctan({x}/2^32)");
    }
}

/// The price tells what is known: to read digits that are there costs next to nothing.
#[test]
fn work_that_leaves_no_trace_leaves_no_digits() {
    let whole = |n: i64| Real::from_rat(Rat::from(Int::from_i64(n)));
    let price = |x: &Real, bits, fuel: &mut Fuel| {
        let before = fuel.left();
        x.approx(bits, fuel).unwrap();
        before - fuel.left()
    };
    let long = Real::factorial(Rc::new(Int::from_i64(100_000)));
    for x in [whole(2).root(2), whole(3).ln().add(&whole(2).root(2)).exp(), long.mul(&whole(3).root(2))] {
        let fuel = &mut Fuel::new(1 << 40);
        price(&x, 100, fuel);
        let prices = [1, 2].map(|_| {
            Real::without_trace(fuel, |fuel| {
                let first = price(&x, 20_000, fuel);
                // What a part of the work leaves behind is taken back first, and not what was there before the part.
                let more = Real::without_trace(fuel, |fuel| price(&x, 40_000, fuel));
                assert!(price(&x, 20_000, fuel) < first / 4, "the digits from before the part are there");
                assert_eq!(price(&x, 40_000, fuel), more, "those of the part are not");
                (first, more)
            })
        });
        assert_eq!(prices[0], prices[1]);
        assert!(price(&x, 100, fuel) < prices[0].0 / 4, "the digits from before the work are there");
    }
}

/// A number made of tiny ones, long ones and others by up to so many operations inside each other, or none if there is no such number.
fn with_tiny_parts(random: &mut Random, depth: u64, fuel: &mut Fuel) -> Option<Real> {
    let whole = |n: i64| Real::from_rat(Rat::from(Int::from_i64(n)));
    let is_above_zero = |x: &Real, fuel: &mut Fuel| x.sign_within(3000, fuel).unwrap() == Some(Sign::Positive);
    if depth == 0 || random.below(8) == 0 {
        let short =
            Rat::new(Int::from_i64(1 + random.below(9) as i64), Int::from_i64(1 + random.below(9) as i64), fuel);
        let short = short.unwrap().unwrap();
        let power =
            |base, exponent, fuel: &mut Fuel| Rat::from(Int::from_i64(base)).pow(exponent, fuel).unwrap().unwrap();
        let factor = match random.below(8) {
            0 => power(10, 25, fuel),
            1 | 2 => power(10, -25, fuel),
            3 | 4 => power(10, -50, fuel),
            5 => power(7, -40, fuel),
            6 => power(10, -25, fuel).add(&Rat::from(Int::ONE), fuel).unwrap(),
            _ => Rat::from(Int::ONE),
        };
        return Some(match random.below(10) {
            0 => Real::pi(),
            1 => whole(2).root(2).mul(&Real::from_rat(factor)),
            _ => Real::from_rat(short.mul(&factor, fuel).unwrap()),
        });
    }
    let x = with_tiny_parts(random, depth - 1, fuel)?;
    Some(match random.below(14) {
        0 => x.sin(),
        1 => x.cos(),
        2 => x.atan(),
        3 if x.approx(0, fuel).unwrap().bits() < 8 => x.exp(),
        4 if is_above_zero(&x, fuel) => x.ln(),
        5 if is_above_zero(&x.add(&whole(1)), fuel) => x.add(&whole(1)).ln(),
        6 if is_above_zero(&x, fuel) => x.root(2 + random.below(3) as u32),
        7 if x.sign_within(3000, fuel).unwrap().is_some() => x.inv(),
        8 => x.neg(),
        9 => x.mul(&x),
        10 | 11 => x.add(&with_tiny_parts(random, depth - 1, fuel)?),
        12 => x.mul(&with_tiny_parts(random, depth - 1, fuel)?),
        13 => x.add(&with_tiny_parts(random, depth - 1, fuel)?.neg()),
        _ => return None,
    })
}

/// These are not so tiny that their digits could not be worked out in the usual way too, and what the series say is held against them: the
/// sign, and how far away from the number their sum may be.
#[test]
fn the_first_terms_of_series_are_no_further_off_than_they_say() {
    let (random, fuel) = (&mut Random::new(1), &mut Fuel::unlimited());
    let (mut told, mut closest) = (0, i64::MAX);
    for round in 0..ROUNDS {
        let Some(x) = with_tiny_parts(random, 1 + round % 5, fuel) else { continue };
        let (sign, found) = match x.by_series(&mut Fuel::new(1 << 27)) {
            Ok(None) | Err(Stop::Budget) => continue,
            found => found.unwrap().unwrap(),
        };
        let Operation::Near(sum, rest, _) = &found.0.operation else { panic!("round {round}: not by series") };
        assert_eq!(x.sign_within(20_000, fuel).unwrap(), Some(sign), "round {round}");
        // Some sums are the whole number, and their bound is far below all digits.
        let (rest, is_whole) = ((*rest).max(-4000), *rest < -4000);
        // Two numbers with an error of 1 each, and one part in a million of the bound.
        let bits = 22 - rest;
        let off = x.approx(bits, fuel).unwrap().sub(&sum.approx(bits, fuel).unwrap()).abs();
        let bound = Int::ONE.shl(22, fuel).unwrap().add(&Int::from_i64(2));
        assert!(off <= bound, "round {round}: 2^{} of 2^22", off.bits());
        // As many digits as the sum has, and more.
        for bits in [-3 - rest, 10 - rest, 60 - rest, 200 - rest].into_iter().filter(|_| !is_whole) {
            let off = found.approx(bits, fuel).unwrap().sub(&x.approx(bits, fuel).unwrap()).abs();
            assert!(off <= Int::from_i64(2), "round {round}: {off:?} with {bits} digits");
        }
        told += 1;
        if off.bits() > 2 {
            closest = closest.min(22 - off.bits() as i64);
        }
    }
    assert!(told > ROUNDS / 4, "{told} of {ROUNDS}");
    assert!(closest < 16, "nothing came closer to the bound than 2^{closest}");
}
