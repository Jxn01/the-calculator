//! The long digits here were agreed on by PARI, or by mpmath and Python's own whole numbers.
mod small;

use super::remainder::totient;
use super::*;
use crate::show::decimal;
use std::format;
use std::string::{String, ToString};

fn n(value: i64) -> Huge {
    Int::from_i64(value).into()
}

fn q(top: i64, bottom: i64) -> Huge {
    Rat::new(Int::from_i64(top), Int::from_i64(bottom), &mut Fuel::unlimited()).unwrap().unwrap().into()
}

/// `a^b^c^…`
fn tower(numbers: &[i64]) -> Huge {
    let mut from_the_top = numbers.iter().rev();
    let top = n(*from_the_top.next().unwrap());
    from_the_top.fold(top, |exponent, base| pow(n(*base), exponent))
}

macro_rules! operations {
    ($($name:ident)*) => {$(
        fn $name(x: Huge, y: Huge) -> Huge {
            x.$name(&y, &mut Fuel::unlimited()).unwrap()
        }
    )*};
}
operations! { add sub mul div pow }

fn fact(x: Huge) -> Huge {
    x.factorial(&mut Fuel::unlimited()).unwrap()
}

/// `count/first/last`, with a `?` for what is left out, or the digits if it is not that long.
fn text(x: &Huge) -> String {
    let fuel = &mut Fuel::new(200_000_000);
    match x.answer(fuel) {
        Ok(Answer::Long(Long { negative, count, first, last })) => {
            let or = |part: Option<String>| part.unwrap_or("?".to_string());
            format!("{}{}/{}/{last}", if negative { "-" } else { "" }, or(count), or(first))
        }
        Ok(Answer::Fraction(value)) => {
            format!("{}/{}", value.num().to_decimal(fuel).unwrap(), value.den().to_decimal(fuel).unwrap())
        }
        Ok(Answer::Number(mut shown)) => {
            let w = shown.write(40, fuel).unwrap();
            let (sign, more) = (if w.negative { "-" } else { "" }, if w.more { "…" } else { "" });
            format!("{sign}{}.{}{more}e{}", w.int, w.frac, w.e)
        }
        Err(stop) => format!("{stop:?}"),
    }
}

#[track_caller]
fn says(x: Huge, expected: &str) {
    assert_eq!(text(&x), expected);
}

const LAST_OF_9_9_9: &str = "99359681422627177289";

#[test]
fn powers_too_long_to_write_have_a_count_first_and_last_digits() {
    says(tower(&[9, 9, 9]), "369693100/42812477317574704803/99359681422627177289");
    says(tower(&[8, 8, 8]), "15151336/60145207536513920379/25397555555421126656");
    says(tower(&[3, 3, 3, 3]), "3638334640025/12580142906274913178/06738945776100739387");
    says(tower(&[2, 1_000_000_000]), "301029996/46129760011690693931/91606821041787109376");
    says(
        pow(n(7), tower(&[10, 100])),
        "8450980400142568307122162585926361934835723963239654065036349537182534399020791660661115278474885734/\
         25956318868975222842/00000000000000000001",
    );
    says(tower(&[-9, 9, 9]), &("-369693100/42812477317574704803/".to_string() + LAST_OF_9_9_9));
    says(pow(n(-9), add(tower(&[9, 9]), n(1))), &text(&pow(n(9), n(387_420_490))));
}

#[test]
fn towers_too_high_for_a_count_still_have_last_digits() {
    says(tower(&[9, 9, 9, 9]), "?/?/40828233401045865289");
    says(tower(&[2; 7]), "?/?/13010766659621748736");
    says(tower(&[10; 4]), "?/?/00000000000000000000");
    says(tower(&[12; 9]), "?/?/07218734863054012416");
    says(tower(&[7; 30]), "?/?/43331265511565172343");
    says(tower(&[15, 14, 13, 12]), "?/?/92256259918212890625");
    says(tower(&[-3, 3, 3, 3, 3]), "-?/?/15006939489660355387");
    says(add(tower(&[9, 9, 9, 9]), n(11)), "?/?/40828233401045865300");
    says(sub(n(11), tower(&[9, 9, 9, 9])), "-?/?/40828233401045865278");
    // The same number by another way.
    says(pow(tower(&[3, 9, 9, 9]), n(2)), "?/?/40828233401045865289");
}

