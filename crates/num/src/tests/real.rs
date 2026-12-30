//! Real numbers against known digits, and how they remember, stop and stand up to long chains.
use crate::{CALL, Fuel, Int, Rat, Real, Sign, Stop};
use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

fn rat(num: i64, den: i64) -> Rat {
    Rat::new(Int::from_i64(num), Int::from_i64(den), &mut Fuel::unlimited()).unwrap().unwrap()
}

fn real(num: i64, den: i64) -> Real {
    Real::from_rat(rat(num, den))
}

fn power_of_ten(exponent: i64) -> Real {
    Real::from_rat(rat(10, 1).pow(exponent, &mut Fuel::unlimited()).unwrap().unwrap())
}

fn sub(a: &Real, b: &Real) -> Real {
    a.add(&b.neg())
}

fn div(a: &Real, b: &Real) -> Real {
    a.mul(&b.inv())
}

/// The first digits of `x`, cut off behind the place worth 10^−decimals. Both ends of what `approx` allows must have the same.
fn digits(x: &Real, decimals: i64) -> String {
    let fuel = &mut Fuel::unlimited();
    let bits = decimals * 10 / 3 + 120;
    let value = x.approx(bits, fuel).unwrap();
    let unit = rat(2, 1).pow(-bits, fuel).unwrap().unwrap();
    let place = rat(10, 1).pow(decimals, fuel).unwrap().unwrap().mul(&unit, fuel).unwrap();
    let mut cut = |end: Int| Rat::from(end).mul(&place, fuel).unwrap().floor(fuel).unwrap();
    let (low, high) = (cut(value.abs().sub(&Int::ONE)), cut(value.abs().add(&Int::ONE)));
    assert_eq!(low, high, "not decided at {bits} bits");
    let digits = low.to_decimal(fuel).unwrap();
    if value.signum() < 0 { "-".to_owned() + &digits } else { digits }
}

/// Each with 40 digits on which PARI and mpmath agree.
#[test]
fn forty_digits() {
    let one = real(1, 1);
    let nearly_a_quarter_turn = sub(&div(&Real::pi(), &real(2, 1)), &power_of_ten(-9));
    let cases = [
        ("sin 10^22", power_of_ten(22).sin(), 40, "-8522008497671888017727058937530293682617"),
        (
            "e^(pi sqrt 163)",
            Real::pi().mul(&real(163, 1).root(2)).exp(),
            22,
            "2625374126407687439999999999992500725971",
        ),
        (
            "tan(pi/2 - 10^-9)",
            div(&nearly_a_quarter_turn.sin(), &nearly_a_quarter_turn.cos()),
            31,
            "9999999999999999996666666666666666666444",
        ),
        (
            "sqrt(10^40 + 1) - 10^20",
            sub(&power_of_ten(40).add(&one).root(2), &power_of_ten(20)),
            60,
            "4999999999999999999999999999999999999999",
        ),
        ("e^-100", real(-100, 1).exp(), 83, "3720075976020835962959695803863118337358"),
        ("cos -3", real(-3, 1).cos(), 40, "-9899924966004454572715727947312613023936"),
        ("sin -10^-30", power_of_ten(-30).neg().sin(), 70, "-9999999999999999999999999999999999999999"),
        ("atan 10^30", power_of_ten(30).atan(), 39, "1570796326794896619231321691638751442098"),
        ("atan -2/3", real(-2, 3).atan(), 40, "-5880026035475675512456110806250854276017"),
        ("ln(1 + 10^-30)", one.add(&power_of_ten(-30)).ln(), 70, "9999999999999999999999999999995000000000"),
        ("ln 10^100", power_of_ten(100).ln(), 37, "2302585092994045684017991454684364207601"),
        ("ln 1/7", real(1, 7).ln(), 39, "-1945910149055313305105352743443179729637"),
        ("e^1000", real(1000, 1).exp(), -395, "1970071114017046993888879352243323125316"),
        ("e^(1/3)", real(1, 3).exp(), 39, "1395612425086089528628125319602586837597"),
        ("cube root of 3", real(3, 1).root(3), 39, "1442249570307408382321638310780109588391"),
        ("1000th root of 2", real(2, 1).root(1000), 39, "1000693387462580632537568639303859195708"),
        ("1/(e - pi)", sub(&one.exp(), &Real::pi()).inv(), 39, "-2362330327109234749813762307401302775056"),
        ("ln 2", real(2, 1).ln(), 40, "6931471805599453094172321214581765680755"),
        (
            "atan e^100 - pi/2",
            sub(&real(100, 1).exp().atan(), &div(&Real::pi(), &real(2, 1))),
            83,
            "-3720075976020835962959695803863118337358",
        ),
    ];
    for (name, x, decimals, expected) in cases {
        assert_eq!(digits(&x, decimals), expected, "{name}");
    }
}

