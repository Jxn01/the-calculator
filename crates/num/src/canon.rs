//! The exact form of a real number: a sum of fractions times products of known pieces.
//!
//! **Two equal forms are equal numbers, always.** A form is only ever rewritten by a rule that holds for the numbers at hand, and what no
//! rule covers stays as a piece of its own. The reverse does not hold: two different forms may be the same number, so a form that is not
//! zero says nothing.
//!
//! | Rule | Holds because |
//! |---|---|
//! | `√a · √b = √(a b)`, `(x^p)^q = x^(p q)` | the base is above zero; no other base ever gets a fraction as its exponent |
//! | `x · x^(−1) = 1` | a negative exponent is given only to what is not zero |
//! | `(x y) ÷ y = x` for sums | long division leaves nothing, and only what is not zero is a denominator |
//! | `√(a + b√c) = √((a + d) ÷ 2) ± √((a − d) ÷ 2)` | `d² = a² − b² c`, which needs `a > 0`, and the sign is that of `b` |
//! | `1 ÷ (A + B) = (A − B) ÷ (A² − B²)` | `A² − B²` is a single term that cannot be zero |
//! | `√(x y) = √x · √y`, `ln(x y) = ln x + ln y`, `ln(x^q) = q ln x` | every factor taken out is above zero, so what is left is too |
//! | `√(x²) = |x|`, `ln(x²) = 2 ln |x|` for sums | the root multiplied out is the sum, and the sign of `x` is known |
//! | `∛(x³) = x`, `ln(x³) = 3 ln x` for sums | the root multiplied out is the sum, and `x` has the sign of `x³` |
//! | `ln x = 2 ln √x`, `ln x = −ln(1 ÷ x)` | `x` is above zero |
//! | `e^(q ln x) = x^q`, `ln(e^x) = x` | `x` is a real number, and above zero where its logarithm is taken |
//! | `cos(x + r π) = cos x cos(r π) − sin x sin(r π)`, products of sines and cosines as sums | for all real numbers |
//! | `cos(atan x) = 1 ÷ √(1 + x²)`, `cos(asin x) = √(1 − x²)` | both angles lie from −π/2 to π/2, where the cosine is not negative |
//! | `atan(b ÷ a) = k π/4 + Σ ± n atan(v ÷ u)` | `a + b i` has the factors `u ± v i`, and the digits say which `k` |
//! | `atan(−x) = −atan x`, `asin(−x) = −asin x` | for all numbers they are defined for |
mod angle;
mod division;
mod exact;
mod logarithm;
mod nature;
mod plain;
mod power;
mod product;

use crate::{Fuel, Int, Rat, Real, Stop};
use alloc::rc::Rc;
use alloc::vec;
use alloc::vec::Vec;
pub(crate) use angle::angles_of_fraction;
use core::cmp::Ordering;
pub use exact::ExactForm;

/// The exact form of a number; see the [module](self).
///
/// All numbers in it are shared, so a copy costs next to nothing however long they are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Canon(Form);

/// Every sum of terms has one form only: what is a fraction is always `Rational`.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Form {
    Rational(Rc<Rat>),
    Sum(Rc<Sum>),
}
use Form::Rational;

/// How large a form is, inside its pieces too.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Size {
    /// How many terms and pieces there are.
    pieces: u64,
    /// How many binary digits all numbers have together.
    digits: u64,
}

impl Size {
    fn of(number: &Rat) -> Size {
        Size { pieces: 1, digits: number.num().bits() + number.den().bits() }
    }

    fn plus(self, other: Size) -> Size {
        Size { pieces: self.pieces + other.pieces, digits: self.digits + other.digits }
    }

    /// The price of a walk over the form. Numbers are only compared there, many digits at a time.
    fn cost(self) -> u64 {
        4 * self.pieces + self.digits / 1024
    }
}

/// Terms in rising order, no two with the same product, none zero, and at least one that is more than a fraction.
#[derive(Debug, PartialEq, Eq)]
struct Sum {
    terms: Vec<Term>,
    size: Size,
    /// How deep pieces lie inside each other.
    depth: u32,
}

/// `factor · Π base^exponent`, the bases in rising order and all different, no exponent zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Term {
    pub factor: Rc<Rat>,
    pub powers: Vec<Power>,
}

