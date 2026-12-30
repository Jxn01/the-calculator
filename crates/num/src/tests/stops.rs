//! Work stops when the budget is used up, and a result that cannot fit is refused before any work.
#[path = "../../../../tools/clock.rs"]
mod clock;

use super::random::Random;
use crate::factor::{factor, few_primes};
use crate::value::IS_COMPARED;
use crate::{Fuel, Int, Nat, Outcome, Rat, Real, Stop, Value, consts, div, gcd, limb, mul, radix};
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

type Work<'a, T> = &'a dyn Fn(&mut Fuel) -> Result<T, Stop>;

fn answers(random: &mut Random, fuel: &mut Fuel) -> Vec<Result<String, Stop>> {
    let (a, b, c) = (random.nat(3000), random.nat(1500), random.nat(200));
    let (x, y) = (random.rat(400), random.rat(400));
    let digits = a.to_decimal(&mut Fuel::unlimited()).unwrap();
    let modulus = b.add(&Nat::from_u64(1));
    let show = |value: &dyn core::fmt::Debug| alloc::format!("{value:?}");
    let each: [Work<String>; 15] = [
        &|fuel| Ok(show(&a.mul(&b, fuel)?)),
        &|fuel| Ok(show(&a.div_rem(&b, fuel)?)),
        &|fuel| Ok(show(&a.gcd(&b, fuel)?)),
        &|fuel| Ok(show(&c.pow(9, fuel)?)),
        &|fuel| Ok(show(&a.mod_pow(&c, &modulus, fuel)?)),
        &|fuel| Ok(show(&a.root(3, fuel)?)),
        &|fuel| Ok(show(&Nat::factorial(300, fuel)?)),
        &|fuel| Ok(show(&Nat::parse(&digits, fuel)?)),
        &|fuel| a.to_decimal(fuel),
        &|fuel| Ok(show(&x.add(&y, fuel)?)),
        &|fuel| Ok(show(&x.mul(&y, fuel)?)),
        &|fuel| Ok(show(&x.div(&y, fuel)?)),
        &|fuel| Ok(show(&x.pow(-5, fuel)?)),
        &|fuel| Ok(show(&x.floor(fuel)?)),
        &|fuel| Ok(show(&x.terminating(fuel)?)),
    ];
    each.iter().map(|work| work(fuel)).collect()
}

#[test]
fn a_budget_decides_whether_there_is_an_answer_but_never_which() {
    let mut stopped = 0;
    for seed in 0..400 {
        let whole = answers(&mut Random::new(seed), &mut Fuel::unlimited());
        for units in [0, 40, 1000, 30_000, 1_000_000] {
            let part = answers(&mut Random::new(seed), &mut Fuel::new(units));
            for (index, (part, whole)) in part.iter().zip(&whole).enumerate() {
                assert!(whole.is_ok(), "seed {seed}, operation {index}: stopped without a limit");
                assert!(part == whole || *part == Err(Stop::Budget), "seed {seed}, operation {index}, {units} units");
                stopped += usize::from(part.is_err());
            }
        }
    }
    assert!(stopped > 1000, "the budgets were too generous to test anything: {stopped}");
}

#[test]
fn long_work_stops_at_once() {
    let a = Nat::from_u64(3).pow(1_000_000, &mut Fuel::unlimited()).unwrap();
    let b = a.add(&Nat::from_u64(1)).shr(700_000);
    // As long as `a`, so that the budget runs out in the many short steps of the gcd and not in one long division.
    let c = Nat::from_u64(7).pow(564_575, &mut Fuel::unlimited()).unwrap();
    let digits = "7".repeat(1_000_000);
    let work: [Work<()>; 10] = [
        &|fuel| a.mul(&b, fuel).map(drop),
        &|fuel| a.div_rem(&b, fuel).map(drop),
        &|fuel| a.gcd(&c, fuel).map(drop),
        &|fuel| b.pow(20, fuel).map(drop),
        &|fuel| b.mod_pow(&b, &a, fuel).map(drop),
        // The base leaves no remainder: a long row of steps that each do next to nothing.
        &|fuel| a.mod_pow(&b, &a, fuel).map(drop),
        &|fuel| a.root(2, fuel).map(drop),
        &|fuel| Nat::factorial(9_999_999, fuel).map(drop),
        &|fuel| Nat::parse(&digits, fuel).map(drop),
        &|fuel| a.to_decimal(fuel).map(drop),
    ];
    for (index, work) in work.iter().enumerate() {
        assert_eq!(work(&mut Fuel::new(1_000_000)), Err(Stop::Budget), "operation {index}");
    }
}