#[test]
fn powers_of_ten_are_exact_and_so_are_their_neighbours() {
    let googolplex = tower(&[10, 10, 100]);
    let zeros = "0".repeat(20);
    let count = "1".to_string() + &"0".repeat(99);
    says(tower(&[10, 10, 10]), &format!("10000000001/1{}/{zeros}", &zeros[1..]));
    says(googolplex.clone(), &format!("{count}1/1{}/{zeros}", &zeros[1..]));
    says(sub(tower(&[10, 10, 10]), n(1)), "10000000000/99999999999999999999/99999999999999999999");
    says(add(tower(&[10, 10, 10]), n(1)), "10000000001/10000000000000000000/00000000000000000001");
    says(sub(googolplex, n(1)), &format!("{count}0/99999999999999999999/99999999999999999999"));
    says(mul(n(6), tower(&[10, 999_999_999])), &format!("1000000000/6{}/{zeros}", &zeros[1..]));
    says(sub(mul(n(6), tower(&[10, 999_999_999])), n(7)), "1000000000/59999999999999999999/99999999999999999993");
    says(pow(n(20), tower(&[10, 10])), &text(&mul(tower(&[2, 10, 10]), tower(&[10, 10, 10]))));
}

#[test]
fn sums_and_products_with_small_numbers() {
    let long = || tower(&[9, 9, 9]);
    says(mul(long(), n(2)), "369693100/85624954635149409607/98719362845254354578");
    says(div(long(), n(3)), "369693100/14270825772524901601/66453227140875725763");
    says(div(long(), n(-3)), "-369693100/14270825772524901601/66453227140875725763");
    says(add(long(), n(1)), "369693100/42812477317574704803/99359681422627177290");
    says(add(long(), tower(&[8, 8, 8])), "369693100/42812477317574704803/24757236978048303945");
    says(sub(long(), long()), "0/1");
    says(sub(add(long(), n(5)), long()), "5/1");
    says(div(long(), tower(&[9, 387_420_487])), "81/1");
    says(div(add(long(), n(1)), n(2)), &text(&add(div(sub(long(), n(1)), n(2)), n(1))));
    // Not a whole number, and too long before the mark.
    says(div(long(), n(2)), "TooBig");
    says(add(long(), q(1, 2)), "TooBig");
    says(sub(add(long(), q(1, 2)), long()), "1/2");
    says(mul(div(long(), n(2)), n(4)), "369693100/85624954635149409607/98719362845254354578");
    says(pow(tower(&[10, 1_000_003]), n(0)), "1/1");
    // The factors go into the bases, and out again. Without a memory, twice as much work with every storey.
    says(sub(tower(&[12; 40]), tower(&[12; 40])), "0/1");
    says(sub(sub(mul(n(3), long()), mul(n(2), long())), long()), "0/1");
    let dozen = || tower(&[12, 12, 12, 12]);
    says(sub(add(dozen(), dozen()), sub(mul(n(3), dozen()), dozen())), "0/1");
    says(div(add(long(), n(1)), add(long(), n(1))), "1/1");
}