/// Only a base above zero has an exponent that is not a whole number, and only a base that is not zero a negative one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Power {
    pub base: Base,
    pub exponent: Rc<Rat>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Base {
    /// A whole number from [`factor`](crate::factor::factor), nearly always a prime. Its exponent lies between 0 and 1.
    Prime(Rc<Int>),
    /// `cos(a π ÷ b)`, an angle between 0 and a quarter turn that has no simpler value.
    Angle(Rc<Int>, Rc<Int>),
    Pi,
    /// `ln` of a whole number from [`factor`](crate::factor::factor).
    Log(Rc<Int>),
    /// `e` to a power. The exponent beside it is always 1.
    Exp(Canon),
    /// The angle has no part that is a fraction of π, and its first term is not negative.
    Cos(Canon),
    Sin(Canon),
    /// `ln` of anything else above zero.
    Ln(Canon),
    Atan(Canon),
    /// Of a number between −1 and 1.
    Asin(Canon),
    /// A sum that stays together: under a root, in a denominator, or too long to be multiplied out. Its factors are whole numbers without a
    /// common divisor.
    Sum(Canon),
    /// `n!` for an `n` so large that nobody multiplies it out before all its digits are needed.
    Factorial(Factorial),
    /// A number without a known form, equal only to itself.
    Opaque(Identity),
    /// The same, but above zero and below 2^−(2^40).
    AlmostZero(Identity),
}

/// `n!`, known by its `n`.
#[derive(Clone)]
pub(crate) struct Factorial {
    pub n: Rc<Int>,
    pub digits: Real,
}

/// Nobody else has the same one, as long as this one is kept. With the digits of the number, where these are at hand.
#[derive(Clone)]
pub(crate) struct Identity(Rc<Option<Real>>);

/// A limit of forms, or what the build is told to take instead: `tools/oracle.py --small-limits` tries an engine that meets them all the time.
const fn limit(usual: usize, told: Option<&str>) -> usize {
    match told {
        None => usual,
        Some(told) => match usize::from_str_radix(told, 10) {
            Ok(limit) => limit,
            Err(_) => panic!("a limit is a whole number"),
        },
    }
}

/// More terms, pieces for each of them or levels than this are no help in finding out anything.
const MOST_TERMS: usize = limit(256, option_env!("CALC_MOST_TERMS"));
const MOST_PIECES: usize = limit(16, option_env!("CALC_MOST_PIECES"));
const DEEPEST: u32 = 8;

impl Canon {
    pub(crate) fn whole(value: i64) -> Canon {
        Canon::from(Rat::from(Int::from_i64(value)))
    }

    pub(crate) fn fraction(top: i64, bottom: i64, fuel: &mut Fuel) -> Result<Canon, Stop> {
        Ok(ratio(top, bottom, fuel)?.into())
    }

    /// π.
    pub(crate) fn pi() -> Canon {
        Canon::from(Base::Pi)
    }

    /// A number about which only its digits say anything.
    pub(crate) fn opaque(digits: Option<Real>) -> Canon {
        Canon::from(Base::Opaque(Identity(Rc::new(digits))))
    }

    /// Whether nothing is known about the number, not even its digits.
    pub(crate) fn is_lost(&self) -> bool {
        matches!(self.sum_terms(), [term] if matches!(term.only_base(), Some(Base::Opaque(x)) if x.digits().is_none()))
    }

    /// Some number just above zero.
    pub(crate) fn almost_zero() -> Canon {
        Canon::from(Base::AlmostZero(Identity(Rc::new(None))))
    }

    /// The value, if the form is a fraction.
    pub fn as_rat(&self) -> Option<&Rat> {
        self.as_shared().map(|value| &**value)
    }

    /// The same, to be shared.
    pub(crate) fn as_shared(&self) -> Option<&Rc<Rat>> {
        match &self.0 {
            Rational(value) => Some(value),
            Form::Sum(_) => None,
        }
    }

    /// Whether the form is zero. If not, the number may still be.
    pub(crate) fn is_zero(&self) -> bool {
        self.as_rat().is_some_and(Rat::is_zero)
    }

