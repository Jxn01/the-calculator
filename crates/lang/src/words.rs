//! The words and signs that mean something, in English and Hungarian.

use crate::ast::{Const, Func, Locale, Word};
use crate::token::{below, closing};
use alloc::vec::Vec;
use core::str;

/// What is called by name or by a root sign.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Name {
    Func(Func),
    /// `∛`
    Third,
    /// `∜`
    Fourth,
    /// `gyök`: the square root of one argument, any root with two.
    AnyRoot,
    /// `lg`: the logarithm in base 10 only, where `log` may have another base.
    Lg,
    /// `mod(7; 3)`, another way to write `7 mod 3`.
    Mod,
}

impl Name {
    /// Whether it takes one factor, as a root sign does, and not a whole product.
    pub fn is_sign(self) -> bool {
        matches!(self, Name::Func(Func::Sqrt) | Name::Third | Name::Fourth | Name::AnyRoot)
    }

    /// The fewest and the most arguments.
    pub fn arguments(self) -> (usize, usize) {
        match self {
            Name::Func(Func::Root) | Name::Mod => (2, 2),
            Name::Func(Func::Log) | Name::AnyRoot => (1, 2),
            _ => (1, 1),
        }
    }
}

/// What `sin⁻¹` means.
pub fn inverse(f: Func) -> Option<Known> {
    Some(match f {
        Func::Sin => self::f(Func::Asin),
        Func::Cos => self::f(Func::Acos),
        Func::Tan => self::f(Func::Atan),
        Func::Sinh => self::f(Func::Asinh),
        Func::Cosh => self::f(Func::Acosh),
        Func::Tanh => self::f(Func::Atanh),
        Func::Cot => Known::Later(Word::Acot),
        Func::Sec => Known::Later(Word::Asec),
        Func::Csc => Known::Later(Word::Acsc),
        _ => return None,
    })
}

#[derive(Clone, Copy)]
pub enum Known {
    Name(Name),
    Const(Const),
    Mod,
    /// `of`, which means "times" after a percent.
    Of,
    Later(Word),
}

