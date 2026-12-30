//! Short numbers, sent the way that long ones have to go. Of these the fraction is known, so everything that is said can be checked.
use super::*;
use crate::show::Cut;

struct Random(u64);

impl Random {
    fn below(&mut self, limit: i64) -> i64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 13) % limit as u64) as i64
    }

    fn power_of(&mut self, base: i64, most: i64) -> Power {
        let sign = if self.below(3) == 0 { -1 } else { 1 };
        Power { base: Base::Number(Int::from_i64(base).into()), exponent: n(sign * (1 + self.below(most))) }
    }

    fn product(&mut self) -> Vec<Power> {
        let mut powers = Vec::new();
        for base in [2, 3, 5, 7, 11, 97, 1009] {
            if self.below(3) == 0 {
                powers.push(self.power_of(base, 40));
            }
        }
        if powers.is_empty() {
            powers.push(self.power_of(3, 60));
        }
        powers
    }

    fn factor(&mut self) -> Rat {
        let sign = if self.below(2) == 0 { -1 } else { 1 };
        let bottom = if self.below(2) == 0 { 1 } else { 1 + self.below(30) };
        ratio_of(Int::from_i64(sign * (1 + self.below(1000))), Int::from_i64(bottom))
    }
}

fn ratio_of(top: Int, bottom: Int) -> Rat {
    Rat::new(top, bottom, &mut Fuel::unlimited()).unwrap().unwrap()
}

fn ten_to(exponent: i64) -> Rat {
    Rat::from(Int::from_i64(10)).pow(exponent, &mut Fuel::unlimited()).unwrap().unwrap()
}

fn tens(exponent: i64) -> Vec<Power> {
    [2, 5].map(|base| Power { base: Base::Number(Int::from_i64(base).into()), exponent: n(exponent) }).into()
}

fn value_of(x: &Huge) -> Rat {
    let fuel = &mut Fuel::unlimited();
    let terms = x.terms.iter().map(|term| multiplied_out(term.factor.clone(), &term.product, &mut Fuel::unlimited()));
    terms.fold(Rat::clone(&x.rest), |sum, term| sum.add(&term.unwrap(), fuel).unwrap())
}

/// `⌊x · 10^places⌋`, and whether that is all.
fn floor(x: &Rat, places: i64) -> (Int, bool) {
    let fuel = &mut Fuel::unlimited();
    let raised = x.mul(&ten_to(places), fuel).unwrap();
    let (floor, rest) = raised.num().div_rem_floor(raised.den(), fuel).unwrap().unwrap();
    (floor, rest.is_zero())
}

/// The number of digits before the mark; zeros right after it count as less than none.
fn count_of(x: &Rat) -> i64 {
    let mut count = decimal(x.num().bits() as i64 - x.den().bits() as i64) - 1;
    while floor(x, -count).0 > Int::ZERO {
        count += 1;
    }
    count
}

/// `x`, and then the same with most of it taken away again.
fn number(random: &mut Random) -> Huge {
    let term = |factor: Rat, powers: Vec<Power>| Term { factor: factor.into(), product: Rc::new(powers) };
    let zero = || Rat::from(Int::ZERO);
    let some = (0..1 + random.below(3)).map(|_| term(random.factor(), random.product())).collect();
    let mut x = Huge { terms: some, rest: if random.below(2) == 0 { zero() } else { random.factor() }.into() };
    let kind = random.below(4);
    if kind == 0 {
        return x;
    }
    // All but the last digits, as a fraction, or as a fraction times a power of ten.
    let value = value_of(&x);
    if value.is_zero() {
        return x;
    }
    let most = if random.below(50) == 0 { 700 } else { 60 };
    let kept = 1 + random.below(most);
    let places = kept - count_of(&value.abs());
    let fuel = &mut Fuel::unlimited();
    let gone = Rat::from(floor(&value, places).0.neg());
    if kind == 1 {
        x.rest = x.rest.add(&gone.mul(&ten_to(-places), fuel).unwrap(), fuel).unwrap().into();
    } else {
        let split = random.below(2 * kept);
        x.terms.push(term(gone.mul(&ten_to(-split), fuel).unwrap(), tens(split - places)));
        if kind == 3 {
            x.terms.push(term(random.factor(), tens(-places - random.below(80))));
        }
    }
    x.terms.retain(|term| !term.factor.is_zero() && term.product.iter().all(|power| !power.exponent.is_zero()));
    x
}