#[test]
fn factorials_too_long_to_write() {
    says(fact(n(1_000_000_000)), "8565705523/99046265792229937372/00000000000000000000");
    says(fact(n(9_999_999)), "65657053/12024234005159034561/00000000000000000000");
    says(pow(fact(n(1_000_000_000)), n(2)), "17131411046/98101627673850582635/00000000000000000000");
    says(
        fact(tower(&[10, 100])),
        "995657055180967481723488710810833949177056029941963334338855462168341353507911292252707750506615682568/\
         16294043324593373734/00000000000000000000",
    );
    says(add(fact(tower(&[9, 9, 9])), n(1)), "?/?/00000000000000000001");
    says(fact(fact(n(1_000_000))), "?/?/00000000000000000000");
    says((0..12).fold(n(1_000_000), |x, _| fact(x)), "?/?/00000000000000000000");
    // One million, chosen two at a time.
    says(div(fact(n(1_000_000)), mul(fact(n(999_998)), n(2))), "499999500000/1");
    says(div(fact(n(999_998)), fact(n(1_000_000))), "1/999999000000");
}

/// Both are 2 · 10^x but for one part in 10^61, one above it and the other below.
#[test]
fn first_digits_beside_a_round_number_are_looked_at_more_closely() {
    let twice = |base, exponent| {
        let exponent = Int::parse(exponent, &mut Fuel::unlimited()).unwrap().unwrap();
        text(&mul(n(2), pow(n(base), exponent.into())))
    };
    let above = twice(12, "9337623713144814721626686852428029546138505188940221210043345");
    assert!(above.starts_with("10076988393875470450400336780395560608663304475663467814261272/20000000000000000000/"));
    let below = twice(3, "1485148070771969706152789378610545154059434785956377164650754");
    assert!(below.starts_with("708595710971208214605394695283868202955790879730229293115226/19999999999999999999/"));
}

/// These are beside a round number for thousands of digits, and it is known on which side.
#[test]
fn a_power_of_a_number_beside_a_round_one_has_a_count_and_first_digits() {
    let beside = |factor, zeros, more| {
        let fuel = &mut Fuel::unlimited();
        let power = Int::from_i64(10).pow(zeros, fuel).unwrap();
        Huge::from(power.mul(&Int::from_i64(factor), fuel).unwrap().add(&Int::from_i64(more)))
    };
    says(pow(beside(1, 2000, 3), n(600)), "1200001/10000000000000000000/37692223879905132001");
    says(pow(beside(1, 2000, -1), n(600)), "1200000/99999999999999999999/00000000000000000001");
    let both = mul(pow(beside(1, 2000, 1), n(550)), pow(beside(1, 2000, -1), n(550)));
    says(both, "2200000/99999999999999999999/00000000000000000001");
    says(mul(n(7), pow(beside(1, 3000, -1), n(400))), "1200001/69999999999999999999/00000000000000000007");
    says(pow(beside(2, 3000, -1), n(400)), "1200121/25822498780869085896/00000000000000000001");
    says(pow(beside(1, 2000, -1), tower(&[10, 12])), "2000000000000000/99999999999999999999/00000000000000000001");
    // The number is the same however it was made.
    let (x, fuel) = (beside(1, 1_100_000, 1), &mut Fuel::new(2_000_000_000));
    let Ok(Answer::Long(long)) = div(n(1), pow(div(n(1), x), n(3))).answer(fuel) else { panic!("it is long") };
    assert_eq!((long.count.as_deref(), long.first.as_deref()), (Some("3300001"), Some("10000000000000000000")));
}

/// Of these sums nearly everything cancels.
#[test]
fn what_is_left_of_a_sum_has_only_digits_that_are_certain() {
    // 3^40 · 10^(9^9 − 2570) and 3^2000 · 10^(9^9 − 2570), whose first digits are those of the powers of 3.
    let left =
        |x: Huge| sub(tower(&[10, 9, 9]), mul(pow(n(10), sub(tower(&[9, 9]), n(2570))), sub(tower(&[10, 2570]), x)));
    says(left(tower(&[3, 40])), "387417939/12157665459056928801/00000000000000000000");
    says(left(tower(&[3, 2000])), "387418874/17478712517226516096/00000000000000000000");
    // (10^1000000 + 10^999700) ÷ 7
    let sevenths = div(add(tower(&[10, 300]), n(1)), n(7));
    let x = sub(tower(&[10, 1_001_000]), mul(tower(&[10, 999_700]), sub(tower(&[10, 1300]), sevenths)));
    let fuel = &mut Fuel::unlimited();
    let digits = match x.answer(fuel).unwrap() {
        Answer::Number(mut shown) => shown.write(12, fuel).unwrap(),
        Answer::Fraction(value) => {
            crate::show::Shown::new(&value.into(), false, fuel).unwrap().write(12, fuel).unwrap()
        }
        Answer::Long(_) => panic!("it is not that long"),
    };
    assert_eq!(digits.int.len(), 1_000_000);
    assert_eq!([&digits.int[..12], &digits.int[294..312]], ["142857142857", "142857285714285714"]);
    assert_eq!((&digits.int[999_988..], digits.frac.as_str()), ("142857142857", "142857142857"));
}

