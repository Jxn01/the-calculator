//! Numbers, and what the dots, commas and spaces among their digits mean.
//!
//! The rule, for a mark directly between two digits:
//!
//! 1. **A comma separates two arguments** where a function needs it for that: see [`Comma`] for where, and [`Typed::separator`] for the exceptions.
//! 2. **A mark used twice groups** the digits: `1,234,567`, `1.234.567`. So do spaces: `1 234 567`.
//! 3. **Of a dot and a comma, the last is the decimal mark** and the other groups: `1,234.5`, `1.234,5`.
//! 4. **A single dot is the decimal mark.**
//! 5. **A single comma** is the decimal mark in Hungarian. In English it groups if the groups fit, `1,234`, and is the decimal mark if not, `3,14`.
//!
//! Groups fit when one to three digits, the first of them not 0, are followed by threes. Digits after the decimal mark may be grouped by spaces only.
//! Marks that fit none of this make no number.

use crate::ast::{Decimal, Locale};
use crate::token::APPLIED;
use alloc::{string::String, vec, vec::Vec};
use core::iter;

/// What a comma directly between two digits is, by the bracket it stands in.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Comma {
    /// Part of the number: there is one argument at most.
    InNumber,
    /// Part of the number: something else separates the arguments, or one is enough.
    AmongArguments,
    /// The separator, as the function needs two arguments and nothing else separates them.
    Separates,
    /// The separator too, but the function would also do with one argument.
    MaySeparate,
}

impl Comma {
    /// Inside the bracket of a function that takes `fewest` to `most` arguments. `listed`: something in it can only be a separator.
    pub fn inside((fewest, most): (usize, usize), listed: bool, locale: Locale) -> Comma {
        match (fewest, locale) {
            _ if most == 1 => Comma::InNumber,
            _ if listed => Comma::AmongArguments,
            (1, Locale::Hu) => Comma::AmongArguments,
            (1, Locale::En) => Comma::MaySeparate,
            _ => Comma::Separates,
        }
    }
}

/// For each opening bracket, whether a separator stands directly inside: `;`, or a comma that is not between two digits.
pub fn listed(text: &[char]) -> Vec<bool> {
    let mut listed = vec![false; text.len()];
    let mut opens = vec![];
    for (at, c) in text.iter().enumerate() {
        match c {
            '(' | '[' | '{' => opens.push(at),
            ')' | ']' | '}' => {
                opens.pop();
            }
            ',' if at.checked_sub(1).is_some_and(|before| is_digit(text, before)) && is_digit(text, at + 1) => {}
            ';' | ',' => {
                if let Some(open) = opens.last().and_then(|open| listed.get_mut(*open)) {
                    *open = true;
                }
            }
            _ => {}
        }
    }
    listed
}

/// Where a number stands, as far as that changes what it is.
#[derive(Clone, Copy)]
pub struct Spot {
    pub locale: Locale,
    pub comma: Comma,
    /// Whether it starts the first argument of a function.
    pub leads: bool,
    /// Whether spaces may group its digits.
    pub spaces: bool,
}

impl Spot {
    /// Whether a comma may be the decimal mark with a digit on one side only: `,5`.
    fn has_free_comma(self) -> bool {
        self.locale == Locale::Hu && self.comma == Comma::InNumber
    }
}

pub enum Scan {
    Number {
        value: Decimal,
        ten: Option<TenPower>,
        /// Where it ends in the text.
        end: usize,
    },
    Unfinished,
    Nonsense,
}

/// The power in `6e23`.
pub struct TenPower {
    pub negative: bool,
    pub digits: String,
}