/// A loop of calls that each find nothing to do must still come to an end.
#[test]
fn work_on_nothing_costs_something() {
    let (zero, one) = (Nat::ZERO, Nat::from_u64(1));
    let work: [Work<()>; 15] = [
        &|fuel| zero.mul(&zero, fuel).map(drop),
        &|fuel| zero.div_rem(&one, fuel).map(drop),
        &|fuel| one.gcd(&zero, fuel).map(drop),
        &|fuel| zero.to_decimal(fuel).map(drop),
        &|fuel| Nat::parse("0", fuel).map(drop),
        &|fuel| Nat::parse("x", fuel).map(drop),
        &|fuel| zero.shl(5, fuel).map(drop),
        &|fuel| one.pow(0, fuel).map(drop),
        &|fuel| zero.pow(9, fuel).map(drop),
        &|fuel| one.root(1, fuel).map(drop),
        &|fuel| Nat::from_u64(9).root(100, fuel).map(drop),
        &|fuel| Int::ZERO.mul(&Int::ZERO, fuel).map(drop),
        &|fuel| Int::ZERO.div_rem(&Int::ONE, fuel).map(drop),
        &|fuel| Int::ZERO.gcd(&Int::ZERO, fuel).map(drop),
        &|fuel| Rat::from(Int::ONE).terminating(fuel).map(drop),
    ];
    for (index, work) in work.iter().enumerate() {
        assert_eq!(work(&mut Fuel::new(0)), Err(Stop::Budget), "operation {index}");
    }
}

/// The same few values in every type an operation may ask for.
struct Case {
    a: Nat,
    b: Nat,
    x: Int,
    y: Int,
    p: Rat,
    q: Rat,
    n: u64,
    text: &'static str,
}

