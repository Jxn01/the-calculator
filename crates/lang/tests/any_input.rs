//! No entry breaks the reader, whatever its content, length or depth.

#[path = "../../../tools/clock.rs"]
mod clock;
mod common;

use common::Dice;
use lang::{Locale, MAX_DEPTH, Read, read, write, write_link};
use std::time::Duration;

const PIECES: &[&str] = &[
    "0",
    "000",
    "050",
    "1",
    "2",
    "3",
    "9",
    "12",
    "123",
    "234",
    "567",
    "1234",
    "0.5",
    "1,5",
    ".",
    ",",
    ";",
    " ",
    " ",
    " ",
    "\u{a0}",
    "\u{202f}",
    "\t",
    ", ",
    "; ",
    "+",
    "-",
    "−",
    "*",
    "×",
    "**",
    "/",
    "÷",
    ":",
    "^",
    "^",
    "=",
    "(",
    "(",
    "(",
    ")",
    ")",
    ")",
    "|",
    "|",
    "|",
    "!",
    "%",
    "°",
    "²",
    "³",
    "⁻",
    "⁻¹",
    "√",
    "∛",
    "∜",
    "sin",
    "cos",
    "tan",
    "sin(",
    "ln",
    "log(",
    "log",
    "root(",
    "root",
    "gyök",
    "gyök(",
    "abs",
    "exp",
    "asinh",
    "tg",
    "sqrt",
    "cbrt",
    "pi",
    "π",
    "e",
    "E",
    "x",
    "y",
    "xy",
    "d",
    "d/dx",
    "mod",
    " mod ",
    "int",
    "prove",
    "integráld",
    "∫",
    "∑",
    "gcd(",
    "oldd meg",
    "hello",
    "é",
    "α",
    "２",
    "＋",
    "\u{200b}",
    "\u{2061}",
    "\u{2062}",
    "\u{2064}",
    "!!",
    "5.",
    "🙂",
    "e3",
    "2e-3",
    "E+",
    "log2",
    "log_",
    "log₁₀",
    "₂",
    "sinx",
    "cot",
    "sec^-1",
    "lg",
    "floor",
    "#",
    "<",
    ">",
    "≤",
    "<>",
    "≠",
    "[",
    "]",
    "{",
    "}",
    " % ",
    " of ",
    " x ",
    "X",
    "0x",
    "mod(",
    "sin π/",
    "π/6",
    "Σ",
    "sign",
    "the",
    "•",
    "o\u{308}",
    "\u{301}",
    "\u{338}",
];

/// Names the entry when the reader panics on it.
struct Blame<'a>(&'a str);

impl Drop for Blame<'_> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            eprintln!("while reading {:?}", self.0);
        }
    }
}

/// Reads within a millisecond. The best of a few tries counts, as the machine may be busy with something else.
fn quickly(entry: &str, locale: Locale) -> Read {
    let mut best = Duration::MAX;
    for _ in 0..20 {
        let start = clock::worked();
        let got = read(entry, locale);
        best = best.min(clock::worked() - start);
        if best < Duration::from_millis(1) {
            return got;
        }
    }
    panic!("{best:?} for {entry:?}");
}

/// Reads the entry in both languages; what it is written as must mean the same there. True when it has a meaning in English.
fn survives(entry: &str) -> bool {
    let _blame = Blame(entry);
    [Locale::En, Locale::Hu].map(|spoken| {
        let got = quickly(entry, spoken);
        if let Read::Done(e) = &got {
            for locale in [Locale::En, Locale::Hu] {
                let text = write(e, locale);
                let again = read(&text, locale);
                assert!(again == got, "{entry:?} in {spoken:?} is written {text:?}, which is {again:?}");
                let again = read(&write_link(e), locale);
                assert!(again == got, "{entry:?} in {spoken:?} has the link {:?}, which is {again:?}", write_link(e));
            }
        }
        matches!(got, Read::Done(_))
    })[0]
}

fn shuffled_pieces(part: u64) {
    let mut dice = Dice::new(1000 + part);
    let mut entry = String::new();
    let mut read = 0;
    for round in 0..200_000 {
        entry.clear();
        let len = if round % 1000 == 0 { 1000 } else { 1 + dice.below(12) };
        for _ in 0..len {
            entry.push_str(dice.pick(PIECES));
        }
        read += usize::from(survives(&entry));
    }
    assert!(read > 20_000, "only {read} entries had a meaning");
}

fn random_bytes(part: u64) {
    let mut dice = Dice::new(2000 + part);
    for _ in 0..100_000 {
        let bytes: Vec<u8> = (0..1 + dice.below(60)).map(|_| dice.next() as u8).collect();
        survives(&String::from_utf8_lossy(&bytes));
        let ascii: String = bytes.iter().map(|b| (b' ' + b % 95) as char).collect();
        survives(&ascii);
    }
}

#[test]
fn pieces_1() {
    shuffled_pieces(1);
}

#[test]
fn pieces_2() {
    shuffled_pieces(2);
}

#[test]
fn pieces_3() {
    shuffled_pieces(3);
}