/// Reads the number that starts at `at`, which is a digit, a dot or a comma.
///
/// - The decimal mark of the language may also stand at the start or the end, as the dot may in both: `.5`, `5.`.
/// - Where the text ends, any other mark with no digit after it, or a last group with digits missing, is unfinished.
/// - `6e23` is one number, `0x10` is none.
pub fn number(text: &[char], at: usize, spot: Spot) -> Scan {
    if text.get(at) == Some(&',') && !spot.has_free_comma() {
        return Scan::Nonsense;
    }
    let mut n = Typed::take(text, at, spot.spaces);
    if n.digits.is_empty() {
        return if at + 1 >= text.len() { Scan::Unfinished } else { Scan::Nonsense };
    }
    match n.separator(text, spot) {
        Ok(Some(i)) => n.end_before(i),
        Ok(None) => {}
        Err(Unclear) => return Scan::Nonsense,
    }
    if let Some(sign) = n.mark_at_the_end(text, spot) {
        let ends_text = n.end + 1 >= text.len();
        n.marks.push(Mark { sign, at: n.end, digits: n.digits.len() });
        if (sign == '.' || spot.has_free_comma()) && n.whole(n.digits.len(), spot.locale).is_some() {
            n.end += 1;
        } else if ends_text && n.may_grow(spot.locale) {
            return Scan::Unfinished;
        } else if sign == ',' && spot.comma != Comma::InNumber {
            // a separator after all
            n.marks.pop();
        } else {
            return Scan::Nonsense;
        }
    }

    let Some(whole) = n.whole(n.digits.len(), spot.locale) else {
        let growing = n.end >= text.len() && n.may_grow(spot.locale);
        return if growing { Scan::Unfinished } else { Scan::Nonsense };
    };
    let Ok(scale) = u32::try_from(n.digits.len() - whole) else { return Scan::Nonsense };
    if n.end == at + 1 && n.digits == "0" && is_code(text.get(n.end..).unwrap_or(&[])) {
        return Scan::Nonsense;
    }
    let value = Decimal { digits: without_zeros(&n.digits).into(), scale };
    let Some((ten, end)) = ten_power(text, n.end) else { return Scan::Number { value, ten: None, end: n.end } };
    let separates = matches!(spot.comma, Comma::Separates | Comma::MaySeparate);
    let goes_on = match text.get(end) {
        // `6e2,5` has a decimal mark in the power
        Some(',') => !separates && is_digit(text, end + 1),
        // `2e3e4`, or a sign in `2e3` that cannot be seen
        _ => ten_power(text, end).is_some(),
    };
    if goes_on { Scan::Nonsense } else { Scan::Number { value, ten: Some(ten), end } }
}

/// A dot, a comma or a space in a number.
struct Mark {
    sign: char,
    /// Where it stands in the text.
    at: usize,
    /// How many digits of the number stand before it.
    digits: usize,
}

/// Digits and the marks among them, before it is clear what they mean.
struct Typed {
    digits: String,
    marks: Vec<Mark>,
    /// Where they end in the text.
    end: usize,
}

/// A comma that could separate as well as not.
struct Unclear;

impl Typed {
    /// All digits from `end` on that marks hold together.
    fn take(text: &[char], mut end: usize, spaces: bool) -> Typed {
        let mut digits = String::new();
        let mut marks = Vec::new();
        loop {
            while let Some(d) = text.get(end).filter(|c| c.is_ascii_digit()) {
                digits.push(*d);
                end += 1;
            }
            match text.get(end) {
                Some(&sign @ ' ') if spaces && is_group(text, end + 1) => {
                    marks.push(Mark { sign, at: end, digits: digits.len() })
                }
                Some(&sign @ ('.' | ',')) if is_digit(text, end + 1) => {
                    marks.push(Mark { sign, at: end, digits: digits.len() })
                }
                _ => return Typed { digits, marks, end },
            }
            end += 1;
        }
    }

    /// Which of the marks is a comma that separates two arguments, where [`Comma`] lets one do so. None does
    ///
    /// - when there are two, as they group: `log(1,234,567)`;
    /// - before a needless zero, as no argument starts so: `log(1,000)`;
    /// - after a 1 that would be the base, or the root, of a function that also takes one argument, as there is no base 1: `log(1,250)`.
    ///
    /// With a dot besides, `log(2,234.5)` may have one argument as well as two.
    fn separator(&self, text: &[char], spot: Spot) -> Result<Option<usize>, Unclear> {
        if matches!(spot.comma, Comma::InNumber | Comma::AmongArguments) {
            return Ok(None);
        }
        let mut commas = self.marks.iter().enumerate().filter(|(_, m)| m.sign == ',');
        let (Some((i, comma)), None) = (commas.next(), commas.next()) else { return Ok(None) };
        if is_needless_zero(text, comma.at + 1) {
            return Ok(None);
        }
        if spot.comma == Comma::MaySeparate {
            if spot.leads && i == 0 && comma.digits == 1 && self.digits.starts_with('1') {
                return Ok(None);
            }
            let has_dot = self.marks.iter().any(|m| m.sign == '.');
            if has_dot && self.whole(self.digits.len(), spot.locale).is_some() {
                return Err(Unclear);
            }
        }
        Ok(Some(i))
    }

    fn end_before(&mut self, i: usize) {
        if let Some(mark) = self.marks.get(i) {
            self.end = mark.at;
            self.digits.truncate(mark.digits);
        }
        self.marks.truncate(i);
    }