#[test]
fn a_thousand_digits_of_a_root() {
    let digits = digits(&real(2, 1).root(2), 1000);
    assert_eq!(&digits[digits.len() - 10..], "9518488472");
}

/// e^(10^9) has 434,294,482 digits before the point, but its first ones take only as much work as those of any other number.
#[test]
fn the_first_digits_of_a_giant_and_of_its_inverse() {
    let fuel = &mut Fuel::new(1_000_000);
    let giant = real(1_000_000_000, 1).exp();
    let place = real(10, 1).ln().mul(&real(-434_294_442, 1)).exp();
    let scaled = giant.mul(&place).approx(20, fuel).unwrap();
    let expected = Int::parse("8002981770660972533041909374365000688782", fuel).unwrap().unwrap();
    assert!(scaled.sub(&expected.shl(20, fuel).unwrap()).abs() <= Int::ONE.shl(20, fuel).unwrap());
    assert_eq!(giant.msb(0, fuel), Ok(Some(1_442_695_040)));
    assert_eq!(giant.inv().msb(-2_000_000_000, fuel), Ok(Some(-1_442_695_041)));
    assert_eq!(real(-1_000_000_000, 1).exp().msb(-2_000_000_000, fuel), Ok(Some(-1_442_695_041)));
}

#[test]
fn a_giant_in_full_stops_quickly() {
    let fuel = &mut Fuel::new(1_000_000);
    let giant = real(1_000_000_000, 1);
    assert_eq!(giant.exp().approx(0, fuel), Err(Stop::TooBig));
    assert_eq!(giant.exp().sin().approx(100, fuel), Err(Stop::TooBig));
    // At 100 digits after the point the inverse is zero, which is right to less than a unit. Its first digit is a billion places on.
    assert_eq!(giant.neg().exp().approx(100, fuel), Ok(Int::ZERO));
    assert_eq!(giant.neg().exp().sign_within(100, fuel), Ok(None));
    assert_eq!(giant.neg().exp().approx(5_000_000_000, fuel), Err(Stop::TooBig));
    assert_eq!(giant.exp().exp().approx(0, fuel), Err(Stop::TooBig));
    assert_eq!(giant.exp().neg().exp().approx(1000, fuel), Ok(Int::ZERO));
    assert!(fuel.left() > 900_000, "these take no work: {}", fuel.left());
    let huge = power_of_ten(1_000_000);
    assert_eq!(huge.sin().approx(100, &mut Fuel::new(10_000_000)), Err(Stop::Budget));
    assert_eq!(huge.exp().approx(100, &mut Fuel::new(10_000_000)), Err(Stop::TooBig));
    let digits = huge.atan().approx(100, &mut Fuel::new(10_000_000)).unwrap();
    assert_eq!(digits, div(&Real::pi(), &real(2, 1)).approx(100, &mut Fuel::unlimited()).unwrap());
}