    pub(crate) fn terms(&self) -> Vec<Term> {
        match &self.0 {
            Rational(value) if value.is_zero() => Vec::new(),
            Rational(value) => vec![Term { factor: value.clone(), powers: Vec::new() }],
            Form::Sum(sum) => sum.terms.clone(),
        }
    }

    /// The terms of a sum; none for a fraction, which has no terms of its own.
    pub(crate) fn sum_terms(&self) -> &[Term] {
        match &self.0 {
            Rational(_) => &[],
            Form::Sum(sum) => &sum.terms,
        }
    }

    /// The only term, if there is one only.
    fn single(&self) -> Option<&Term> {
        match &self.0 {
            Form::Sum(sum) if sum.terms.len() == 1 => sum.terms.first(),
            _ => None,
        }
    }

    /// The number of terms.
    pub(crate) fn len(&self) -> usize {
        match &self.0 {
            Rational(value) => usize::from(!value.is_zero()),
            Form::Sum(sum) => sum.terms.len(),
        }
    }

    pub(crate) fn cost(&self) -> u64 {
        self.size().cost()
    }

    /// The binary digits of all numbers in the form together.
    pub(crate) fn digits(&self) -> u64 {
        self.size().digits
    }

    fn size(&self) -> Size {
        match &self.0 {
            Rational(value) => Size::of(value),
            Form::Sum(sum) => sum.size,
        }
    }

    fn depth(&self) -> u32 {
        match &self.0 {
            Rational(_) => 0,
            Form::Sum(sum) => sum.depth,
        }
    }

    /// Terms that are in order already.
    fn from_sorted(terms: Vec<Term>) -> Canon {
        Canon::up_to(MOST_TERMS, terms).unwrap_or_else(|| Canon::opaque(None))
    }

    /// The same, or none if there are more than `most` terms or they are too large.
    fn up_to(most: usize, terms: Vec<Term>) -> Option<Canon> {
        match terms.as_slice() {
            [] => return Some(Canon::whole(0)),
            [Term { factor, powers }] if powers.is_empty() => return Some(Canon(Rational(factor.clone()))),
            _ => {}
        }
        let size = size_of(&terms);
        let bases = terms.iter().flat_map(|term| &term.powers);
        let depth = 1 + bases.map(|power| power.base.inner().map_or(0, Canon::depth)).max().unwrap_or(0);
        if terms.len() > most || size.pieces > (MOST_PIECES * most) as u64 || depth > DEEPEST {
            return None;
        }
        Some(Canon(Form::Sum(Rc::new(Sum { terms, size, depth }))))
    }

    /// Any terms.
    pub(crate) fn from_terms(terms: Vec<Term>, fuel: &mut Fuel) -> Result<Canon, Stop> {
        collect(terms, fuel).map(Canon::from_sorted)
    }

    /// The numbers in it are copied, which is paid for by their length.
    pub(crate) fn neg(&self, fuel: &mut Fuel) -> Result<Canon, Stop> {
        match &self.0 {
            Rational(value) => pay_for(value, fuel)?,
            Form::Sum(sum) => sum.terms.iter().try_for_each(|term| pay_for(&term.factor, fuel))?,
        }
        Ok(self.negated())
    }

    /// Like `neg`, for those who have no fuel to pay with.
    pub(crate) fn negated(&self) -> Canon {
        match &self.0 {
            Rational(value) => value.neg().into(),
            Form::Sum(sum) => {
                let terms =
                    sum.terms.iter().map(|term| Term { factor: term.factor.neg().into(), powers: term.powers.clone() });
                Canon(Form::Sum(Rc::new(Sum { terms: terms.collect(), ..**sum })))
            }
        }
    }

    pub(crate) fn add(&self, other: &Canon, fuel: &mut Fuel) -> Result<Canon, Stop> {
        if let (Rational(a), Rational(b)) = (&self.0, &other.0) {
            return Ok(a.add(b, fuel)?.into());
        }
        self.plus(other, fuel)?.without_needless_denominators(fuel)
    }

    /// The sum with all denominators as they are.
    fn plus(&self, other: &Canon, fuel: &mut Fuel) -> Result<Canon, Stop> {
        let mut terms = self.terms();
        terms.extend(other.terms());
        Canon::from_terms(terms, fuel)
    }