    /// The mark right after the last digit, if it belongs to the number.
    fn mark_at_the_end(&self, text: &[char], spot: Spot) -> Option<char> {
        let after = text.get(self.end + 1);
        match text.get(self.end) {
            Some('.') => Some('.'),
            Some(',') if after.is_none() || spot.has_free_comma() && !matches!(after, Some('\0'..=' ')) => Some(','),
            _ => None,
        }
    }

    /// How many digits stand before the decimal mark when there are `count` in all, or `None` when the marks make no number.
    fn whole(&self, count: usize, locale: Locale) -> Option<usize> {
        let marks = &self.marks;
        let Some((i, last)) = marks.iter().enumerate().rfind(|(_, m)| m.sign != ' ') else {
            return self.groups_fit(marks, count).then_some(count);
        };
        let repeated = marks.iter().filter(|m| m.sign == last.sign).count() > 1;
        let may_group = repeated || last.sign == ',' && locale == Locale::En;
        if may_group && self.groups_fit(marks, count) {
            return Some(count);
        }
        let (before, after) = (marks.get(..i)?, marks.get(i + 1..)?);
        // after the decimal mark only spaces are left, as it is the last of the others
        let fraction_fits = after.first().is_none_or(|m| m.digits == last.digits + 3 && in_threes(after, count));
        (!repeated && self.groups_fit(before, last.digits) && fraction_fits).then_some(last.digits)
    }

    /// Whether these marks, all of one kind, group the first `end` digits.
    fn groups_fit(&self, marks: &[Mark], end: usize) -> bool {
        marks.first().is_none_or(|first| {
            matches!(first.digits, 1..=3)
                && !self.digits.starts_with('0')
                && marks.iter().all(|m| m.sign == first.sign)
                && in_threes(marks, end)
        })
    }

    /// Whether the marks make a number once the last group has its three digits: `1,234,5` on the way to `1,234,567`.
    fn may_grow(&self, locale: Locale) -> bool {
        self.marks.last().is_some_and(|last| {
            let full = last.digits + 3;
            self.digits.len() < full && self.whole(full, locale).is_some()
        })
    }
}

/// Whether three digits follow each mark, the last one's ending at `end`.
fn in_threes(marks: &[Mark], end: usize) -> bool {
    let ends = marks.iter().skip(1).map(|m| m.digits).chain(iter::once(end));
    marks.iter().zip(ends).all(|(m, end)| end == m.digits + 3)
}

fn is_digit(text: &[char], at: usize) -> bool {
    text.get(at).is_some_and(char::is_ascii_digit)
}

/// Exactly three digits, or fewer when the text ends there and more may come.
fn is_group(text: &[char], at: usize) -> bool {
    let count = (at..at + 4).take_while(|i| is_digit(text, *i)).count();
    count == 3 || matches!(count, 1 | 2) && at + count == text.len()
}

/// A zero with another digit after it: no number starts so, only a group of digits does.
pub fn is_needless_zero(text: &[char], at: usize) -> bool {
    text.get(at) == Some(&'0') && is_digit(text, at + 1)
}

/// `e` or `E`, at most a keyboard's `-` or `+`, and digits, all stuck together, and where they end. With `−` or a gap that is seen, `e` is the constant.
///
/// With an [`APPLIED`] in it, it looks like a power but may be none. Then it ends where it starts, so that another one seems to follow, as in `2e3e4`,
/// and the number is refused like that one.
fn ten_power(text: &[char], start: usize) -> Option<(TenPower, usize)> {
    let mut ten = TenPower { negative: false, digits: String::new() };
    let (mut read, mut at, mut is_unclear) = (0, start, false);
    loop {
        read = match (read, text.get(at)) {
            (0..=2, Some(&APPLIED)) => {
                is_unclear = true;
                read
            }
            (0, Some('e' | 'E')) => 1,
            (1, Some(sign @ ('-' | '+'))) => {
                ten.negative = *sign == '-';
                2
            }
            (1.., Some(d @ '0'..='9')) => {
                ten.digits.push(*d);
                3
            }
            _ => return (read == 3).then_some((ten, if is_unclear { start } else { at })),
        };
        at += 1;
    }
}

/// What makes a 0 before it the start of a number in another base: `0xFF`, `0b101`, `0o17`.
fn is_code(after_zero: &[char]) -> bool {
    match after_zero {
        ['x' | 'X', digit, ..] => digit.is_ascii_hexdigit(),
        ['b' | 'B' | 'o' | 'O', digit, ..] => digit.is_ascii_digit(),
        _ => false,
    }
}

/// The digits without leading zeros.
pub fn without_zeros(digits: &str) -> &str {
    match digits.trim_start_matches('0') {
        "" => "0",
        rest => rest,
    }
}