#[test]
fn numbers_whose_fraction_is_too_long_but_whose_digits_are_not() {
    let near_e = pow(add(n(1), q(1, 1_000_000_000)), n(1_000_000_000));
    says(near_e, "2.7182818270999043223766440238603328628250…e0");
    says(pow(tower(&[9, 9, 9]), n(-1)), "2.3357676608671643691647281357604639632589…e-369693100");
    says(pow(tower(&[-9, 9, 9]), n(-1)), "-2.3357676608671643691647281357604639632589…e-369693100");
    says(tower(&[10, -999_999_999]), "1.e-999999999");
    says(mul(q(-602, 100), tower(&[10, -999_999_999])), "-6.02e-999999999");
    says(pow(fact(n(1_000_000_000)), n(-1)), "1.0096291788503235217365179388978199714190…e-8565705523");
    says(add(n(1), tower(&[10, -999_999_999])), &format!("1.{}…e0", "0".repeat(40)));
    says(sub(n(1), tower(&[10, -999_999_999])), &format!("0.{}…e0", "9".repeat(40)));
    // 435 digits before the mark.
    let grown = text(&pow(add(n(1), q(1, 1_000_000)), n(1_000_000_000)));
    assert!(grown.starts_with("19690863253342513202588195561368385939597479953127858229184"), "{grown}");
    assert_eq!(grown.find('.'), Some(435));
    says(pow(tower(&[9, 9, 9, 9]), n(-1)), "TooBig");
}

#[test]
fn a_million_digits_are_written_and_one_more_is_not() {
    let digits = |x: Huge| {
        let fuel = &mut Fuel::unlimited();
        let mut shown = match x.answer(fuel) {
            Ok(Answer::Fraction(value)) => crate::show::Shown::new(&value.into(), false, fuel).unwrap(),
            Ok(Answer::Number(shown)) => shown,
            _ => panic!("it is too long"),
        };
        let w = shown.write(20, fuel).unwrap();
        assert!(w.frac.is_empty() && !w.more);
        w.int
    };
    let nines = digits(sub(tower(&[10, 1_000_000]), n(1)));
    assert!(nines.len() == 1_000_000 && nines.bytes().all(|digit| digit == b'9'));
    assert_eq!(digits(div(tower(&[10, 1_000_001]), n(100))).len(), 1_000_000);
    says(tower(&[10, 1_000_000]), "1000001/10000000000000000000/00000000000000000000");
    // The same number in hand.
    let in_hand = Int::from_i64(10).pow(1_000_000, &mut Fuel::unlimited()).unwrap();
    says(in_hand.clone().into(), "1000001/10000000000000000000/00000000000000000000");
    assert!(digits(in_hand.sub(&Int::from_i64(3)).into()) == "9".repeat(999_999) + "7");
    assert_eq!(digits(fact(n(MOST_FACTORIAL as i64))).len(), 1_000_000);
    assert!(text(&fact(n(MOST_FACTORIAL as i64 + 1))).starts_with("1000005/"));
}