/// The bound on the size of a number depends on how it was made, and whether there is an e^x must not.
#[test]
fn equal_exponents_are_treated_alike() {
    const LIMIT: i64 = 1 << 40;
    let (zero, pi) = (real(0, 1), Real::pi());
    let made_of = |x: i64| {
        let x = real(x, 1);
        [
            x.clone(),
            x.add(&zero),
            sub(&x.add(&pi), &pi),
            x.mul(&real(1, 7)).mul(&real(7, 1)),
            x.mul(&pi.sin().exp()),
            x.neg().inv().inv().neg(),
            (0..6).fold(x.mul(&real(1, 64)), |sum, _| sum.add(&sum)),
        ]
    };
    for size in [LIMIT / 2, LIMIT / 4 * 3, LIMIT - 1, LIMIT, LIMIT + 1, LIMIT / 2 * 3, LIMIT * 2 - 1, LIMIT * 2] {
        for x in [size, -size] {
            let fuel = &mut Fuel::new(10_000_000);
            let known = made_of(x).map(|x| x.exp().msb(i64::MIN, fuel));
            if size > LIMIT {
                assert_eq!(known, [Err(Stop::TooBig); 7], "e^{x}");
                continue;
            }
            // log2(e) · 2^60, rounded down.
            let place = ((i128::from(x) * 1_663_314_137_230_540_311) >> 60) as i64;
            for (way, found) in known.into_iter().enumerate() {
                let found = found.unwrap().unwrap();
                assert!((place - 1..=place).contains(&found), "e^{x}, made in way {way}: {found} for {place}");
            }
        }
    }
    // Far below the limit nothing but that is known, and it is enough for all digits that anyone can ask for.
    for x in made_of(-2 * LIMIT) {
        assert_eq!(x.exp().approx(LIMIT, &mut Fuel::new(1_000_000)), Ok(Int::ZERO));
        assert_eq!(x.exp().sign_within(LIMIT, &mut Fuel::new(1_000_000)), Ok(None));
        assert_eq!(x.exp().approx(LIMIT + 1000, &mut Fuel::new(1_000_000)), Err(Stop::TooBig));
    }
}

#[test]
fn what_has_no_value_stops() {
    let zero = real(0, 1);
    // Zero as well, but nothing short of all digits shows it.
    let hidden = sub(&Real::pi(), &Real::pi());
    let (minus, tiny_minus) = (real(-1, 1), power_of_ten(-50).neg());
    let without_value = [
        zero.inv(),
        hidden.inv(),
        zero.mul(&Real::pi()).inv(),
        zero.ln(),
        hidden.ln(),
        minus.ln(),
        tiny_minus.ln(),
        minus.root(2),
        minus.root(3),
        minus.root(1000),
        real(5, 1).root(0),
    ];
    for (index, x) in without_value.iter().enumerate() {
        let further = [x.clone(), x.exp(), x.neg().atan(), x.mul(&Real::pi()).add(x)];
        for x in further {
            for bits in [200, 0] {
                assert!(x.approx(bits, &mut Fuel::new(3_000_000)).is_err(), "number {index}");
            }
            assert!(x.msb(-200, &mut Fuel::new(3_000_000)).is_err(), "number {index}");
            assert!(x.sign_within(200, &mut Fuel::new(3_000_000)).is_err(), "number {index}");
        }
    }
    // Where the sign shows, no budget helps.
    for x in [minus.ln(), tiny_minus.ln(), minus.root(2), minus.root(1000), real(5, 1).root(0), zero.inv(), zero.ln()] {
        assert_eq!(x.approx(200, &mut Fuel::new(3_000_000)), Err(Stop::TooBig));
    }
    // Too small to be seen as a number below zero, and then seen.
    let root = tiny_minus.root(2);
    assert_eq!(root.approx(50, &mut Fuel::unlimited()), Ok(Int::ZERO));
    assert_eq!(root.approx(100, &mut Fuel::unlimited()), Err(Stop::TooBig));
    // Where zero is allowed it is zero, also if it does not show.
    let fuel = &mut Fuel::new(3_000_000);
    for zero in [zero, hidden] {
        for x in [zero.root(2), zero.root(5), zero.sin(), zero.atan(), zero.mul(&real(7, 3)), zero.neg()] {
            assert!(x.approx(300, fuel).unwrap().abs() <= Int::ONE);
            assert_eq!(x.sign_within(300, fuel), Ok(None));
            assert_eq!(x.msb(-300, fuel), Ok(None));
        }
        for x in [zero.exp(), zero.cos()] {
            assert!(x.approx(300, fuel).unwrap().sub(&Int::ONE.shl(300, fuel).unwrap()).abs() <= Int::ONE);
        }
    }
}

