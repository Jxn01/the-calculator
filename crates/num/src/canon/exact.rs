//! Forms as people write them.
use super::Form::Rational;
use super::{Base, Canon, Power, Term, least_multiple, negative, sorted};
use crate::{Fuel, Int, Rat, Stop};
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

/// The exact form of a number as text, such as `1 + √2`, `√2 ÷ 2` or `2 ln(3)`, in a notation that is the same in every language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExactForm(String);

impl ExactForm {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ExactForm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Longer sums are no easier to read than digits.
const MOST_TERMS: usize = 4;

/// The same for whole numbers of more binary digits.
const LONGEST: u64 = 4096;

/// More than any form within these limits costs.
const COST: u64 = 1 << 22;

/// Why there is no text: a stop, or a piece that has no notation.
pub(super) struct NoText;

impl From<Stop> for NoText {
    fn from(_: Stop) -> NoText {
        NoText
    }
}

impl Canon {
    /// The form as text; none if it is long, or has a piece that is only known as a whole.
    pub fn exact(&self) -> Option<ExactForm> {
        self.text(&mut Fuel::new(COST)).ok().map(ExactForm)
    }

    /// The order of the terms: fractions, then roots by index and by what stands under them, then everything else; but a term that is added
    /// comes before all that are taken away.
    fn text(&self, fuel: &mut Fuel) -> Result<String, NoText> {
        let plain = self.in_plain_roots(fuel)?;
        // A root of a sum that comes out as it was typed is no news. With a fraction before it, it was typed as something else.
        let is_other = |term: &Term| term.factor.to_int().is_none() && term.powers.iter().any(Power::is_of_sum);
        if plain == *self && plain.has(Power::is_of_sum) && !plain.sum_terms().iter().any(is_other) {
            return Err(NoText);
        }
        if let Some(value) = plain.as_rat() {
            let sign = if value.signum() < 0 { "−" } else { "" };
            let top = digits(&value.num().abs(), fuel)?;
            return Ok(match value.to_int() {
                Some(_) => [sign, &top].concat(),
                None => [sign, &top, "/", &digits(value.den(), fuel)?].concat(),
            });
        }
        let terms = plain.sum_terms();
        let is_alone = terms.len() == 1;
        // `1 + √2 sin(1)^(−1)` is no way to write a number.
        let is_mixed = !is_alone
            && plain.has(|power| matches!(power.base, Base::Prime(_) | Base::Sum(_)))
            && plain.has(|power| power.exponent.signum() < 0 && !matches!(power.base, Base::Pi));
        if terms.len() > MOST_TERMS || is_mixed {
            return Err(NoText);
        }
        let mut written = Vec::with_capacity(terms.len());
        for term in terms {
            written.push(Written::new(term, is_alone, fuel)?);
        }
        let mut written = sorted(written, |a, b| a.rank.cmp(&b.rank));
        if let Some(first) = written.iter().position(|term| term.factor.signum() > 0) {
            written[..=first].rotate_right(1);
        }
        let mut bottom = Int::ONE;
        for term in &written {
            bottom = least_multiple(&bottom, term.factor.den(), fuel)?;
        }
        let mut sum = String::new();
        for term in &written {
            let top = term.factor.num().mul(&quotient(&bottom, term.factor.den(), fuel)?, fuel)?;
            sum.push_str(match (sum.is_empty(), top.signum() < 0) {
                (true, false) => "",
                (true, true) => "−",
                (false, false) => " + ",
                (false, true) => " − ",
            });
            sum.push_str(&product(&top.abs(), &term.above, fuel)?);
        }
        let below = written.pop().map_or(Vec::new(), |term| term.below);
        if bottom == Int::ONE && below.is_empty() {
            return Ok(sum);
        }
        let has_brackets = below.len() + usize::from(bottom != Int::ONE) > 1;
        let below = product(&bottom, &below, fuel)?;
        let sum = if is_alone { sum } else { ["(", &sum, ")"].concat() };
        Ok(if has_brackets { [&sum, " ÷ (", &below, ")"].concat() } else { [&sum, " ÷ ", &below].concat() })
    }
}

/// One term on its way to the page.
struct Written {
    factor: Rc<Rat>,
    above: Vec<String>,
    below: Vec<String>,
    /// What decides the place in the sum: everything that is not a root of a whole number, the index of the root, what is under it.
    rank: (Vec<Power>, Int, Int),
}

impl Written {
    /// `can_divide` says that a negative exponent may become a division.
    fn new(term: &Term, can_divide: bool, fuel: &mut Fuel) -> Result<Written, NoText> {
        // Roots with the same index stand under one sign.
        let mut roots: Vec<(Int, Int)> = Vec::new();
        let (mut pieces, mut nested) = (Vec::new(), None);
        for power in &term.powers {
            match &power.base {
                Base::Prime(prime) => {
                    let times =
                        power.exponent.num().to_i64().and_then(|times| u64::try_from(times).ok()).ok_or(NoText)?;
                    let under = prime.pow(times.min(LONGEST), fuel)?;
                    match roots.iter_mut().find(|(index, _)| index == power.exponent.den()) {
                        Some((_, product)) => *product = product.mul(&under, fuel)?,
                        None => roots.push((power.exponent.den().clone(), under)),
                    }
                }
                Base::Exp(x) if *power.exponent == Int::ONE.into() => pieces.extend(powers_in(x)),
                Base::Sum(sum) if nested.is_none() && power.is_root() => nested = Some(sum),
                _ => pieces.push(power.clone()),
            }
        }
        let roots = sorted(roots, Ord::cmp);
        let (mut index, under) = roots.last().cloned().unwrap_or((Int::ZERO, Int::ZERO));
        let (mut above, mut beside) = (Vec::new(), Int::ONE);
        for (index, under) in roots {
            // The square root beside a root of a sum goes under the same sign.
            if nested.is_some() && index == Int::from_i64(2) {
                beside = under;
            } else {
                above.push(root(&index, &under, fuel)?);
            }
        }
        if let Some(sum) = nested {
            // An angle with an eighth or a fifth in it can go together with this root in ways that are not looked for.
            for power in &pieces {
                if let Base::Angle(_, bottom) = &power.base
                    && bottom.to_i64().is_none_or(|bottom| bottom % 8 == 0 || bottom % 5 == 0)
                {
                    return Err(NoText);
                }
            }
            index = Int::from_i64(i64::MAX);
            above.push(["√(", &sum.scale(&beside.into(), fuel)?.text(fuel)?, ")"].concat());
        }
        let mut below = Vec::new();
        for power in &pieces {
            let is_below = can_divide && (power.exponent.signum() < 0 || is_e_to_less(&power.base, fuel));
            let power = if is_below { inverse(power, fuel)? } else { power.clone() };
            let text = text_of_power(&power, fuel)?;
            if is_below { &mut below } else { &mut above }.push(text);
        }
        Ok(Written { factor: term.factor.clone(), above, below, rank: (pieces, index, under) })
    }
}

/// `e^(q ln p + …)`, which stands for a power that is too long to be written out, as a product of `p^q` and the rest.
fn powers_in(exponent: &Canon) -> Vec<Power> {
    let (mut powers, mut rest) = (Vec::new(), Vec::new());
    for term in exponent.terms() {
        if matches!(term.only_base(), Some(Base::Log(_))) {
            powers.push(Power { base: Base::Exp(term.into()), exponent: super::one() });
        } else {
            rest.push(term);
        }
    }
    if !rest.is_empty() {
        powers.push(Power { base: Base::Exp(Canon::from_sorted(rest)), exponent: super::one() });
    }
    powers
}

/// Whether this is `e` to a power that is written with nothing but terms that are taken away.
fn is_e_to_less(base: &Base, fuel: &mut Fuel) -> bool {
    let is_less = |x: Canon| x.terms().iter().all(|term| term.factor.signum() < 0);
    matches!(base, Base::Exp(x) if x.in_plain_roots(fuel).is_ok_and(is_less))
}

/// `1 ÷ power`.
fn inverse(power: &Power, fuel: &mut Fuel) -> Result<Power, Stop> {
    Ok(match &power.base {
        Base::Exp(x) => Power { base: Base::Exp(x.neg(fuel)?), exponent: power.exponent.clone() },
        base => Power { base: base.clone(), exponent: negative(&power.exponent, fuel)? },
    })
}

fn text_of_power(power: &Power, fuel: &mut Fuel) -> Result<String, NoText> {
    let base = match &power.base {
        Base::Pi if power.is_root() => return Ok(String::from("√π")),
        Base::Pi => String::from("π"),
        Base::Log(prime) => ["ln(", &digits(prime, fuel)?, ")"].concat(),
        Base::Exp(x) if *x == Canon::whole(1) => return Ok(String::from("e")),
        Base::Exp(x) => {
            let (base, exponent) = match x.terms().as_slice() {
                [term] if let Some(Base::Log(prime)) = term.only_base() => {
                    (digits(prime, fuel)?, Canon(Rational(term.factor.clone())))
                }
                _ => (String::from("e"), x.clone()),
            };
            let is_whole = exponent.as_rat().is_some_and(|x| x.to_int().is_some() && x.signum() > 0);
            let exponent = exponent.text(fuel)?;
            let is_bare = is_whole || exponent == "π";
            return Ok(text_with_exponent(&base, &exponent, is_bare));
        }
        Base::Cos(x) => ["cos(", &x.text(fuel)?, ")"].concat(),
        Base::Sin(x) => ["sin(", &x.text(fuel)?, ")"].concat(),
        Base::Angle(top, bottom) => angle(top, bottom, fuel)?,
        Base::Prime(_)
        | Base::Ln(_)
        | Base::Atan(_)
        | Base::Asin(_)
        | Base::Sum(_)
        | Base::Factorial(_)
        | Base::Opaque(_)
        | Base::AlmostZero(_) => {
            return Err(NoText);
        }
    };
    if *power.exponent == Int::ONE.into() {
        return Ok(base);
    }
    let exponent = Canon(Rational(power.exponent.clone())).text(fuel)?.replace('/', " ÷ ");
    let is_bare = power.exponent.to_int().is_some() && power.exponent.signum() > 0;
    Ok(text_with_exponent(&base, &exponent, is_bare))
}

fn text_with_exponent(base: &str, exponent: &str, is_bare: bool) -> String {
    if is_bare { [base, "^", exponent].concat() } else { [base, "^(", exponent, ")"].concat() }
}

/// `cos(top π ÷ bottom)`, or the sine of the angle that completes a quarter turn if that is the simpler fraction, or the smaller one of two that
/// are as simple.
fn angle(top: &Int, bottom: &Int, fuel: &mut Fuel) -> Result<String, NoText> {
    let turn = Rat::new(top.clone(), bottom.clone(), fuel)?.ok_or(NoText)?;
    let other = super::ratio(1, 2, fuel)?.sub(&turn, fuel)?;
    let (name, turn) = if super::order(&other, &turn).is_lt() { ("sin", other) } else { ("cos", turn) };
    Ok([name, "(", &Canon::pi().scale(&turn, fuel)?.text(fuel)?, ")"].concat())
}

/// The root of a whole number, with the signs that there are.
fn root(index: &Int, under: &Int, fuel: &mut Fuel) -> Result<String, NoText> {
    let under = digits(under, fuel)?;
    Ok(match index.to_i64() {
        Some(2) => ["√", &under].concat(),
        Some(3) => ["∛", &under].concat(),
        Some(4) => ["∜", &under].concat(),
        _ => [&under, "^(1 ÷ ", &digits(index, fuel)?, ")"].concat(),
    })
}

/// A product as text. A factor that starts with a letter or a root sign needs no sign for "times".
fn product(factor: &Int, pieces: &[String], fuel: &mut Fuel) -> Result<String, NoText> {
    let mut text = if *factor == Int::ONE && !pieces.is_empty() { String::new() } else { digits(factor, fuel)? };
    for piece in pieces {
        if !text.is_empty() {
            text.push_str(if piece.starts_with(|c: char| c.is_ascii_digit()) { " × " } else { " " });
        }
        text.push_str(piece);
    }
    Ok(text)
}

fn digits(value: &Int, fuel: &mut Fuel) -> Result<String, NoText> {
    if value.bits() > LONGEST { Err(NoText) } else { Ok(value.to_decimal(fuel)?) }
}

fn quotient(a: &Int, b: &Int, fuel: &mut Fuel) -> Result<Int, NoText> {
    a.div_rem(b, fuel)?.map(|(quotient, _)| quotient).ok_or(NoText)
}