/// Lower case, without accents, in alphabetical order.
const WORDS: &[(&str, Known)] = &[
    ("abs", f(Func::Abs)),
    ("acos", f(Func::Acos)),
    ("acosh", f(Func::Acosh)),
    ("acot", Known::Later(Word::Acot)),
    ("acsc", Known::Later(Word::Acsc)),
    ("also", Known::Later(Word::Floor)),
    ("arccos", f(Func::Acos)),
    ("arccosh", f(Func::Acosh)),
    ("arccot", Known::Later(Word::Acot)),
    ("arccotg", Known::Later(Word::Acot)),
    ("arccsc", Known::Later(Word::Acsc)),
    ("arcctg", Known::Later(Word::Acot)),
    ("arch", f(Func::Acosh)),
    ("arcosh", f(Func::Acosh)),
    ("arcsec", Known::Later(Word::Asec)),
    ("arcsin", f(Func::Asin)),
    ("arcsinh", f(Func::Asinh)),
    ("arctan", f(Func::Atan)),
    ("arctanh", f(Func::Atanh)),
    ("arctg", f(Func::Atan)),
    ("arsh", f(Func::Asinh)),
    ("arsinh", f(Func::Asinh)),
    ("artanh", f(Func::Atanh)),
    ("arth", f(Func::Atanh)),
    ("asec", Known::Later(Word::Asec)),
    ("asin", f(Func::Asin)),
    ("asinh", f(Func::Asinh)),
    ("atan", f(Func::Atan)),
    ("atanh", f(Func::Atanh)),
    ("binom", Known::Later(Word::Binomial)),
    ("binomial", Known::Later(Word::Binomial)),
    ("binomialis", Known::Later(Word::Binomial)),
    ("bizonyitsd", Known::Later(Word::Prove)),
    ("cbrt", Known::Name(Name::Third)),
    ("ceil", Known::Later(Word::Ceil)),
    ("ceiling", Known::Later(Word::Ceil)),
    ("ch", f(Func::Cosh)),
    ("cos", f(Func::Cos)),
    ("cosec", f(Func::Csc)),
    ("cosh", f(Func::Cosh)),
    ("cot", f(Func::Cot)),
    ("cotg", f(Func::Cot)),
    ("coth", Known::Later(Word::Coth)),
    ("csc", f(Func::Csc)),
    ("csch", Known::Later(Word::Csch)),
    ("ctg", f(Func::Cot)),
    ("cth", Known::Later(Word::Coth)),
    ("derivald", Known::Later(Word::Derivative)),
    ("derivalt", Known::Later(Word::Derivative)),
    ("derivative", Known::Later(Word::Derivative)),
    ("det", Known::Later(Word::Determinant)),
    ("determinans", Known::Later(Word::Determinant)),
    ("determinant", Known::Later(Word::Determinant)),
    ("differentiate", Known::Later(Word::Derivative)),
    ("egeszresz", Known::Later(Word::Floor)),
    ("egyszerusitsd", Known::Later(Word::Simplify)),
    ("erf", Known::Later(Word::Erf)),
    ("exp", f(Func::Exp)),
    ("expand", Known::Later(Word::Expand)),
    ("factor", Known::Later(Word::Factor)),
    ("faktorizald", Known::Later(Word::Factor)),
    ("fejtsd", Known::Later(Word::Expand)),
    ("felso", Known::Later(Word::Ceil)),
    ("floor", Known::Later(Word::Floor)),
    ("gamma", Known::Later(Word::Gamma)),
    ("gcd", Known::Later(Word::Gcd)),
    ("gyok", Known::Name(Name::AnyRoot)),
    ("hatarertek", Known::Later(Word::Limit)),
    ("integral", Known::Later(Word::Integrate)),
    ("integrald", Known::Later(Word::Integrate)),
    ("integrate", Known::Later(Word::Integrate)),
    ("kerekites", Known::Later(Word::Round)),
    ("kerekitsd", Known::Later(Word::Round)),
    ("kobgyok", Known::Name(Name::Third)),
    ("lcm", Known::Later(Word::Lcm)),
    ("lg", Known::Name(Name::Lg)),
    ("lim", Known::Later(Word::Limit)),
    ("limit", Known::Later(Word::Limit)),
    ("lkkt", Known::Later(Word::Lcm)),
    ("ln", f(Func::Ln)),
    ("lnko", Known::Later(Word::Gcd)),
    ("log", f(Func::Log)),
    ("max", Known::Later(Word::Max)),
    ("min", Known::Later(Word::Min)),
    ("mod", Known::Mod),
    ("ncr", Known::Later(Word::Binomial)),
    ("negyzetgyok", f(Func::Sqrt)),
    ("npr", Known::Later(Word::Permutations)),
    ("of", Known::Of),
    ("oldd", Known::Later(Word::Solve)),
    ("osszeg", Known::Later(Word::Sum)),
    ("pi", Known::Const(Const::Pi)),
    ("prim", Known::Later(Word::Prime)),
    ("prime", Known::Later(Word::Prime)),
    ("product", Known::Later(Word::Product)),
    ("prove", Known::Later(Word::Prove)),
    ("root", f(Func::Root)),
    ("round", Known::Later(Word::Round)),
    ("sec", f(Func::Sec)),
    ("sech", Known::Later(Word::Sech)),
    ("sgn", Known::Later(Word::Sign)),
    ("sh", f(Func::Sinh)),
    ("sign", Known::Later(Word::Sign)),
    ("simplify", Known::Later(Word::Simplify)),
    ("sin", f(Func::Sin)),
    ("sinh", f(Func::Sinh)),
    ("solve", Known::Later(Word::Solve)),
    ("sqrt", f(Func::Sqrt)),
    ("sum", Known::Later(Word::Sum)),
    ("szignum", Known::Later(Word::Sign)),
    ("szorzat", Known::Later(Word::Product)),
    ("szumma", Known::Later(Word::Sum)),
    ("tan", f(Func::Tan)),
    ("tanh", f(Func::Tanh)),
    ("tg", f(Func::Tan)),
    ("th", f(Func::Tanh)),
    ("zeta", Known::Later(Word::Zeta)),
];

const LONGEST: usize = 13;

const fn f(func: Func) -> Known {
    Known::Name(Name::Func(func))
}

/// What the text begins with, as far as letters go.
#[derive(Clone, Copy)]
pub enum Run {
    /// A word or sign, and how many characters it takes.
    Known(Known, usize),
    /// One or two letters, each a quantity of its own.
    Letters(char),
    /// The entry ends in the middle of a known word.
    Beginning,
    Unknown,
    NoLetter,
}