#[test]
fn signs_and_highest_digits() {
    let fuel = &mut Fuel::unlimited();
    let small = sub(&power_of_ten(40).add(&real(1, 1)).root(2), &power_of_ten(20));
    // 5 · 10^−21 is 1.47 · 2^−68.
    assert_eq!(small.msb(-1000, fuel), Ok(Some(-68)));
    assert_eq!(small.neg().sign_within(100, fuel), Ok(Some(Sign::Negative)));
    let small = sub(&power_of_ten(40).add(&real(1, 1)).root(2), &power_of_ten(20));
    assert_eq!(small.sign_within(60, fuel), Ok(None));
    assert_eq!(small.msb(-60, fuel), Ok(None));
    assert_eq!(small.sign_within(80, fuel), Ok(Some(Sign::Positive)));
    for (num, den) in [(1, 1), (3, 1), (4, 1), (-5, 1), (1, 3), (-1, 1024), (1023, 1024), (i64::MAX, 1), (1, i64::MAX)]
    {
        let msb = real(num, den).msb(-100, fuel).unwrap().unwrap();
        let ratio = rat(num, den).abs().mul(&rat(2, 1).pow(-msb, fuel).unwrap().unwrap(), fuel).unwrap();
        assert!((1..4).contains(&ratio.floor(fuel).unwrap().to_i64().unwrap()), "{num}/{den}: {msb}");
        let sign = if num < 0 { Sign::Negative } else { Sign::Positive };
        assert_eq!(real(num, den).sign_within(100, fuel), Ok(Some(sign)));
    }
}

#[test]
fn every_precision_there_is() {
    let fuel = &mut Fuel::new(100_000_000);
    let numbers = [
        real(-7, 3),
        Real::pi(),
        real(1, 1).exp(),
        real(2, 1).ln(),
        real(-7, 3).exp(),
        real(7, 3).root(2),
        real(7, 3).root(77),
        real(7, 3).ln(),
        real(7, 3).sin().add(&Real::pi()),
        real(7, 3).cos().inv(),
        real(700, 3).atan().mul(&real(1, 9)),
    ];
    for (index, x) in numbers.iter().enumerate() {
        for bits in [i64::MIN, i64::MIN + 1, -(1 << 60), -1000, -4] {
            assert!(x.approx(bits, fuel).unwrap().abs() <= Int::ONE, "number {index}, {bits} bits");
        }
        for bits in [1 << 40, 1 << 60, i64::MAX - 1, i64::MAX] {
            assert_eq!(x.approx(bits, fuel), Err(Stop::TooBig), "number {index}, {bits} bits");
        }
        for floor in [i64::MIN, i64::MAX] {
            // What is known already is also said when nobody asks for so little.
            assert!(x.msb(floor, fuel).unwrap().is_some(), "number {index}, down to {floor}");
        }
        assert!(x.sign_within(i64::MAX, fuel).unwrap().is_some(), "number {index}");
    }
    assert_eq!(numbers[0].approx(-1, fuel).unwrap(), Int::from_i64(-1));
    let large = power_of_ten(300).root(2);
    let top = large.approx(-480, fuel).unwrap().sub(&Int::from_i64(10).pow(150, fuel).unwrap().shr(480));
    assert!(top.abs() <= Int::ONE);
}