#[test]
fn remainders_of_what_nobody_can_write() {
    let rem = |x: Huge, m: Huge| {
        let modulus = m.to_rat().unwrap().clone();
        x.rem(&modulus, &mut Fuel::new(200_000_000)).unwrap().map(|rest| text(&rest.into()))
    };
    assert_eq!(rem(tower(&[9, 9, 9]), n(7)).as_deref(), Some("1/1"));
    assert_eq!(rem(tower(&[-7, 9, 9]), n(1000)).as_deref(), Some("393/1"));
    assert_eq!(rem(tower(&[9, 9, 9, 9]), n(1_000_007)).as_deref(), Some("187813/1"));
    for (modulus, expected) in [(1_000_007, "765741/1"), (7, "2/1"), (360, "16/1"), (1, "0/1")] {
        assert_eq!(rem(tower(&[2; 7]), n(modulus)).as_deref(), Some(expected));
    }
    for (modulus, expected) in [(1_000_007, "958509/1"), (7, "1/1"), (360, "216/1")] {
        assert_eq!(rem(tower(&[12; 9]), n(modulus)).as_deref(), Some(expected));
    }
    assert_eq!(rem(fact(n(1_000_000)), n(1_000_003)).as_deref(), Some("500001/1"));
    assert_eq!(rem(fact(n(1_000_000)), n(999_983)).as_deref(), Some("0/1"));
    // 9^9^9 + 1/3 is 2 + 1/3 more than a multiple of 5/2: 9^9^9 leaves 4 when divided by 5.
    assert_eq!(rem(add(tower(&[9, 9, 9]), q(1, 3)), q(5, 2)).as_deref(), Some("11/6"));
    assert_eq!(rem(tower(&[10, -9_999_999]), n(7)), None);
}

/// The rule for exponents, `b^x = b^((x mod φ) + φ)` for remainders, holds for every base and every modulus once `x` is at least as large
/// as the highest exponent of a prime in the modulus.
#[test]
fn exponents_are_reduced_rightly_for_bases_that_share_factors_with_the_modulus() {
    let fuel = &mut Fuel::unlimited();
    for modulus in 1..=200_i64 {
        let m = Int::from_i64(modulus);
        let phi = totient(&m, fuel).unwrap();
        let brute = (1..=modulus).filter(|k| Int::from_i64(*k).gcd(&m, fuel).unwrap() == Int::ONE).count();
        assert_eq!(phi, Int::from_i64(brute as i64), "φ({modulus})");
        for base in 0..=30_i64 {
            let power = |x: &Int| Int::from_i64(base).mod_pow(&x.magnitude(), &m.magnitude(), &mut Fuel::unlimited());
            for x in m.bits()..m.bits() + 12 {
                let x = Int::from_i64(x as i64);
                let reduced = x.div_rem(&phi, fuel).unwrap().unwrap().1.add(&phi);
                assert_eq!(power(&x), power(&reduced), "{base}^{x:?} mod {modulus}");
            }
        }
    }
}

#[test]
fn the_larger_of_two_is_known() {
    let sign = |x: Huge| x.sign(&mut Fuel::new(20_000_000)).unwrap();
    let greater = Some(Ordering::Greater);
    assert_eq!(sign(sub(tower(&[9, 9, 9]), tower(&[8, 9, 9]))), greater);
    assert_eq!(sign(sub(tower(&[2, 1000, 1000]), tower(&[1000, 999, 999]))), greater);
    assert_eq!(sign(sub(tower(&[9, 9, 9, 9]), tower(&[10, 9, 9, 9]))), Some(Ordering::Less));
    assert_eq!(sign(sub(tower(&[2, 3, 4, 5]), tower(&[5, 4, 3, 2]))), greater);
    assert_eq!(sign(sub(tower(&[2, 2, 2, 9, 9]), tower(&[9, 9, 9, 8]))), greater);
    assert_eq!(sign(sub(tower(&[9, 9, 9, 9, 9, 9, 9]), tower(&[10, 10, 10, 10, 10, 10]))), greater);
    assert_eq!(sign(sub(tower(&[3; 30]), tower(&[2; 31]))), greater);
    assert_eq!(sign(sub(tower(&[9, 9, 9, 9]), add(tower(&[9, 9, 9, 9]), n(1)))), Some(Ordering::Less));
    assert_eq!(sign(sub(fact(n(1_000_000_000)), tower(&[9, 9, 9]))), greater);
    assert_eq!(sign(sub(fact(tower(&[9, 9, 9])), tower(&[9, 9, 9]))), greater);
    assert_eq!(sign(sub(tower(&[9, 9, 9]), tower(&[3, 774_840_978]))), Some(Ordering::Equal));
    assert_eq!(sign(sub(pow(tower(&[9, 9, 9]), n(-1)), n(1))), Some(Ordering::Less));
    assert_eq!(sign(tower(&[-2, 9, 9, 9])), Some(Ordering::Less));
    assert_eq!(sign(tower(&[-2, 10, 9, 9])), greater);
}