/// What was asked, and how often there was an answer.
#[derive(Default)]
struct Asked(u32, u32);

impl Asked {
    fn count(&mut self, has_answer: bool) {
        self.0 += 1;
        self.1 += u32::from(has_answer);
    }

    fn nearly_always(&self) {
        assert!(self.0 > 1000 && self.1 * 100 >= self.0 * 99, "{} answers to {} questions", self.1, self.0);
    }
}

fn check(seed: u64, times: u32) {
    let random = &mut Random(0x9e37_79b9_7f4a_7c15 ^ seed);
    let (mut signs, mut fronts, mut cuts) = (Asked::default(), Asked::default(), Asked::default());
    for turn in 0..times {
        let x = number(random);
        let value = value_of(&x);
        let fuel = &mut Fuel::new(2_000_000_000);
        // A sum that is zero is looked at with more and more digits, in vain. A few of these are enough.
        if value.is_zero() && turn % 100 != 0 {
            continue;
        }
        let right = value.signum().cmp(&0);
        let sign = x.sign(fuel).unwrap();
        assert!(sign.is_none_or(|sign| sign == right), "turn {turn} of {seed}: {sign:?} for {value:?}");
        if value.is_zero() {
            continue;
        }
        signs.count(sign.is_some());
        let (x, value) = if value.signum() < 0 { (x.neg(fuel).unwrap(), value.neg()) } else { (x, value) };
        let count = count_of(&value);

        let front = x.front(fuel).unwrap();
        fronts.count(front.as_ref().is_some_and(|front: &Front| front.first.is_some()));
        if let Some(Front { count: said, least_count, first }) = front {
            assert!(said.is_none_or(|said| said == Int::from_i64(count)), "turn {turn} of {seed}: digits of {value:?}");
            assert!(least_count <= Int::from_i64(count));
            let right = floor(&value, i64::from(END) - count).0;
            assert!(
                first.as_ref().is_none_or(|first| *first == right),
                "turn {turn} of {seed}: {first:?}, not {right:?}"
            );
        }
        if count < 1 {
            continue;
        }
        let quotient = x.quotient(fuel).unwrap();
        let digits = size::Digits { number: x, count: count as u32 };
        for places in [0, 30] {
            let (floor_of_quotient, is_all) = quotient.cut(places, fuel).unwrap();
            assert_eq!((floor_of_quotient.into(), is_all), floor(&value, places.into()), "turn {turn} of {seed}");
            let cut = digits.cut(places, fuel);
            cuts.count(cut.is_ok());
            if let Ok(cut) = cut {
                assert_eq!(
                    (cut.0.into(), cut.1),
                    floor(&value, places.into()),
                    "turn {turn} of {seed}: {places} places of {value:?}"
                );
            }
        }
    }
    signs.nearly_always();
    fronts.nearly_always();
    cuts.nearly_always();
}

/// On four threads.
fn check_side_by_side(seeds: std::ops::Range<u64>, times: u32) {
    let work = |thread| seeds.clone().filter(move |seed| seed % 4 == thread).for_each(|seed| check(seed, times));
    std::thread::scope(|scope| (0..4).for_each(|thread| drop(scope.spawn(move || work(thread)))));
}

#[test]
fn no_digit_is_said_that_is_not_there() {
    check_side_by_side(0..4, 5000);
}

#[test]
#[ignore = "takes minutes; more of the same"]
fn no_digit_is_said_that_is_not_there_in_half_a_million_numbers() {
    check_side_by_side(4..104, 5000);
}