fn spent(work: impl FnOnce(&mut Fuel)) -> u64 {
    let mut fuel = Fuel::new(u64::MAX);
    work(&mut fuel);
    u64::MAX - fuel.left()
}

#[test]
fn what_is_known_is_not_worked_out_again() {
    let x = real(3, 7).sin().exp();
    let first = spent(|fuel| drop(x.approx(1000, fuel).unwrap()));
    for bits in [1000, 999, 500, 3, -5] {
        let again = spent(|fuel| drop(x.approx(bits, fuel).unwrap()));
        assert!(again <= 2 * CALL, "{bits} bits: {again} against {first}");
    }
    // The other holder of the same number profits as well, and so does an expression with it in many places.
    let copy = real(3, 7).sin().exp();
    let mut sum = copy.clone();
    for _ in 0..50 {
        sum = sum.add(&copy);
    }
    let all = spent(|fuel| drop(sum.approx(900, fuel).unwrap()));
    assert!(all < 2 * first, "{all} against {first}");
    assert!(spent(|fuel| drop(copy.approx(900, fuel).unwrap())) <= 2 * CALL);
}

/// e^(1/3) lies so close to 1 that no power of two has to be taken out of it, which e^(2/5) needs ln 2 for.
#[test]
fn a_small_exponent_does_without_ln_2() {
    let cost = |x: Real| spent(|fuel| drop(x.exp().approx(1000, fuel).unwrap()));
    let ln2 = spent(|fuel| drop(crate::consts::ln2(1000, fuel).unwrap()));
    assert!(cost(real(1, 3)) + ln2 / 2 < cost(real(2, 5)));
}

/// Every level uses the one below twice, with different needs: without a memory, or with one that is asked for a little more each time,
/// the work would double from level to level.
#[test]
fn a_ladder_of_shared_numbers_is_climbed_once() {
    let mut x = real(1, 3);
    for _ in 0..200 {
        x = x.sin().add(&x.mul(&real(1, 2)));
    }
    assert!(x.approx(100, &mut Fuel::new(40_000_000)).is_ok());
}

#[test]
fn after_a_stop_the_same_number_answers_as_a_new_one() {
    let build = || {
        let x = sub(&real(2, 1).root(2), &real(7, 5)).ln().sin();
        x.exp().add(&x.atan().mul(&x)).add(&real(1, 1).add(&x.cos()).inv())
    };
    let expected = build().approx(700, &mut Fuel::unlimited()).unwrap();
    let whole = spent(|fuel| drop(build().approx(700, fuel).unwrap()));
    let mut stops = 0;
    let patient = build();
    for budget in (0..whole).step_by(whole as usize / 300) {
        let x = build();
        assert_eq!(x.approx(700, &mut Fuel::new(budget)), Err(Stop::Budget), "{budget} of {whole}");
        assert_eq!(x.approx(700, &mut Fuel::unlimited()).unwrap(), expected, "after a stop at {budget} of {whole}");
        // The same number stopped again and again gets ahead each time, and is right at the end.
        stops += u32::from(patient.approx(700, &mut Fuel::new(budget)).is_err());
    }
    assert!(stops > 10, "{stops}");
    assert_eq!(patient.approx(700, &mut Fuel::unlimited()).unwrap(), expected);
}

/// Every term is worked out to the same number of digits, just enough for the error of all of them together.
#[test]
fn a_sum_costs_as_much_as_its_terms() {
    let cost = |terms| {
        let sum = (2..=terms).fold(real(1, 1), |sum, n| sum.add(&real(1, n)));
        spent(|fuel| drop(sum.approx(100, fuel).unwrap()))
    };
    let (short, long) = (cost(100), cost(10_000));
    assert!(long < 110 * short, "{short} for a hundred terms, {long} for ten thousand");
}