pub fn run(text: &[char]) -> Run {
    let Some(&first) = text.first() else { return Run::NoLetter };
    let sign = match first {
        'π' => Known::Const(Const::Pi),
        '√' => f(Func::Sqrt),
        '∛' => Known::Name(Name::Third),
        '∜' => Known::Name(Name::Fourth),
        '∫' => Known::Later(Word::Integrate),
        '∑' | 'Σ' => Known::Later(Word::Sum),
        '∏' | 'Π' => Known::Later(Word::Product),
        c if is_letter(c) => return word(text, first),
        _ => return Run::NoLetter,
    };
    Run::Known(sign, 1)
}

fn word(text: &[char], first: char) -> Run {
    let len = text.iter().take_while(|c| is_letter(**c)).count();
    let letters = || text.iter().take(len);
    let mut buffer = [0; LONGEST];
    let mut folded = 0;
    for (slot, b) in buffer.iter_mut().zip(letters().map_while(|c| fold(*c))) {
        *slot = b;
        folded += 1;
    }
    // the first `n` letters, if a known word may have them
    let start = |n: usize| buffer.get(..n.min(folded)).filter(|b| b.len() == n).and_then(|b| str::from_utf8(b).ok());

    if len > 1
        && let Some((word, known)) = start(len).and_then(|w| Some((w, lookup(w)?)))
    {
        let refused =
            matches!(known, Known::Name(_)) && text.get(len) == Some(&'π') && !may_stick(word, 'π', text, len + 1);
        return if refused { Run::Unknown } else { Run::Known(known, len) };
    }
    if len <= 2 && letters().all(|c| is_variable(*c)) {
        return Run::Letters(first);
    }
    // `sinx` and `sinpi`: the name is taken now, and what is stuck to it next
    let letter = letters().next_back().copied().filter(|c| is_variable(*c)).map(|c| (c, len - 1));
    let pi = start(len).filter(|w| w.ends_with("pi")).map(|_| ('π', len - 2));
    for (stuck, name) in [letter, pi].into_iter().flatten() {
        if let Some(word) = start(name)
            && let Some(known @ Known::Name(_)) = lookup(word)
            && may_stick(word, stuck, text, len)
        {
            return Run::Known(known, name);
        }
    }
    if len == text.len() && start(len).is_some_and(begins_a_word) { Run::Beginning } else { Run::Unknown }
}

/// Whether one letter or `π` may be stuck to the name of a function. The shortest names would make functions of `the` and `she`, an `e` one of
/// `sine`, and with a digit or a bracket after it, as in `sinc(1)`, it is the name of something else.
fn may_stick(name: &str, stuck: char, text: &[char], end: usize) -> bool {
    let after = text.get(end..).unwrap_or(&[]);
    let next = after.iter().find(|c| !matches!(c, '\0'..=' '));
    let long_enough = name.len() >= 3 || matches!(name, "ln" | "lg" | "tg");
    let is_e = matches!(stuck, 'e' | 'E');
    long_enough
        && (!is_e || name == "ln")
        && !after.first().is_some_and(char::is_ascii_digit)
        && !next.is_some_and(|c| closing(*c).is_some())
}

fn begins_a_word(letters: &str) -> bool {
    WORDS.get(WORDS.partition_point(|(k, _)| *k < letters)).is_some_and(|(k, _)| k.starts_with(letters))
}

/// Whether the rest of the text is one or two letters that a known word starts with: `co` on the way to `cos`.
pub fn may_become_a_word(text: &[char]) -> bool {
    let letters: Option<Vec<u8>> = text.iter().take(3).map(|c| fold(*c)).collect();
    letters.is_some_and(|l| matches!(l.len(), 1 | 2) && str::from_utf8(&l).is_ok_and(begins_a_word))
}

fn lookup(word: &str) -> Option<Known> {
    let at = WORDS.binary_search_by_key(&word, |(k, _)| k).ok()?;
    WORDS.get(at).map(|(_, known)| *known)
}

fn is_variable(c: char) -> bool {
    c.is_ascii_alphabetic() || matches!(c, 'α'..='ω' | 'Α'..='Ω') && !matches!(c, 'π' | 'Σ' | 'Π')
}