    pub(crate) fn sub(&self, other: &Canon, fuel: &mut Fuel) -> Result<Canon, Stop> {
        self.add(&other.neg(fuel)?, fuel)
    }

    /// Every term multiplied by a fraction.
    pub(crate) fn scale(&self, by: &Rat, fuel: &mut Fuel) -> Result<Canon, Stop> {
        if by.is_zero() {
            fuel.spend(1)?;
            return Ok(Canon::whole(0));
        }
        let mut terms = self.terms();
        fuel.spend(self.cost())?;
        for term in &mut terms {
            term.factor = term.factor.mul(by, fuel)?.into();
        }
        Ok(Canon::from_sorted(terms))
    }

    /// The sign of the first term, which has nothing to do with the sign of the number.
    fn starts_negative(&self) -> bool {
        match &self.0 {
            Rational(value) => value.signum() < 0,
            Form::Sum(sum) => sum.terms.first().is_some_and(|term| term.factor.signum() < 0),
        }
    }
}

fn size_of(terms: &[Term]) -> Size {
    terms.iter().map(Term::size).fold(Size::default(), Size::plus)
}

/// The items in rising order. The sort of the library would be built in anew for every kind of item, with 4 KB of code each time.
fn sorted<T>(items: Vec<T>, compare: fn(&T, &T) -> Ordering) -> Vec<T> {
    let mut sorted: Vec<T> = Vec::with_capacity(items.len());
    for item in items {
        let is_before = |other: &T| compare(other, &item) != Ordering::Greater;
        let place = if sorted.last().is_none_or(is_before) { sorted.len() } else { sorted.partition_point(is_before) };
        sorted.insert(place, item);
    }
    sorted
}

/// Puts terms in order and adds up those with the same product.
fn collect(terms: Vec<Term>, fuel: &mut Fuel) -> Result<Vec<Term>, Stop> {
    // Sorting compares every term a few times, and comparing walks over its pieces.
    fuel.spend(size_of(&terms).cost() * 4 * (2 + u64::from(terms.len().max(1).ilog2())))?;
    let mut sum: Vec<Term> = Vec::with_capacity(terms.len());
    for term in sorted(terms, |a, b| a.powers.cmp(&b.powers)) {
        match sum.last_mut() {
            Some(last) if last.powers == term.powers => last.factor = last.factor.add(&term.factor, fuel)?.into(),
            _ => sum.push(term),
        }
    }
    sum.retain(|term| !term.factor.is_zero());
    Ok(sum)
}

impl<T: Into<Rc<Rat>>> From<T> for Canon {
    fn from(value: T) -> Canon {
        Canon(Rational(value.into()))
    }
}

impl From<Base> for Canon {
    fn from(base: Base) -> Canon {
        Canon::from_sorted(vec![Term { factor: one(), powers: vec![Power { base, exponent: one() }] }])
    }
}

impl From<Term> for Canon {
    fn from(term: Term) -> Canon {
        Canon::from_sorted(vec![term])
    }
}

impl Term {
    fn size(&self) -> Size {
        self.powers.iter().map(Power::size).fold(Size::of(&self.factor), Size::plus)
    }

    /// The base, if the term is a fraction times one base.
    pub(crate) fn only_base(&self) -> Option<&Base> {
        match self.powers.as_slice() {
            [Power { base, exponent }] if exponent.to_int() == Some(&Int::ONE) => Some(base),
            _ => None,
        }
    }
}

impl Power {
    fn size(&self) -> Size {
        Size::of(&self.exponent).plus(match &self.base {
            Base::Prime(number)
            | Base::Angle(_, number)
            | Base::Log(number)
            | Base::Factorial(Factorial { n: number, .. }) => Size { pieces: 0, digits: number.bits() },
            base => base.inner().map_or(Size::default(), Canon::size),
        })
    }
}

impl Base {
    /// The form that a function is applied to.
    pub(crate) fn inner(&self) -> Option<&Canon> {
        match self {
            Base::Prime(_)
            | Base::Angle(..)
            | Base::Pi
            | Base::Log(_)
            | Base::Factorial(_)
            | Base::Opaque(_)
            | Base::AlmostZero(_) => None,
            Base::Exp(x) | Base::Cos(x) | Base::Sin(x) | Base::Ln(x) | Base::Atan(x) | Base::Asin(x) | Base::Sum(x) => {
                Some(x)
            }
        }
    }