#[test]
fn roots_of_powers() {
    let root = |x: Huge, k: i64| x.root(&Int::from_i64(k), &mut Fuel::unlimited()).unwrap();
    says(root(tower(&[9, 9, 9]), 2).unwrap(), &text(&tower(&[3, 9, 9])));
    says(root(tower(&[-8, 9, 9]), 3).unwrap(), &text(&tower(&[-2, 9, 9])));
    says(root(mul(n(25), tower(&[2, 1_000_000_000])), 2).unwrap(), &text(&mul(n(5), tower(&[2, 500_000_000]))));
    says(root(tower(&[2, 10, 9, 9]), 5).unwrap(), &text(&pow(n(2), div(tower(&[10, 9, 9]), n(5)))));
    assert!(root(tower(&[2, 1_000_000_001]), 2).is_none());
    assert!(root(add(tower(&[9, 9, 9]), n(1)), 2).is_none());
}

#[test]
fn every_question_ends_with_the_budget() {
    let long: [fn() -> Huge; 6] = [
        || tower(&[9, 9, 9]),
        || tower(&[12; 40]),
        || add(tower(&[7; 100]), fact(n(1_000_000_000))),
        || pow(add(tower(&[10, 10, 10]), n(1)), n(9)),
        || sub(tower(&[6; 25]), tower(&[5; 26])),
        || fact(fact(n(10_000_019))),
    ];
    for (index, x) in long.into_iter().enumerate() {
        let x = x();
        for units in [0, 100, 1000, 10_000, 100_000, 1_000_000] {
            let start = crate::clock::worked();
            let mut fuel = Fuel::new(units);
            let _ = (x.answer(&mut fuel), x.sign(&mut fuel));
            let _ = x.rem(&Int::from_i64(1_000_000_007).into(), &mut Fuel::new(units));
            let took = crate::clock::worked() - start;
            assert!(took.as_millis() < 1000, "number {index} with {units} took {took:?}");
        }
    }
}

/// The stack in a browser is a megabyte, and an entry nests up to 200 levels.
#[test]
fn high_towers_need_little_stack() {
    let work = || {
        for base in [2, 3, 6, 10, 12] {
            let high = tower(&[base; 200]);
            let _ = high.answer(&mut Fuel::new(20_000_000));
            let _ = sub(high.clone(), tower(&[base + 1; 200])).sign(&mut Fuel::new(20_000_000));
            let _ = add(high.clone(), high);
        }
    };
    std::thread::Builder::new().stack_size(1 << 20).spawn(work).unwrap().join().unwrap();
}