/// Letters of English, Hungarian and their neighbours, and Greek. `π`, `Σ` and `Π` are signs of their own.
pub fn is_letter(c: char) -> bool {
    is_variable(c) || matches!(c, 'À'..='Ö' | 'Ø'..='ö' | 'ø'..='ſ')
}

/// The letter in lower case and without its accent, so that `integrald` is read like `integráld`.
fn fold(c: char) -> Option<u8> {
    Some(match c {
        'a'..='z' | 'A'..='Z' => (c as u8).to_ascii_lowercase(),
        _ => below(c, "áéíóöőúüűÁÉÍÓÖŐÚÜŰ", "aeiooouuuaeiooouuu")? as u8,
    })
}

/// The name a function is written with. Most are the same everywhere, as on the keys of calculators.
pub fn name(f: Func, locale: Locale) -> &'static str {
    match f {
        Func::Sqrt => "√",
        Func::Root => match locale {
            Locale::En => "root",
            Locale::Hu => "gyök",
        },
        Func::Abs => "abs",
        Func::Exp => "exp",
        Func::Ln => "ln",
        Func::Log => "log",
        Func::Sin => "sin",
        Func::Cos => "cos",
        Func::Tan => "tan",
        Func::Asin => "asin",
        Func::Acos => "acos",
        Func::Atan => "atan",
        Func::Sinh => "sinh",
        Func::Cosh => "cosh",
        Func::Tanh => "tanh",
        Func::Asinh => "asinh",
        Func::Acosh => "acosh",
        Func::Atanh => "atanh",
        Func::Cot => "cot",
        Func::Sec => "sec",
        Func::Csc => "csc",
    }
}

pub fn later(w: Word, locale: Locale) -> &'static str {
    let (en, hu) = match w {
        Word::Prove => ("prove", "bizonyítsd"),
        Word::Integrate => ("integrate", "integráld"),
        Word::Solve => ("solve", "oldd meg"),
        Word::Derivative => ("derivative", "deriváld"),
        Word::Limit => ("limit", "határérték"),
        Word::Sum => ("sum", "összeg"),
        Word::Product => ("product", "szorzat"),
        Word::Factor => ("factor", "faktorizáld"),
        Word::Expand => ("expand", "fejtsd ki"),
        Word::Simplify => ("simplify", "egyszerűsítsd"),
        Word::Gcd => ("gcd", "lnko"),
        Word::Lcm => ("lcm", "lkkt"),
        Word::Prime => ("prime", "prím"),
        Word::Coth => ("coth", "cth"),
        Word::Sech => ("sech", "sech"),
        Word::Csch => ("csch", "csch"),
        Word::Acot => ("acot", "arcctg"),
        Word::Asec => ("asec", "arcsec"),
        Word::Acsc => ("acsc", "arccsc"),
        Word::Floor => ("floor", "egészrész"),
        Word::Ceil => ("ceil", "felső egészrész"),
        Word::Round => ("round", "kerekítsd"),
        Word::Min => ("min", "min"),
        Word::Max => ("max", "max"),
        Word::Sign => ("sgn", "szignum"),
        Word::Gamma => ("gamma", "gamma"),
        Word::Zeta => ("zeta", "zéta"),
        Word::Erf => ("erf", "erf"),
        Word::Binomial => ("binom", "binom"),
        Word::Permutations => ("npr", "npr"),
        Word::Determinant => ("det", "det"),
    };
    match locale {
        Locale::En => en,
        Locale::Hu => hu,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_accent_or_a_capital_makes_no_other_word() {
        for (letters, bare) in [("aAáÁ", b'a'), ("eEéÉ", b'e'), ("iIíÍ", b'i'), ("oOóÓöÖőŐ", b'o'), ("uUúÚüÜűŰ", b'u')]
        {
            assert!(letters.chars().all(|c| fold(c) == Some(bare)), "{letters}");
        }
        assert!("àäñß0π ".chars().all(|c| fold(c).is_none()));
    }

    #[test]
    fn the_list_can_be_searched() {
        assert!(WORDS.is_sorted_by(|a, b| a.0 < b.0));
        assert_eq!(WORDS.iter().map(|w| w.0.len()).max(), Some(LONGEST));
        assert!(WORDS.iter().all(|w| w.0.bytes().all(|b| b.is_ascii_lowercase())));
    }
}