type Call = (&'static str, fn(&Case, &mut Fuel));

/// Every public function that takes fuel, those of the crate below too.
const CALLS: [Call; 79] = [
    ("div::div_rem", |c, fuel| drop(div::div_rem(c.a.limbs(), c.b.add(&Nat::from_u64(1)).limbs(), fuel))),
    ("gcd::gcd", |c, fuel| drop(gcd::gcd(c.a.limbs(), c.b.limbs(), fuel))),
    ("limb::refuse", |_, fuel| _ = limb::refuse::<()>(fuel)),
    ("mul::mul", |c, fuel| drop(mul::mul(c.a.limbs(), c.b.limbs(), fuel))),
    ("radix::from_decimal", |c, fuel| drop(radix::from_decimal(c.text.trim_matches(['-', 'x']).as_bytes(), fuel))),
    ("radix::to_decimal", |c, fuel| drop(radix::to_decimal(c.a.limbs(), fuel))),
    ("factor::factor", |c, fuel| drop(factor(&c.a, fuel))),
    ("factor::few_primes", |c, fuel| drop(few_primes(&c.a, fuel))),
    ("Nat::shl", |c, fuel| drop(c.a.shl(c.n, fuel))),
    ("Nat::mul", |c, fuel| drop(c.a.mul(&c.b, fuel))),
    ("Nat::div_rem", |c, fuel| drop(c.a.div_rem(&c.b, fuel))),
    ("Nat::gcd", |c, fuel| drop(c.a.gcd(&c.b, fuel))),
    ("Nat::pow", |c, fuel| drop(c.a.pow(c.n, fuel))),
    ("Nat::mod_pow", |c, fuel| drop(c.a.mod_pow(&Nat::from_u64(c.n), &c.b, fuel))),
    ("Nat::root", |c, fuel| drop(c.a.root(c.n as u32, fuel))),
    ("Nat::factorial", |c, fuel| drop(Nat::factorial(c.n, fuel))),
    ("Nat::parse", |c, fuel| drop(Nat::parse(c.text, fuel))),
    ("Nat::to_decimal", |c, fuel| drop(c.a.to_decimal(fuel))),
    ("Int::mul", |c, fuel| drop(c.x.mul(&c.y, fuel))),
    ("Int::shl", |c, fuel| drop(c.x.shl(c.n, fuel))),
    ("Int::div_rem", |c, fuel| drop(c.x.div_rem(&c.y, fuel))),
    ("Int::div_rem_floor", |c, fuel| drop(c.x.div_rem_floor(&c.y, fuel))),
    ("Int::div_floor", |c, fuel| drop(c.x.div_floor(&c.y, fuel))),
    ("Int::gcd", |c, fuel| drop(c.x.gcd(&c.y, fuel))),
    ("Int::pow", |c, fuel| drop(c.x.pow(c.n, fuel))),
    ("Int::bits_of_power", |c, fuel| _ = c.x.bits_of_power(c.n, fuel)),
    ("Int::mod_pow", |c, fuel| drop(c.x.mod_pow(&Nat::from_u64(c.n), &c.b, fuel))),
    ("Int::root", |c, fuel| drop(c.x.root(c.n as u32, fuel))),
    ("Int::factorial", |c, fuel| drop(Int::factorial(c.n, fuel))),
    ("Int::parse", |c, fuel| drop(Int::parse(c.text, fuel))),
    ("Int::to_decimal", |c, fuel| drop(c.x.to_decimal(fuel))),
    ("Rat::new", |c, fuel| drop(Rat::new(c.x.clone(), c.y.clone(), fuel))),
    ("Rat::add", |c, fuel| drop(c.p.add(&c.q, fuel))),
    ("Rat::sub", |c, fuel| drop(c.p.sub(&c.q, fuel))),
    ("Rat::mul", |c, fuel| drop(c.p.mul(&c.q, fuel))),
    ("Rat::div", |c, fuel| drop(c.p.div(&c.q, fuel))),
    ("Rat::pow", |c, fuel| drop(c.p.pow(c.n as i64, fuel))),
    ("Rat::floor", |c, fuel| drop(c.p.floor(fuel))),
    ("Rat::terminating", |c, fuel| c.p.terminating(fuel).map_or((), |_| ())),
    ("consts::pi", |c, fuel| drop(consts::pi(c.n, fuel))),
    ("consts::e", |c, fuel| drop(consts::e(c.n, fuel))),
    ("consts::ln2", |c, fuel| drop(consts::ln2(c.n, fuel))),
    ("Real::approx", |c, fuel| drop(known_or_new(c).approx(c.n as i64, fuel))),
    ("Real::sign_within", |c, fuel| known_or_new(c).sign_within(c.n as i64, fuel).map_or((), |_| ())),
    // The price is that of the work.
    ("Real::without_trace", |c, fuel| {
        Real::without_trace(fuel, |fuel| known_or_new(c).sign_within(c.n as i64, fuel).map_or((), |_| ()))
    }),
    ("Real::msb", |c, fuel| known_or_new(c).msb(c.n as i64, fuel).map_or((), |_| ())),
    ("Value::sign", |c, fuel| value(c).sign(fuel).map_or((), |_| ())),
    ("Value::is_zero", |c, fuel| value(c).is_zero(fuel).map_or((), |_| ())),
    ("Value::whole", |c, fuel| drop(value(c).whole(fuel))),
    ("Value::abs", |c, fuel| drop(value(c).abs(fuel))),
    ("Value::fact", |c, fuel| drop(value(c).fact(fuel))),
    ("Value::exp", |c, fuel| drop(value(c).exp(fuel))),
    ("Value::ln", |c, fuel| drop(value(c).ln(fuel))),
    ("Value::sin", |c, fuel| drop(value(c).sin(fuel))),
    ("Value::cos", |c, fuel| drop(value(c).cos(fuel))),
    ("Value::tan", |c, fuel| drop(value(c).tan(fuel))),
    ("Value::atan", |c, fuel| drop(value(c).atan(fuel))),
    ("Value::asin", |c, fuel| drop(value(c).asin(fuel))),
    ("Value::acos", |c, fuel| drop(value(c).acos(fuel))),
    ("Value::sinh", |c, fuel| drop(value(c).sinh(fuel))),
    ("Value::cosh", |c, fuel| drop(value(c).cosh(fuel))),
    ("Value::tanh", |c, fuel| drop(value(c).tanh(fuel))),
    ("Value::asinh", |c, fuel| drop(value(c).asinh(fuel))),
    ("Value::acosh", |c, fuel| drop(value(c).acosh(fuel))),
    ("Value::atanh", |c, fuel| drop(value(c).atanh(fuel))),
    ("Real::ln_factorial", |c, fuel| drop(Real::ln_factorial(&c.x, fuel))),
    ("Value::long_factorial", |c, fuel| drop(Value::long_factorial(&c.x, fuel))),
    ("Value::as_root", |c, fuel| drop(value(c).as_root(fuel))),
    ("Value::minus_this", |c, fuel| drop(value(c).minus_this(fuel))),
    ("Value::add", |c, fuel| drop(value(c).add(&c.q.clone().into(), fuel))),
    ("Value::sub", |c, fuel| drop(value(c).sub(&c.q.clone().into(), fuel))),
    ("Value::mul", |c, fuel| drop(value(c).mul(&c.q.clone().into(), fuel))),
    ("Value::div", |c, fuel| drop(value(c).div(&c.q.clone().into(), fuel))),
    ("Value::rem", |c, fuel| drop(value(c).rem(&c.q.clone().into(), fuel))),
    ("Value::pow", |c, fuel| drop(value(c).pow(&c.q.clone().into(), fuel))),
    ("Value::root", |c, fuel| drop(value(c).root(&c.q.clone().into(), fuel))),
    ("Value::log", |c, fuel| drop(value(c).log(&c.q.clone().into(), fuel))),
    ("Value::visible_sign", |c, fuel| value(c).visible_sign(fuel).map_or((), |_| ())),
    ("Value::is_in_sight", |c, fuel| value(c).is_in_sight(fuel).map_or((), |_| ())),
];

/// A fraction, or with an odd `n` a number that is none.
fn value(case: &Case) -> Value {
    let p = Value::from(case.p.clone());
    match p.add(&Value::pi(), &mut Fuel::unlimited()) {
        Ok(Outcome::Val(sum)) if !case.n.is_multiple_of(2) => sum,
        _ => p,
    }
}

/// A real number that has been asked before and answers from its memory, or with an odd `n` a new one.
fn known_or_new(case: &Case) -> Real {
    let x = Real::from_rat(case.p.clone()).atan();
    if case.n.is_multiple_of(2) {
        x.approx(100, &mut Fuel::unlimited()).unwrap();
    }
    x
}

#[test]
fn every_call_that_takes_fuel_spends_some() {
    let mut free = BTreeMap::new();
    let unlimited = &mut Fuel::unlimited();
    let values = [Int::ZERO, Int::ONE, Int::from_i64(-1), Int::from_i64(-8), Int::ONE.shl(70, unlimited).unwrap()];
    for (x, y) in values.iter().flat_map(|x| values.iter().map(move |y| (x, y))) {
        for (n, text) in [(0, ""), (1, "0"), (2, "-"), (3, "7x"), (u32::MAX.into(), "12"), (u64::MAX, "-0")] {
            for den in [1, 3, 10].map(Int::from_i64) {
                let mut over = |x: &Int| Rat::new(x.clone(), den.clone(), unlimited).unwrap().unwrap();
                let (p, q) = (over(x), over(y));
                let case = Case { a: x.magnitude(), b: y.magnitude(), x: x.clone(), y: y.clone(), p, q, n, text };
                for (name, call) in CALLS {
                    let mut fuel = Fuel::new(1_000_000);
                    call(&case, &mut fuel);
                    if fuel.left() == 1_000_000 {
                        free.entry(name).or_insert(alloc::format!("{x:?}, {y:?}, {n}, {text:?}, over {den:?}"));
                    }
                }
            }
        }
    }
    assert!(free.is_empty(), "free for some values: {free:#?}");
}

/// The public functions of a module that take fuel, as `Type::name`, or `module::name` outside an `impl`.
fn takers(module: &str, source: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut owner = module;
    let mut rest = source;
    while let Some((line, below)) = rest.split_once('\n') {
        if let Some(block) = line.strip_prefix("impl").filter(|block| !block.ends_with("{}")) {
            owner = block.trim_end_matches(" {").rsplit(' ').next().unwrap();
        } else if line.starts_with('}') {
            owner = module;
        }
        // Only `const` and the like may stand between `pub` and `fn`, and the head may go on for some lines.
        let head = rest.split('{').next().unwrap();
        let mut words = head.split(['(', ';']).next().unwrap().split_whitespace();
        if line.trim_start().starts_with("pub ") && words.any(|word| word == "fn") && head.contains("mut Fuel") {
            found.push(alloc::format!("{owner}::{}", words.next().unwrap().split('<').next().unwrap()));
        }
        rest = below;
    }
    found
}

/// The modules whose functions a user of the crate can reach, without those that `Fuel` itself comes from.
fn public_modules(root: &str) -> Vec<&str> {
    let names = root.lines().filter_map(|line| line.strip_prefix("pub mod ").or(line.strip_prefix("pub use ")));
    let modules: BTreeSet<_> = names.filter_map(|name| name.split([':', ';']).next()).collect();
    modules.into_iter().filter(|module| !["fuel", "limbs"].contains(module)).collect()
}

/// So that a new function cannot be forgotten above. A new public module belongs into `sources`, its functions into `CALLS`.
#[test]
fn the_list_of_calls_that_take_fuel_is_complete() {
    let sources = [
        ("canon", include_str!("../canon.rs")),
        ("consts", include_str!("../consts.rs")),
        ("factor", include_str!("../factor.rs")),
        ("int", include_str!("../int.rs")),
        ("nat", include_str!("../nat.rs")),
        ("rat", include_str!("../rat.rs")),
        ("real", include_str!("../real.rs")),
        ("value", concat!(include_str!("../value.rs"), include_str!("../value/functions.rs"))),
    ];
    let below = [
        ("div", include_str!("../../../limbs/src/div.rs")),
        ("gcd", include_str!("../../../limbs/src/gcd.rs")),
        ("limb", include_str!("../../../limbs/src/limb.rs")),
        ("mul", include_str!("../../../limbs/src/mul.rs")),
        ("radix", include_str!("../../../limbs/src/radix.rs")),
    ];
    assert_eq!(public_modules(include_str!("../lib.rs")), sources.map(|(module, _)| module));
    assert_eq!(public_modules(include_str!("../../../limbs/src/lib.rs")), below.map(|(module, _)| module));
    let mut found: Vec<_> = sources.iter().chain(&below).flat_map(|(module, source)| takers(module, source)).collect();
    let mut listed: Vec<_> = CALLS.iter().map(|(name, _)| String::from(*name)).collect();
    found.sort();
    listed.sort();
    assert_eq!(listed, found);
}

#[test]
fn no_public_function_or_module_escapes_the_search() {
    let source = "
impl Nat {
    pub fn plain(&self, fuel: &mut Fuel) {}
    pub const fn constant(fuel: &mut Fuel) {}
    pub fn on_many_lines<const N: usize>(
        words: [u8; 2],
        fuel: &mut Fuel,
    ) {
    }
    pub fn free(&self) {}
    pub(crate) fn inner(fuel: &mut Fuel) {}
    fn private(fuel: &mut Fuel) {}
}

impl From<Nat> for Int {}

pub const LIMIT: u64 = 5;
pub fn outside(bits: u64, fuel: &mut Fuel) {}
";
    assert_eq!(takers("nat", source), ["Nat::plain", "Nat::constant", "Nat::on_many_lines", "nat::outside"]);
    let root = "mod div;\npub mod fuel;\npub mod real;\npub mod nat;\n\npub use fuel::{Fuel, Stop};\npub use limbs::Fuel;\npub use nat::Nat;\npub use div::x;\n";
    assert_eq!(public_modules(root), ["div", "nat", "real"]);
}

/// Answers that need no arithmetic still walk over the number, and pay for the walk.
#[test]
fn a_walk_over_a_long_number_is_paid_for() {
    let long = Nat::from_u64(3).pow(600_000, &mut Fuel::unlimited()).unwrap();
    let limbs = long.bits() / 32;
    let (int, digits) = (Int::from(long.clone()), "7".repeat(100_000) + "x");
    let part = Rat::new(Int::from_i64(-1), int.clone(), &mut Fuel::unlimited()).unwrap().unwrap();
    let (minus_one, minus_two, one) = (Int::from_i64(-1), Int::from_i64(-2), Nat::from_u64(1));
    let remembered = Real::from_rat(Rat::from(int.clone()));
    remembered.approx(100, &mut Fuel::unlimited()).unwrap();
    let work: [(Work<()>, u64); 15] = [
        (&|fuel| long.shl(0, fuel).map(drop), limbs),
        (&|fuel| long.pow(0, fuel).map(drop), limbs),
        (&|fuel| long.root(1, fuel).map(drop), limbs),
        (&|fuel| long.root(u32::MAX, fuel).map(drop), limbs),
        (&|fuel| Nat::parse(&digits, fuel).map(drop), digits.len() as u64),
        (&|fuel| int.shl(0, fuel).map(drop), limbs),
        (&|fuel| int.pow(0, fuel).map(drop), limbs),
        (&|fuel| int.root(1, fuel).map(drop), limbs),
        (&|fuel| Int::parse(&digits, fuel).map(drop), digits.len() as u64),
        (&|fuel| part.terminating(fuel).map(drop), limbs),
        // A short number on the left; the long one is walked over only to correct the result.
        (&|fuel| minus_one.div_floor(&int, fuel).map(drop), limbs),
        (&|fuel| minus_one.div_rem_floor(&int, fuel).map(drop), limbs),
        (&|fuel| part.floor(fuel).map(drop), limbs),
        (&|fuel| minus_two.mod_pow(&one, &long, fuel).map(drop), limbs),
        (&|fuel| remembered.approx(0, fuel).map(drop), limbs),
    ];
    for (index, (work, least)) in work.iter().enumerate() {
        let mut fuel = Fuel::new(1_000_000_000);
        work(&mut fuel).unwrap();
        assert!(1_000_000_000 - fuel.left() >= *least, "operation {index}");
    }
}

/// Something to ask about a number that is made of the first one, or of both.
type Question = fn(&Real, &Real, &mut Fuel) -> Result<Int, Stop>;

/// −2^n is a long run of zeros, and to round it down all of them would have to be read to see that nothing is cut off. Next to it stands
/// −(2^n + 1), where the first look ends such a search. Both take the same fuel, so they have to take about the same time.
#[test]
fn a_long_run_of_zeros_is_not_read_for_free() {
    const LENGTH: i64 = 1 << 24;
    let fuel = &mut Fuel::unlimited();
    let power = Int::ONE.shl(LENGTH as u64, fuel).unwrap();
    let numbers = [power.neg(), power.add(&Int::ONE).neg()].map(Rat::from);
    let third = Real::from_rat(Rat::new(Int::ONE, Int::from_i64(3), fuel).unwrap().unwrap());
    // Each asks for about a hundred digits of a new number made of the long one.
    let work: [(&str, Question); 7] = [
        ("atan", |x, _, fuel| x.atan().approx(100, fuel)),
        ("inv", |x, _, fuel| x.inv().approx(LENGTH + 100, fuel)),
        ("exp", |x, _, fuel| x.exp().approx(100, fuel)),
        ("neg", |x, _, fuel| x.neg().approx(100 - LENGTH, fuel)),
        ("add", |x, third, fuel| x.add(third).approx(100 - LENGTH, fuel)),
        ("mul", |x, third, fuel| x.mul(third).approx(100 - LENGTH, fuel)),
        ("approx", |x, _, fuel| x.approx(100 - LENGTH, fuel)),
    ];
    let mut free = Vec::new();
    let mut compare = |name, [zeros, control]: [f64; 2]| {
        if zeros > 10.0 * control {
            free.push(alloc::format!("{name}: {zeros:.1} ns for a unit of fuel, but {control:.1} without the zeros"));
        }
    };
    for (name, work) in work {
        let prices = numbers.each_ref().map(|number| {
            let known = Real::from_rat(number.clone());
            known.approx(0, &mut Fuel::unlimited()).unwrap();
            nanoseconds_per_unit(|fuel| work(&known, &third, fuel).map(drop))
        });
        compare(name, prices);
    }
    let prices = numbers.map(|number| {
        // Every question goes one digit further than what is remembered, so the fraction itself is rounded.
        let (new, bits) = (Real::from_rat(number), core::cell::Cell::new(100 - LENGTH));
        nanoseconds_per_unit(|fuel| new.approx(bits.replace(bits.get() + 1), fuel).map(drop))
    });
    compare("a new fraction", prices);
    assert!(free.is_empty(), "{free:#?}");
}

/// The least of several tries, as other programs may be running.
fn nanoseconds_per_unit(work: impl Fn(&mut Fuel) -> Result<(), Stop>) -> f64 {
    IS_COMPARED.set(false);
    let tries = (0..5).map(|_| {
        let (start, mut fuel) = (clock::worked(), Fuel::new(1_000_000_000));
        for _ in 0..20 {
            work(&mut fuel).unwrap();
        }
        (clock::worked() - start).as_nanos() as f64 / (1_000_000_000 - fuel.left()) as f64
    });
    let least = tries.fold(f64::INFINITY, f64::min);
    IS_COMPARED.set(true);
    least
}

/// The last powers and the last factorial of at most 2^29 binary digits, which are 64 MB, worked out with GMP.
#[test]
fn the_size_limit_is_found_to_the_digit_before_any_work() {
    assert_eq!(8 * Fuel::MAX_ALLOC, 1 << 29);
    let limits = [(3, 338_727_832), (10, 161_614_248), (0xffff_ffff, 16_777_216), (u64::MAX, 8_388_608)];
    for (base, last) in limits {
        let base = Nat::from_u64(base);
        assert_eq!(base.pow(last, &mut Fuel::new(1000)), Err(Stop::Budget), "{base:?}^{last}");
        assert_eq!(base.pow(last + 1, &mut Fuel::new(1000)), Err(Stop::TooBig), "{base:?}^{last} and one more");
    }
    let two = Nat::from_u64(2);
    assert_eq!(two.pow((1 << 29) - 1, &mut Fuel::unlimited()).unwrap().bits(), 1 << 29);
    assert_eq!(two.pow(1 << 29, &mut Fuel::unlimited()), Err(Stop::TooBig));
    assert_eq!(Nat::factorial(23_310_032, &mut Fuel::new(1000)), Err(Stop::Budget));
    assert_eq!(Nat::factorial(23_310_033, &mut Fuel::new(1000)), Err(Stop::TooBig));
}

#[test]
fn what_cannot_fit_is_refused_even_without_a_limit() {
    let fuel = &mut Fuel::unlimited();
    let nine = Nat::from_u64(9);
    assert_eq!(nine.pow(387_420_489, fuel), Err(Stop::TooBig));
    assert_eq!(nine.pow(u64::MAX, fuel), Err(Stop::TooBig));
    assert_eq!(Nat::from_u64(2).pow(u64::MAX, fuel), Err(Stop::TooBig));
    for n in [40_000_000, 1 << 32, u64::MAX] {
        assert_eq!(Nat::factorial(n, fuel), Err(Stop::TooBig), "{n}!");
    }
    let half = Nat::from_u64(1).shl(4 * Fuel::MAX_ALLOC + 64, fuel).unwrap();
    assert_eq!(half.mul(&half, fuel), Err(Stop::TooBig));
    assert_eq!(Int::from_i64(-9).pow(u64::MAX, fuel), Err(Stop::TooBig));
    assert_eq!(Int::from_i64(-1).shl(u64::MAX, fuel), Err(Stop::TooBig));
    let third = Rat::new(Int::from_i64(1), Int::from_i64(3), fuel).unwrap().unwrap();
    assert_eq!(third.pow(i64::MAX, fuel), Err(Stop::TooBig));
    assert_eq!(third.pow(i64::MIN, fuel), Err(Stop::TooBig));
}

/// A product of exactly 64 MB fits, one binary digit more does not; all pairs have together one limb more than that.
#[test]
fn the_last_product_that_fits() {
    let fuel = &mut Fuel::unlimited();
    let power = |bits| Nat::from_u64(1).shl(bits, &mut Fuel::unlimited()).unwrap();
    let most = 8 * Fuel::MAX_ALLOC;
    let long = power(most - 40).checked_sub(&Nat::from_u64(1)).unwrap();
    assert_eq!(long.mul(&power(40), fuel).unwrap().bits(), most);
    assert_eq!(long.mul(&power(41), fuel), Err(Stop::TooBig));
    let ones = Nat::from_u64((1 << 41) - 1);
    assert_eq!(long.mul(&ones, fuel), Err(Stop::TooBig));
    // Longer than the longest transform.
    let just_under = power(most / 2 + 20).checked_sub(&power(most / 2)).unwrap();
    assert_eq!(just_under.mul(&power(most / 2 - 20), fuel).unwrap(), just_under.shl(most / 2 - 20, fuel).unwrap());
}

#[test]
fn a_product_that_is_refused_has_cost_something() {
    let half = Nat::from_u64(1).shl(4 * Fuel::MAX_ALLOC, &mut Fuel::unlimited()).unwrap();
    assert_eq!(half.mul(&half, &mut Fuel::new(0)), Err(Stop::Budget));
    let mut fuel = Fuel::new(1000);
    assert_eq!(half.mul(&half, &mut fuel), Err(Stop::TooBig));
    assert!(fuel.left() < 1000);
}

/// A form with a long number in it is copied and compared again and again, so a unit of fuel must not buy more time than with a short one.
#[test]
fn long_numbers_in_forms_are_paid_for() {
    use super::value::{exp, ln, pi, sin, sq};
    type Make = fn(Value) -> Value;
    type Work = fn(&Value, &Value, &mut Fuel) -> Result<Outcome, Stop>;
    let with_root: Make = |x| x * sq(2) + pi();
    let work: [(&str, Make, Work); 9] = [
        ("whole", |x| x, |x, _, fuel| x.whole(fuel).map(|_| Outcome::Undefined)),
        ("abs", |x| x, |x, _, fuel| x.abs(fuel)),
        ("sinh", |x| x, |x, _, fuel| x.sinh(fuel)),
        ("sin", with_root, |x, _, fuel| x.sin(fuel)),
        ("add a root", with_root, |x, _, fuel| x.add(&sq(3), fuel)),
        ("subtract from a root", with_root, |x, _, fuel| sq(3).sub(x, fuel)),
        ("add the same power", |x| exp(x * sq(2)), |x, double, fuel| x.add(double, fuel)),
        ("add the same sine", |x| sin(x * sq(2)), |x, double, fuel| x.add(double, fuel)),
        ("add the same logarithm", ln, |x, double, fuel| x.add(double, fuel)),
    ];
    let mut free = Vec::new();
    for (name, make, work) in work {
        let price = |digits| {
            // Two numbers that are equal and share nothing.
            let [x, double] =
                [(); 2].map(|()| make(Int::ONE.shl(digits, &mut Fuel::unlimited()).unwrap().add(&Int::ONE).into()));
            nanoseconds_per_unit(|fuel| work(&x, &double, fuel).map(drop))
        };
        // The logarithm of a long number, its place on the circle and the first terms of a series with one are slow, so these are shorter.
        let longest = match name {
            "add the same sine" => 1 << 18,
            "add the same logarithm" | "sinh" => 1 << 21,
            "add the same power" => 1 << 27,
            _ => 1 << 28,
        };
        let (long, short) = (price(longest), price(4));
        if long > 10.0 * short {
            free.push(alloc::format!("{name}: {long:.0} ns for a unit of fuel, but {short:.0} with a short number"));
        }
    }
    assert!(free.is_empty(), "{free:#?}");
}