#[test]
fn long_numbers_are_shared_and_not_copied() {
    let fuel = &mut Fuel::unlimited();
    let long: Rc<Rat> = Rc::new(Rat::from(Int::from_i64(10).pow(5000, fuel).unwrap().add(&Int::ONE)));
    let x = mul(add(tower(&[2, 10, 10]), tower(&[3, 10, 10])), long.clone().into());
    let is_shared = |x: &Huge| x.terms.len() == 2 && x.terms.iter().all(|term| Rc::ptr_eq(&term.factor, &long));
    assert!(is_shared(&x));
    assert!(is_shared(&x.clone()));
    assert!(is_shared(&add(n(1), add(x.clone(), n(1)))));
    assert!(is_shared(&mul(n(1), x.clone())));
    let sum = add(x, long.clone().into());
    assert!(Rc::ptr_eq(&sum.rest, &long));
    // Where the sign changes there is a copy, and it has a price.
    let before = &mut Fuel::new(1_000_000);
    sum.neg(before).unwrap();
    assert!(before.left() <= 1_000_000 - 3 * 5000 * 3 / 32);
}

#[test]
fn twice_as_many_factorials_take_four_times_the_work() {
    let work = |count: i64| {
        let fuel = &mut Fuel::new(1_000_000_000);
        let far = |index: i64| 1_000_000_000 + index * 100_000;
        let mut x = n(1);
        for index in 0..count {
            x = x.mul(&n(far(index)).factorial(fuel).unwrap(), fuel).unwrap();
        }
        for index in 0..count {
            x = x.div(&n(far(index) - 1).factorial(fuel).unwrap(), fuel).unwrap();
        }
        // n! ÷ (n − 1)! = n
        let expected =
            (0..count).fold(Int::ONE, |product, index| product.mul(&Int::from_i64(far(index)), fuel).unwrap());
        assert_eq!(x.to_int(), Some(&expected));
        1_000_000_000 - fuel.left()
    };
    let (some, more) = (work(50), work(200));
    assert!(more < 25 * some, "{some} and {more}");
}

/// `Π base^exponent`, of numbers and of factorials.
fn powers(numbers: &[(i64, i64)], factorials: &[(i64, i64)]) -> Vec<Power> {
    let whole = |value: i64| Int::from_i64(value);
    let numbers = numbers.iter().map(|(base, exponent)| (Base::Number(whole(*base).into()), exponent));
    let factorials = factorials.iter().map(|(of, exponent)| (Base::Factorial(n(*of)), exponent));
    numbers.chain(factorials).map(|(base, exponent)| Power { base, exponent: n(*exponent) }).collect()
}

fn bits(powers: &[Power]) -> u64 {
    written_length(powers, &mut Fuel::unlimited()).unwrap().unwrap()
}

/// Whether the factorial among these is multiplied out to be divided by the others.
fn is_taken_in_hand(powers: &[Power], most: u64) -> bool {
    let left = divide_numbers(powers.to_vec(), most, &mut Fuel::unlimited()).unwrap();
    !left.iter().any(|power| matches!(power.base, Base::Factorial(_)))
}

/// `n! ÷ 2^x` can only be a short number if both are about as long. How much they may differ is what the quotient may have, and two binary
/// digits for each of the others, for that is how far their lengths may be off.
#[test]
fn a_factorial_is_divided_by_powers_of_its_own_length() {
    // The first is longer than four million binary digits, the last longer than eight.
    for (of, may_be) in [(3_000, true), (300_000, true), (500_000, false)] {
        let own = bits(&powers(&[], &[(of, 1)])) as i64;
        let beside =
            |more: i64| powers(&[(2, -(own + more - bits(&powers(&[(2, own)], &[])) as i64 + own))], &[(of, 1)]);
        let most = 5_000;
        assert_eq!(bits(&beside(7)) as i64, 2 * own + 7);
        for (more, is_close) in
            [(0, true), (5_000, true), (5_002, true), (5_003, false), (-5_002, true), (-5_003, false)]
        {
            assert_eq!(is_taken_in_hand(&beside(more), most), may_be && is_close, "{of}! beside {more} more");
        }
        // Where nothing asks for the quotient, both stay as they are.
        assert!(!is_taken_in_hand(&beside(0), 0), "{of}!");
    }
}