/// One look at each link is enough. With a second one each time, the links far down would be worked out a thousand times.
#[test]
fn a_chain_is_worked_out_once() {
    let links: [fn(&Real) -> Real; 5] =
        [Real::sin, Real::cos, Real::atan, |x| x.mul(x).root(3), |x| x.add(&real(1, 1)).inv()];
    for (index, link) in links.iter().enumerate() {
        let x = (0..1000).fold(real(1, 1), |x, _| link(&x));
        assert!(x.approx(50, &mut Fuel::new(400_000_000)).is_ok(), "chain {index}");
    }
}

/// The bound on the size of a factor may be off by a part of a digit. A power has to notice that, or it would be off by as many times that.
#[test]
fn the_size_of_a_tiny_power_is_known_from_the_start() {
    let power = |x: &Real, squarings| (0..squarings).fold(x.clone(), |x, _| x.mul(&x));
    let cost = |x: &Real| spent(|fuel| assert!(x.msb(i64::MIN, fuel).unwrap().is_some()));
    // Of e^-1, of √2 − 1 and of √2 − 1.41421356237309504 the highest digit: the exponents are 2^24 times their logarithms to base 2.
    let long = real(141_421_356_237_309_504, 100_000_000_000_000_000);
    let cases = [
        (real(-1, 1).exp(), -24_204_407),
        (sub(&real(2, 1).root(2), &real(1, 1)), -21_333_125),
        (sub(&real(2, 1).root(2), &long), -950_545_475),
    ];
    for (x, highest) in cases {
        let tiny = power(&x, 24);
        let price = cost(&tiny);
        assert!(price < 300_000, "{price}");
        assert_eq!(tiny.msb(i64::MIN, &mut Fuel::unlimited()), Ok(Some(highest)));
    }
}

/// The digits are from mpmath's `loggamma`.
#[test]
fn logarithms_of_factorials() {
    let ln = |n: &Int| Real::ln_factorial(n, &mut Fuel::unlimited()).unwrap();
    let ten_to = |n| Int::from_i64(10).pow(n, &mut Fuel::unlimited()).unwrap();
    for (n, expected) in [
        (Int::from_i64(20), "423356164607534850296598759707099218573680"),
        // Up to here it is the logarithm of a number in hand, from there on the series.
        (Int::from_i64(1024), "60782118847500501140482099407497274020499516"),
        (Int::from_i64(1025), "60851443326416226226012782227892171849173793"),
        (Int::from_i64(205_023), "23025952211835073346012981378040705598665622622"),
        (ten_to(12), "266310211159432826573070664863915921030110629997640742"),
    ] {
        assert_eq!(digits(&ln(&n), 40), expected, "{n:?}");
    }
    for n in [Int::ZERO, Int::ONE] {
        assert_eq!(ln(&n).sign_within(1000, &mut Fuel::unlimited()), Ok(None));
    }
    let to_a_hundred_places = ln(&ten_to(40)).approx(100, &mut Fuel::unlimited()).unwrap();
    let expected = "1154872844081907876161864575024922437377542246473646212175208334354619544";
    let expected = Int::parse(expected, &mut Fuel::unlimited()).unwrap().unwrap();
    assert!(to_a_hundred_places.sub(&expected).abs() <= Int::ONE);
    // The last of a thousand digits.
    assert!(digits(&ln(&Int::from_i64(205_023)), 1005).ends_with("8900045089365908667006385149550261490488"));
    // Where the series ends there is no answer, and no wrong one.
    assert_eq!(ln(&Int::from_i64(1025)).approx(1 << 20, &mut Fuel::unlimited()), Err(Stop::TooBig));
    assert!(Real::ln_factorial(&Int::from_i64(-5000), &mut Fuel::unlimited()).is_err());
}