/// U+200B cannot be seen: an entry with it is read as if it were not there, or refused.
#[test]
fn a_space_without_width_changes_no_meaning() {
    const SIGNS: &[&str] = &["\u{200b}", "\u{200b}", "\u{200b}\u{200b}", "\u{ad}\u{200b}", "\u{200b}\u{2060}\u{200b}"];
    let mut dice = Dice::new(4000);
    let (mut kept, mut refused) = (0, 0);
    for _ in 0..300_000 {
        let (mut entry, mut seen) = (String::new(), String::new());
        for _ in 0..1 + dice.below(8) {
            for c in dice.pick(PIECES).chars().filter(|c| *c != '\u{200b}') {
                if dice.below(8) == 0 {
                    entry.push_str(dice.pick(SIGNS));
                }
                entry.push(c);
                seen.push(c);
            }
        }
        if dice.below(8) == 0 {
            entry.push_str(dice.pick(SIGNS));
        }
        if entry == seen {
            continue;
        }
        for locale in [Locale::En, Locale::Hu] {
            let (got, meant) = (read(&entry, locale), read(&seen, locale));
            assert!(got == meant || got == Read::Nonsense, "{entry:?} is {got:?}, and {meant:?} is what is seen");
            if matches!(meant, Read::Done(_)) {
                *if got == meant { &mut kept } else { &mut refused } += 1;
            }
        }
    }
    assert!(kept > 5_000 && refused > 5_000, "{kept} {refused}");
}

#[test]
fn bytes_1() {
    random_bytes(1);
}

#[test]
fn bytes_2() {
    random_bytes(2);
}

/// Runs on a stack of 256 KB, a quarter of what the browser gives.
fn on_a_small_stack(f: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new().stack_size(256 << 10).spawn(f).unwrap().join().unwrap();
}

#[test]
fn long_entries() {
    on_a_small_stack(|| {
        for piece in [
            "1+",
            "1-",
            "x*",
            "2/",
            "y ",
            "7 mod ",
            "sin x+",
            "(1)+",
            "2|x|+",
            "1,5+",
            "root(2,3)+",
            "3x4+",
            "10%3+",
            "mod(7;3)+",
            "sin π/6+",
            "[1]+",
            "log2 8+",
            "5!!+",
            "3\u{2062}4+",
            "2\u{2062}",
            "2\u{2061}e\u{2061}*",
            "2e+\u{2061}x+",
            "2\u{200b}\u{200b}+\u{200b}",
        ] {
            for chars in [10_000, 1_000_000] {
                let entry = piece.repeat(chars / piece.len()) + "1";
                let Read::Done(e) = read(&entry, Locale::En) else { panic!("{piece}") };
                let shown = format!("{e:?}");
                assert!(shown.starts_with("Bin(") && shown.ends_with(')'), "{piece}");
                let text = write(&e, Locale::Hu);
                assert!(read(&text, Locale::Hu) == Read::Done(e), "{piece}");
            }
        }
    });
}

#[test]
fn deep_entries() {
    on_a_small_stack(|| {
        for (open, close) in [
            ("(", ")"),
            ("|", "|"),
            ("sin(", ")"),
            ("sin ", ""),
            ("√", ""),
            ("√(", ")"),
            ("-", ""),
            ("2^", ""),
            ("root(3,", ")"),
            ("[", "]"),
            ("mod(3;", ")"),
            ("log_2(", ")"),
            ("1+(", ")"),
            ("", "!"),
            ("", "!%"),
            ("(", "+1)*2"),
            ("(", ")!"),
        ] {
            for depth in [5_000, 100_000] {
                let entry = open.repeat(depth) + "1" + &close.repeat(depth);
                assert_eq!(read(&entry, Locale::En), Read::TooDeep, "{open}1{close}");
            }
            let entry = open.repeat(60) + "1" + &close.repeat(60);
            assert!(survives(&entry), "{entry}");
        }
        let unclosed = "(".repeat(5_000);
        assert_eq!(read(&unclosed, Locale::En), Read::TooDeep);
        assert_eq!(read(&(unclosed + "1"), Locale::En), Read::TooDeep);
    });
}

/// The deepest entries that are read can be written and read again.
#[test]
fn the_limit_holds_for_what_is_written() {
    on_a_small_stack(|| {
        for (open, close) in [
            ("(", ")"),
            ("|", "|"),
            ("sin ", ""),
            ("√", ""),
            ("-", ""),
            ("2^", ""),
            ("1+(", ")"),
            ("(", "+1)*2"),
            ("", "!"),
            ("2^-", ""),
            ("-(", ")*2"),
            ("2+-(", ")*2"),
            ("2+(", "%)"),
            ("2+-(", ")%"),
        ] {
            let deepest = (1..=MAX_DEPTH as usize + 1)
                .rev()
                .map(|depth| open.repeat(depth) + "1" + &close.repeat(depth))
                .find(|entry| matches!(read(entry, Locale::En), Read::Done(_)));
            assert!(survives(&deepest.expect("some depth is read")));
        }
        // brackets around what needs brackets of its own only when it is written
        for (outer, inner) in [(50, 50), (100, 99), (100, 101), (150, 150), (199, 1), (199, 199)] {
            for piece in ["2^", "sin ", "-", "√"] {
                survives(&("(".repeat(outer) + &piece.repeat(inner) + "1" + &"+1)*2".repeat(outer)));
            }
        }
        let brackets = |n: usize| "(".repeat(n) + "1" + &")".repeat(n);
        assert!(matches!(read(&brackets(MAX_DEPTH as usize), Locale::En), Read::Done(_)));
        assert_eq!(read(&brackets(MAX_DEPTH as usize + 1), Locale::En), Read::TooDeep);
    });
}