/// `n!` beside a long number: a third of its length is enough to find their common divisors.
#[test]
fn a_factorial_is_divided_by_a_long_number() {
    let fuel = &mut Fuel::unlimited();
    let factorial = powers(&[], &[(60_000, 1)]);
    let third = Int::bits_of_factorial(60_000).div_ceil(3);
    for (length, is_taken) in [(third, true), (third - 1, false)] {
        // 2^(length − 1) + 1
        let long = Int::ONE.shl(length - 1, fuel).unwrap().add(&Int::ONE);
        assert_eq!(long.bits(), length);
        let mut both = factorial.clone();
        both.push(Power { base: Base::Number(long.into()), exponent: n(-1) });
        assert_eq!(is_taken_in_hand(&both, 0), is_taken, "{length}");
    }
}

/// What is divided first depends on the order, so a product in which nothing can be divided keeps it. The number is no prime and is tried, the
/// factorials are not.
#[test]
fn a_product_that_cannot_be_divided_keeps_its_order() {
    let all = powers(&[(10_007 * 10_009, 1), (7, 2), (10_037 * 10_039, 3)], &[(1_000_000_000, 4), (2_000_000_000, 5)]);
    for first in 0..all.len() {
        let mut product = all.clone();
        product.rotate_left(first);
        let order = |powers: &[Power]| powers.iter().map(|power| power.exponent.in_hand()).collect::<Vec<_>>();
        let left = divide_numbers(product.clone(), 0, &mut Fuel::unlimited()).unwrap();
        assert_eq!(order(&left), order(&product), "from {first}");
    }
}

/// A term is written out beside a fraction that is as long, on the same side of the line. The factor counts for the other side.
#[test]
fn a_term_is_written_out_only_beside_a_fraction_of_its_size() {
    let fuel = &mut Fuel::unlimited();
    let long = |length: u64| Rat::from(Int::ONE.shl(length - 1, &mut Fuel::unlimited()).unwrap().add(&Int::ONE));
    let inverse = |value: Rat| value.pow(-1, &mut Fuel::unlimited()).unwrap().unwrap();
    let (short, most) = (Rat::from(Int::ONE), LONGEST_RATIO as i64);
    for (rest, factor, above, is_written) in [
        (long(5_000), short.clone(), 5_001 + most, true),
        (long(5_000), short.clone(), 5_002 + most, false),
        (long(5_000), short.clone(), -most - 2, true),
        (long(5_000), short.clone(), -most - 3, false),
        (inverse(long(5_000)), short.clone(), -5_001 - most, true),
        (inverse(long(5_000)), short.clone(), -5_002 - most, false),
        (short.clone(), long(5_000), -5_001 - most, true),
        (short.clone(), long(5_000), -5_002 - most, false),
        (short.clone(), inverse(long(5_000)), 5_001 + most, true),
        (short.clone(), inverse(long(5_000)), 5_002 + most, false),
        (long(LONGEST_RATIO - 3), short.clone(), 1, false),
        (long(LONGEST_RATIO - 2), short, 1, true),
    ] {
        // No less than the length: one more than the exponent of 2.
        let product: Rc<Product> = powers(&[(2, above - above.signum())], &[]).into();
        let product = if above == 1 { powers(&[(2, 1)], &[]).into() } else { product };
        let term = Term { factor: factor.into(), product };
        let lengths = (super::length(&rest), super::length(&term.factor));
        let sum = Huge { terms: vec![term], rest: rest.into() }.written_out(fuel).unwrap();
        assert_eq!(sum.terms.is_empty(), is_written, "{lengths:?} and {above}");
    }
}

/// Nobody can count the digits of thousands of factorials for nothing.
#[test]
fn the_length_of_a_factorial_has_its_price() {
    let many = powers(&[], &[(300_000, 1); 1_000]);
    let fuel = &mut Fuel::new(CALL << 20);
    written_length(&many, fuel).unwrap();
    assert!((CALL << 20) - fuel.left() >= 1_000 * CALL);
}