/// The sine and the arctangent of a tiny number have the digits of that number, and those of its third power much further down.
#[test]
fn functions_of_tiny_numbers_cost_no_more_than_their_digits() {
    let third = real(1, 3);
    let tiny = |squarings: i32| (0..squarings).fold(third.clone(), |x, _| x.mul(&x));
    for function in [Real::sin, Real::atan] {
        let y = function(&tiny(28));
        let price = spent(|fuel| assert!(y.msb(i64::MIN, fuel).unwrap().is_some()));
        assert!(price < 300_000, "{price}");
        let (place, x) = (y.msb(i64::MIN, &mut Fuel::unlimited()).unwrap().unwrap(), tiny(28));
        let [y, x] = [y, x].map(|z| z.approx(200 - place, &mut Fuel::unlimited()).unwrap());
        assert!(y.sub(&x).abs() <= Int::from_i64(2));
    }
    // x − x³ ÷ 6 and x − x³ ÷ 3 around the number of digits where the third power begins to count.
    let x = tiny(6);
    for bits in 280..320 {
        for (function, part) in [(Real::sin as fn(&Real) -> Real, 6), (Real::atan, 3)] {
            let expected =
                sub(&x, &x.mul(&x).mul(&x).mul(&real(1, part))).approx(bits + 20, &mut Fuel::unlimited()).unwrap();
            let y = function(&x).approx(bits, &mut Fuel::unlimited()).unwrap().shl(20, &mut Fuel::unlimited()).unwrap();
            assert!(y.sub(&expected).abs() <= Int::from_i64((1 << 20) + 1), "{bits}");
        }
    }
}

/// Runs with little room, as a browser may give it.
fn on_a_small_stack(work: fn()) {
    std::thread::Builder::new().stack_size(256 << 10).spawn(work).unwrap().join().unwrap();
}

const LINKS: i64 = 10_000;

#[test]
fn a_long_sum_on_a_small_stack() {
    on_a_small_stack(|| {
        let mut sum = real(1, 1);
        for n in 2..=LINKS {
            sum = sum.add(&real(1, n));
        }
        let copy = sum.clone();
        assert_eq!(digits(&sum, 39), "9787606036044382264178477904851605334859");
        drop(sum);
        assert_eq!(copy.msb(0, &mut Fuel::unlimited()), Ok(Some(3)));
    });
}

#[test]
fn long_chains_of_everything_on_a_small_stack() {
    on_a_small_stack(|| {
        // 1/(1 + 1/(1 + …)) comes to the golden ratio less one.
        let one = real(1, 1);
        let mut fraction = one.clone();
        for _ in 0..LINKS / 2 {
            fraction = one.add(&fraction).inv();
        }
        assert_eq!(digits(&fraction, 40), "6180339887498948482045868343656381177203");
        let links: [fn(&Real) -> Real; 9] = [
            Real::neg,
            Real::sin,
            Real::cos,
            Real::atan,
            |x| x.mul(x),
            |x| x.mul(&real(1, 3)).exp(),
            |x| x.mul(x).root(3),
            |x| x.mul(x).add(&real(1, 7)).ln(),
            |x| x.add(x),
        ];
        let mut chains: Vec<Real> = links.iter().map(|link| (0..LINKS).fold(one.clone(), |x, _| link(&x))).collect();
        chains.push((0..LINKS as usize).fold(one, |x, i| links[i % links.len()](&x)));
        for (index, x) in chains.iter().enumerate() {
            // Some of these are worked out and the others use up the budget, but none of them fills the stack.
            let answer = x.approx(50, &mut Fuel::new(20_000_000));
            assert!(!matches!(answer, Err(Stop::TooBig)) || index == 8, "chain {index}: {answer:?}");
        }
    });
}

/// Many numbers can be made of one long fraction without a copy of it.
#[test]
fn a_shared_fraction_is_not_copied() {
    let fraction = alloc::rc::Rc::new(Rat::from(Int::from_i64(7)));
    let numbers = [(); 3].map(|()| Real::from_rat(fraction.clone()));
    assert_eq!(alloc::rc::Rc::strong_count(&fraction), 4);
    assert_eq!(numbers[2].approx(0, &mut Fuel::unlimited()), Ok(Int::from_i64(7)));
}