    /// Whether every such number is above zero.
    pub(crate) fn is_positive(&self) -> bool {
        use Base::{AlmostZero, Angle, Exp, Factorial, Log, Pi, Prime};
        matches!(self, Prime(_) | Angle(..) | Pi | Log(_) | Exp(_) | Factorial(_) | AlmostZero(_))
    }
}

/// `top ÷ bottom`, where `bottom` is not zero.
pub(crate) fn ratio(top: i64, bottom: i64, fuel: &mut Fuel) -> Result<Rat, Stop> {
    Rat::new(Int::from_i64(top), Int::from_i64(bottom), fuel)?.ok_or(Stop::TooBig)
}

/// The number 1, as a factor or an exponent.
fn one() -> Rc<Rat> {
    Rc::new(Int::ONE.into())
}

/// Pays for a walk over a number.
pub(crate) fn pay_for(value: &Rat, fuel: &mut Fuel) -> Result<(), Stop> {
    fuel.spend(1 + (value.num().bits() + value.den().bits()) / 32)
}

/// `−value`.
fn negative(value: &Rat, fuel: &mut Fuel) -> Result<Rc<Rat>, Stop> {
    pay_for(value, fuel)?;
    Ok(value.neg().into())
}

/// The least common multiple of two numbers that are not zero.
pub(crate) fn least_multiple(a: &Int, b: &Int, fuel: &mut Fuel) -> Result<Int, Stop> {
    let common = a.gcd(b, fuel)?;
    let part = b.div_rem(&common, fuel)?.map_or(Int::ONE, |(quotient, _)| quotient);
    a.mul(&part, fuel)
}

/// An order for sorting that costs nothing. It is not the order of size.
fn order(a: &Rat, b: &Rat) -> Ordering {
    a.den().cmp(b.den()).then_with(|| a.num().cmp(b.num()))
}

impl Ord for Canon {
    fn cmp(&self, other: &Canon) -> Ordering {
        match (&self.0, &other.0) {
            (Rational(a), Rational(b)) => order(a, b),
            (Rational(_), Form::Sum(_)) => Ordering::Less,
            (Form::Sum(_), Rational(_)) => Ordering::Greater,
            (Form::Sum(a), Form::Sum(b)) if Rc::ptr_eq(a, b) => Ordering::Equal,
            (Form::Sum(a), Form::Sum(b)) => a.terms.cmp(&b.terms),
        }
    }
}

impl Ord for Term {
    fn cmp(&self, other: &Term) -> Ordering {
        self.powers.cmp(&other.powers).then_with(|| order(&self.factor, &other.factor))
    }
}

impl Ord for Power {
    fn cmp(&self, other: &Power) -> Ordering {
        self.base.cmp(&other.base).then_with(|| order(&self.exponent, &other.exponent))
    }
}

impl core::fmt::Debug for Factorial {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{:?}!", self.n)
    }
}

impl Ord for Factorial {
    fn cmp(&self, other: &Factorial) -> Ordering {
        self.n.cmp(&other.n)
    }
}

impl PartialEq for Factorial {
    fn eq(&self, other: &Factorial) -> bool {
        self.n == other.n
    }
}

impl Eq for Factorial {}

impl Identity {
    pub(crate) fn digits(&self) -> Option<&Real> {
        (*self.0).as_ref()
    }
}

impl core::fmt::Debug for Identity {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{:p}", self.0)
    }
}

impl Ord for Identity {
    fn cmp(&self, other: &Identity) -> Ordering {
        Rc::as_ptr(&self.0).cmp(&Rc::as_ptr(&other.0))
    }
}

impl PartialEq for Identity {
    fn eq(&self, other: &Identity) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Identity {}

macro_rules! partial_order_from_order {
    ($($name:ty),*) => {$(
        impl PartialOrd for $name {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                Some(self.cmp(other))
            }
        }
    )*};
}
partial_order_from_order!(Canon, Term, Power, Factorial, Identity);
