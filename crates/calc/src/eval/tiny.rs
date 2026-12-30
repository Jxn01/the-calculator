//! Entries in which something tiny stands beside something larger, or is all there is.
use super::tests::shown;
use super::*;
use std::println;

/// For a whole entry, and not only for one question on the way.
const MOST: u64 = 1 << 28;

fn table() -> impl Iterator<Item = (&'static str, &'static str)> {
    let lines = include_str!("../../tests/tiny.tsv").lines().filter(|line| !line.starts_with('#'));
    lines.map(|line| line.split_once('\t').unwrap())
}

fn reply(entry: &str) -> String {
    shown(eval(entry, Locale::En, 20, &mut Fuel::new(MOST)).said).to_lowercase()
}

#[test]
fn tiny_numbers_have_their_digits_and_their_side() {
    let (mut asked, mut wrong) = (0, 0);
    for (entry, expected) in table() {
        let said = reply(entry);
        asked += 1;
        if said != expected {
            println!("{entry} is {said}, not {expected}");
            wrong += 1;
        }
    }
    assert_eq!(wrong, 0, "of {asked}");
}

/// The first terms of series are taken anew for every reply, and what one of them has found is not there for the next.
#[test]
fn tiny_numbers_do_not_depend_on_what_was_asked_before() {
    let (mut asked, mut wrong) = (0, 0);
    for (entry, expected) in table().filter(|(_, expected)| !expected.ends_with('e')) {
        for before in [1200, 0] {
            let mut calculator = Calculator::default();
            calculator.eval(entry, Locale::En, before, &mut Fuel::new(MOST));
            let said = shown(calculator.eval(entry, Locale::En, 20, &mut Fuel::new(MOST)).said);
            asked += 1;
            if said != expected {
                println!("{entry} after {before} digits is {said}, not {expected}");
                wrong += 1;
            }
        }
    }
    assert_eq!(wrong, 0, "of {asked}");
}

/// Their sums and roots with a million zeros in them are exact, and to take those apart costs more than the series.
#[test]
fn numbers_with_a_million_zeros_cost_no_more() {
    for (entry, expected) in [
        ("ln(1+X)", "9.99999999999999999999e-1000001"),
        ("asin(X)", "1.00000000000000000000e-1000000"),
        ("π/2-acos(X)", "1.00000000000000000000e-1000000"),
        ("asinh(X)", "9.99999999999999999999e-1000001"),
        ("acosh(1+X)", "1.41421356237309504880e-500000"),
        ("atanh(X)", "1.00000000000000000000e-1000000"),
    ] {
        assert_eq!(reply(&entry.replace('X', "10^(-1000000)")), expected, "{entry}");
    }
}

/// In these the series cancel out to the last term, or nobody knows that they do. A true zero is shown only where the form proves it.
#[test]
fn where_series_cancel_out_nothing_is_said_of_a_side() {
    let zero = "(2*atan(√2)+atan(2*√2)-π)";
    let (mut asked, mut wrong) = (0, 0);
    for x in ["10^(-700)", "10^(-5000)", "10^(-100000)"] {
        for (entry, expected) in [
            // −x³/6 is far below what was looked at.
            ("Z+X-sin(X)", "0.00000000000000000000e0"),
            ("Z+X > sin(X)", "cant"),
            ("Z+X = sin(X)", "cant"),
            ("1/(Z+X-sin(X))", "cant"),
            ("cos(X)+Z < 1", "cant"),
            ("Z*sin(X)", "0.00000000000000000000e0"),
            ("Z*sin(X) = 0", "cant"),
            // Zero, and proven to be.
            ("sin(X)*cos(X)*2-sin(2*X)", "0.e0"),
            ("asinh(X)-ln(X+√(X^2+1))", "0.e0"),
            ("atanh(X) = ln((1+X)/(1-X))/2", "true"),
            ("1/(cosh(X)^2-sinh(X)^2-1)", "no"),
        ] {
            let entry = entry.replace('Z', zero).replace('X', &alloc::format!("({x})"));
            let said = reply(&entry);
            asked += 1;
            if said != expected {
                println!("{entry} is {said}, not {expected}");
                wrong += 1;
            }
        }
    }
    assert_eq!(wrong, 0, "of {asked}");
}
