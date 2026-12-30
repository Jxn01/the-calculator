//! Characters, whatever keyboard or page they come from.

use alloc::vec::Vec;

/// The characters of an entry, each sign in one spelling and each letter in one piece with its accent. It starts with a space.
///
/// `None` if a [`BREAK`] stands where it may mean something.
pub fn characters(entry: &str) -> Option<Vec<char>> {
    let mut text = Vec::with_capacity(entry.len());
    let mut last = ' ';
    for c in entry.chars() {
        let Some(c) = plain(c) else { continue };
        last = match joined(last, c) {
            Some(whole) => whole,
            None if last == BREAK => return None,
            None => {
                text.push(last);
                c
            }
        };
    }
    if last != BREAK {
        text.push(last);
    }
    Some(text)
}

/// Shows where a line may break, and cannot be seen. As pages also write it for a product, or between a whole number and a fraction, it is only
/// nothing next to one of the characters in [`APART`].
const BREAK: char = '\u{200b}';

/// The gaps, operators, comparisons, brackets and bars, as [`plain`] gives them, and a [`BREAK`] itself, so that a row of them is one.
const APART: &str = " \t\n+-−*×÷^=≠<≤>≥()[]{}|\u{200b}";

/// What two characters make in one: a letter with the separate accent after it, for the accents of Hungarian, `≠` from an `=` and the stroke, and what
/// is left of a [`BREAK`] and its neighbour where it is nothing.
fn joined(c: char, next: char) -> Option<char> {
    let (from, to) = match next {
        '\u{301}' => ("aeiouAEIOU", "áéíóúÁÉÍÓÚ"),
        '\u{308}' => ("ouOU", "öüÖÜ"),
        '\u{30b}' => ("ouOU", "őűŐŰ"),
        '\u{338}' => ("=", "≠"),
        BREAK => (APART, APART),
        _ if c == BREAK => return joined(next, BREAK),
        _ => return None,
    };
    below(c, from, to)
}

/// The character in `to` at the place where `c` stands in `from`.
pub fn below(c: char, from: &str, to: &str) -> Option<char> {
    from.chars().zip(to.chars()).find(|(one, _)| *one == c).map(|(_, other)| other)
}

/// The sign between a function and its argument, a gap that cannot be seen.
pub const APPLIED: char = '\n';

/// One spelling for each sign: `−` for the many dashes, `÷` for the slashes, a plain space for the wide and narrow ones.
/// `None` for marks that cannot be seen.
///
/// The keyboard's `-` stays apart from `−`, as only `2e-3` is a power of ten. Everywhere else the two mean the same.
fn plain(c: char) -> Option<char> {
    Some(match c {
        '\u{2010}'..='\u{2015}' => '−',
        '/' | ':' | '\u{2044}' | '\u{2215}' | '\u{2236}' => '÷',
        ' '..='~' => c,
        // these two are gaps that part numbers, where a space may group the digits of one
        '\t' | '\n' | '\r' => '\t',
        '\u{2061}' => APPLIED,
        // no gap, as everything up to the space is one from here on
        '\0'..='\u{1f}' => '\u{7f}',
        '\u{a0}' | '\u{2000}'..='\u{200a}' | '\u{202f}' | '\u{205f}' | '\u{3000}' => ' ',
        '·' | '•' | '✕' | '\u{2219}' | '\u{22c5}' | '\u{2217}' => '×',
        'º' | '\u{2da}' => '°',
        // how a text is set; not U+2062 to U+2064, which make two numbers of the digits around them, and not U+202E, after which 12 is drawn as 21
        '\u{ad}'
        | '\u{200c}'..='\u{200f}'
        | '\u{202a}'..='\u{202d}'
        | '\u{2060}'
        | '\u{2066}'..='\u{2069}'
        | '\u{feff}' => {
            return None;
        }
        '\u{ff01}'..='\u{ff5e}' => return char::from_u32(c as u32 - 0xfee0).and_then(plain),
        _ => c,
    })
}

/// The digit or sign that a raised character stands for.
pub fn raised(c: char) -> Option<char> {
    below(c, "⁰¹²³⁴⁵⁶⁷⁸⁹⁻", "0123456789−")
}

/// The digit that a lowered character stands for.
pub fn lowered(c: char) -> Option<char> {
    matches!(c, '₀'..='₉').then(|| char::from_u32(c as u32 - '₀' as u32 + '0' as u32)).flatten()
}

/// What closes an opening bracket.
pub fn closing(c: char) -> Option<char> {
    below(c, "([{", ")]}")
}
