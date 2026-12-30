//! A long number is multiplied out up to some length, and known by its powers and factorials from there on. The lengths differ from step to
//! step, and none of these borders may be seen from outside: what is said about two numbers is the same on both sides of each and across it.
use super::tests::{answer, digits, shown};
use super::*;
use crate::reply::Written;
use alloc::format;
use alloc::string::ToString;
use std::println;

/// Looks at all entries before it complains.
#[derive(Default)]
struct Walk {
    asked: usize,
    wrong: usize,
}

impl Walk {
    fn shows(&mut self, entry: &str, expected: &str) {
        self.count(entry, digits(entry), expected.into());
    }

    fn holds(&mut self, statement: &str, expected: bool) {
        self.count(statement, answer(statement), if expected { Said::True } else { Said::False });
    }

    /// The same for no more than this.
    fn holds_for(&mut self, most: u64, statement: &str, expected: bool) {
        let said = eval(statement, Locale::En, 20, &mut Fuel::new(most)).said;
        self.count(statement, said, if expected { Said::True } else { Said::False });
    }

    fn count<T: PartialEq + core::fmt::Debug>(&mut self, entry: &str, said: T, expected: T) {
        self.asked += 1;
        if said != expected {
            println!("{entry} is {said:?}, not {expected:?}");
            self.wrong += 1;
        }
    }

    #[track_caller]
    fn end(self) {
        assert_eq!(self.wrong, 0, "of {}", self.asked);
    }

    /// What has to be said about one long whole number that is written in two ways.
    fn one_number(&mut self, x: &str, y: &str) {
        for (statement, expected) in [("X = Y", true), ("X < Y", false), ("X = Y+1", false), ("1/X ≥ 1/Y", true)] {
            self.holds(&statement.replace('X', x).replace('Y', y), expected);
        }
        for (entry, expected) in [("X-Y", "0.e0"), ("3*Y/X", "3.e0")] {
            self.shows(&entry.replace('X', x).replace('Y', y), expected);
        }
    }

    /// On which side of a round number a quotient of nearly the same numbers lies, with a small factor in front.
    fn sides(&mut self, x: &str, factor: u64) {
        for (statement, expected) in [
            ("C*X/(X+1) < C", true),
            ("C*X/(X-1) > C", true),
            ("C/(X+7) < C/X", true),
            ("X/(C*X+1) < 1/C", true),
            ("(C*X+C)/(X+1) = C", true),
        ] {
            self.holds(&statement.replace('X', x).replace('C', &factor.to_string()), expected);
        }
        self.shows(&format!("{factor}*{x}/({x}+1)"), &format!("{}.99999999999999999999e0", factor - 1));
    }
}

/// Beside about a million digits, and four million binary ones, for bases that have one to four of these for each time they are taken.
#[test]
fn nobody_sees_whether_a_long_power_is_multiplied_out() {
    let mut walk = Walk::default();
    for (base, exponents) in [
        (2_u64, &[3_321_928_u64, 4_194_305][..]),
        (3, &[2_095_903, 2_097_153]),
        (7, &[1_183_294]),
        (10, &[999_999, 2_097_153]),
        (12, &[926_635, 4_194_305]),
    ] {
        for &n in exponents {
            let x = format!("{base}^{n}");
            walk.one_number(&x, &format!("({}*{base}^{})", base * base, n - 2));
            walk.one_number(&x, &format!("({base}^{}*{base}^{})", n / 2, n - n / 2));
            walk.sides(&x, base);
        }
    }
    walk.end();
}

/// The side of the power of ten next to a small number shows in its first digits.
#[test]
fn a_number_just_below_a_power_of_ten_is_shown_below_it() {
    let mut walk = Walk::default();
    for n in [5_001, 999_999, 1_398_102, 2_097_153, 4_194_305, 387_420_489] {
        walk.shows(&format!("2/(10^{n}+7)"), &format!("1.99999999999999999999e-{n}"));
        walk.shows(&format!("-2/(10^{n}-7)"), &format!("−2.00000000000000000000e-{n}"));
        walk.shows(&format!("1/(2*(10^{n}+7))"), &format!("4.99999999999999999999e-{}", n + 1));
        walk.shows(&format!("1/(5*10^{n}+√2)"), &format!("1.99999999999999999999e-{}", n + 1));
    }
    // A long number in hand stands before one that is not.
    for (entry, expected) in [
        ("10^800000/(10^2097153+10)", "9.99999999999999999999e-1297154"),
        ("10^800000/(10^2097153-10)", "1.00000000000000000000e-1297153"),
        ("10^800000/(10^2097153+10)-10^(-1297153)", "−9.99999999999999999999e-3394306"),
    ] {
        walk.shows(entry, expected);
    }
    walk.holds("10^800000*10^2097153 = 10^2897153", true);
    walk.holds("10^800000*(10^2097153+10)-10^2897153 = 10^800001", true);
    walk.holds("10^800000/(10^2097153+10) < 10^(-1297153)", true);
    walk.end();
}

#[test]
fn factorials_that_are_one_number_are_seen_to_be() {
    let mut walk = Walk::default();
    for (x, y) in [
        ("300000!", "(300000*299999!)"),
        ("300002!", "(300002*300001*300000!)"),
        ("(10^12)!", "(10^12*(10^12-1)!)"),
        ("(9*300000!)", "(27*10^5*299999!)"),
        ("300000!^3", "(300000^3*299999!^3)"),
        ("300000!^(10^10)", "(300000^(10^10)*299999!^(10^10))"),
        ("(300002!*299999!)", "(300001*300002*300000!*299999!)"),
    ] {
        walk.one_number(x, y);
        walk.holds(&format!("{x} < {y}+1"), true);
        walk.holds(&format!("1/{x} = 1/{y}"), true);
    }
    for x in ["300000!", "(6*10^9)!", "(7*300000!)"] {
        walk.sides(x, 3);
    }
    // Nothing is taken for the same but what is.
    for (x, y, is_less) in [
        ("300000!", "300001*299999!", true),
        ("300000!", "299999*299999!", false),
        ("300002!", "300002*300002*300000!", true),
        ("(10^12)!", "(10^12+1)*(10^12-1)!", true),
        ("300000!", "300000*299999!+1", true),
        ("300000!", "300000*299999!-1", false),
        ("300000!^(10^10)", "299999!^(10^10)", false),
        ("300000!^(10^10)", "300001^(10^10)*299999!^(10^10)", true),
    ] {
        walk.holds(&format!("{x} = {y}"), false);
        walk.holds(&format!("{x} < {y}"), is_less);
        walk.holds(&format!("{x}-({y}) > 0"), !is_less);
    }
    walk.shows("300001!/300000!-299999!/299998!", "2.e0");
    walk.shows("(300001!-300000!)/299999!", "90000000000.e0");
    walk.end();
}

/// The last factorial that is multiplied out is that of 205022.
#[test]
fn nobody_sees_whether_a_factorial_is_multiplied_out() {
    let mut walk = Walk::default();
    let numbers = 205_020..=205_025_u64;
    for (a, b) in numbers.clone().flat_map(|a| numbers.clone().map(move |b| (a, b))) {
        let between = (a.min(b) + 1..=a.max(b)).map(u128::from).product::<u128>();
        walk.holds(&format!("{a}! < {b}!"), a < b);
        if a >= b {
            walk.shows(&format!("{a}!/{b}!"), &format!("{between}.e0"));
            walk.shows(&format!("{a}!-{between}*{b}!"), "0.e0");
        } else {
            walk.holds(&format!("{a}!/{b}! = 1/{between}"), true);
        }
    }
    walk.holds("205023! = 205023*205022!+1", false);
    walk.sides("205022!", 3);
    walk.sides("205023!", 205_022);
    walk.end();
}

/// A power of a number that is multiplied out can be too long for that itself. Then two numbers are known only by what one has more than the other.
#[test]
fn powers_of_long_numbers_are_divided_by_each_other() {
    let mut walk = Walk::default();
    for (statement, expected) in [
        ("205023!^2 = 205023^2*205022!^2", true),
        ("205024!^(10^10) = 205024^(10^10)*205023!^(10^10)", true),
        ("60017!^9 = 60017^9*60016!^9", true),
        ("60017!^9 > 60017^9*60016!^9", false),
        ("60017!^(10^19)/60016!^(10^19) < 60018^(10^19)", true),
        ("60017!*60018!/60016!^2 = 60017^2*60018", true),
        ("((7^300000+2)*2003)^40 = (7^300000+2)^40*2003^40", true),
        ("((7^300000+2)*2003)^40 < (7^300000+2)^40*2004^40", true),
        ("((7^300000+2)*(3^400000+4))^7/(3^400000+4)^7 = (7^300000+2)^7", true),
        ("((7^300000+2)*(3^400000+4))^7/(3^400000+4)^7 = (7^300000+3)^7", false),
    ] {
        walk.holds(statement, expected);
    }
    walk.end();
}

/// Of a base below zero the size counts, and whether the exponent is even.
#[test]
fn powers_of_what_is_below_zero_are_compared_by_their_size() {
    let mut walk = Walk::default();
    for (statement, expected) in [
        ("(1-e)^(-10^6)*2^(10^-3000) > (e-1)^(-10^6)", true),
        ("(2-e)^(10^9)*2^(10^-3000) > (e-2)^(10^9)", true),
        ("(2-e)^(10^9+1)*2^(10^-3000) < -(e-2)^(10^9+1)", true),
        ("(1-√2)^(10^9)*2^(10^-3000) < (√2-1)^(10^9)", false),
        ("(1-√2)^(10^9+1)*2^(10^-3000) > -(√2-1)^(10^9+1)", false),
        ("(3-2*√2)^(10^8)*2^(-10^-3000) < (1-√2)^(2*10^8)", true),
    ] {
        walk.holds(statement, expected);
    }
    walk.end();
}

/// A fraction to a power near 0 is near 1. No digit is needed to know the side, however far behind the mark it would show.
#[test]
fn a_power_of_a_fraction_is_on_its_side_of_one() {
    let mut walk = Walk::default();
    for (power, is_less) in [
        ("0.5^(10^-3000)", true),
        ("2^(10^-3000)", false),
        ("2^(-10^-3000)", true),
        ("3.6^(-10^(-1093))", true),
        ("(9999/10000)^(-10^-2000)", false),
        ("(10^-38)^(10^-2458)", true),
        ("(1/(10^-241)^(-10^-2854))", true),
        ("root(10^2000;1/7)", true),
        ("√(1-10^-3000)", true),
        ("0.5^(10^-3000000)", true),
        ("3.6^(10^-3000000)", false),
        // The base is next to 1 itself, or too long for its primes to be known.
        ("(1-10^-1100)^(10^-20)", true),
        ("(1-10^-1100)^(1/10000000)", true),
        ("root(10^2000;1+10^-1100)", false),
        ("(1+10^-1010)^(10^-1000)", false),
        ("(1+10^-30000)^(-10^-3000)", true),
        ("300000!^(10^-3000)", false),
    ] {
        for (statement, expected) in [
            ("P < 1", is_less),
            ("P > 1", !is_less),
            ("P = 1", false),
            ("3*P < 3", is_less),
            ("√2/P > √2", is_less),
            ("P/7 ≥ 1/7", !is_less),
        ] {
            walk.holds(&statement.replace('P', power), expected);
        }
        walk.shows(power, if is_less { "0.99999999999999999999e0" } else { "1.00000000000000000000e0" });
    }
    // The form is tried in vain first, and the digits after it need as much again.
    walk.holds("1+10^(-10000) > 2^(10^(-100000))", true);
    for (entry, expected) in [
        ("0.5^(10^-3000)-1", "−6.93147180559945309417e-3001"),
        ("1-0.5^(10^-3000)", "6.93147180559945309417e-3001"),
        ("2^(10^-3000)-1", "6.93147180559945309417e-3001"),
        ("3.6^(-10^(-1093))-1", "−1.28093384546206431760e-1093"),
        ("1-root(10^2000;1/7)", "1.94591014905531330510e-2000"),
        ("(10^-38)^(10^-2458)-1", "−8.74982335337737359926e-2457"),
        ("3*0.9999^(10^-5000)-3", "−3.00015001000075006000e-5004"),
        ("0.6^(10^-3000)-0.5^(10^-3000)", "1.82321556793954626211e-3001"),
        ("1-(1-10^-1100)^(10^-20)", "1.00000000000000000000e-1120"),
        ("(6/6)^(10^-3000)-1", "0.e0"),
        ("0.5^(10^-3000-1/10^3000)-1", "0.e0"),
        ("4^(10^-3000)-2^(2*10^-3000)", "0.e0"),
    ] {
        walk.shows(entry, expected);
    }
    for (statement, expected) in [
        ("1^(10^-3000) = 1", true),
        ("(3/2)^(10^-3000)*(2/3)^(10^-3000) = 1", true),
        ("(3/2)^(10^-3000)*(2/3)^(10^-3000) < 1", false),
        ("6^(10^-3000) = 2^(10^-3000)*3^(10^-3000)", true),
        ("6^(10^-3000) > 2^(10^-3000)*3^(10^-3000)", false),
        ("0.5^(10^-3000) < 0.6^(10^-3000)", true),
        ("(1-10^-1100)^(10^-20) < (1-10^-1101)^(10^-20)", true),
        ("(1-10^-1100)^(10^-20) < (1-10^-1100)^(10^-21)", true),
        ("(1-10^-1100)^(10^-20) = ((1-10^-1100)^(10^-21))^10", true),
        ("2^(10^-3000) > 3^(10^-3001)", true),
    ] {
        walk.holds(statement, expected);
    }
    walk.end();
}

/// `x ÷ (x + 2)` lies below 1 however long `x` is, and so does every power of it with a positive exponent and every product of such numbers. The
/// lengths are those from which on the power, one of its parts or the number itself is not written out any more.
#[test]
fn a_power_or_product_of_quotients_is_on_its_side_of_one() {
    let mut walk = Walk::default();
    for x in ["10^500001", "10^2097153", "3^3000000"] {
        let quotient = format!("(({x})/({x}+2))");
        walk.shows(&format!("{quotient}^2"), "0.99999999999999999999e0");
        walk.shows(&format!("{quotient}*{quotient}"), "0.99999999999999999999e0");
        walk.shows(&format!("{quotient}^(-3)"), "1.00000000000000000000e0");
    }
    for (statement, expected) in [
        ("(X/(X+2))^3 < 1", true),
        ("(X/(X+2))^3 = 1", false),
        ("(X/(X+2))^100 > 1", false),
        ("(X/(X+2))^(-2) > 1", true),
        ("√(X/(X+2)) < 1", true),
        ("(X/(X+2))^(2/3) < 1", true),
        ("(X/(X+2))^(10^-20) < 1", true),
        ("(X/(X-7))^2 < 1", false),
        ("(1-1/X)^2 < 1", true),
        ("(1+1/X)^(-2) < 1", true),
        ("X/(X+2)*(10*X/(10*X+3)) < 1", true),
        ("(X/(X+2))^2*(X/(X-7)) < 1", false),
    ] {
        walk.holds(&statement.replace('X', "10^3000000"), expected);
    }
    // Each of the two numbers in such a power is too long even for its logarithm, and no digit can be had.
    for (statement, expected) in [
        ("(1-1/10^30000)^(10^30) < 1", true),
        ("(1-1/10^30000)^(10^30) = 1", false),
        ("(1-1/10^30000)^(-10^30) < 1", false),
        ("(1+1/10^30000)^(-10^30) < 1", true),
        ("(1+3/7^30000)^(10^30) > 1", true),
        ("(1-1/10^500001)^(10^12) < 1", true),
        ("(1+1/10^500001)^(10^30) < 1", false),
    ] {
        walk.holds(statement, expected);
    }
    walk.holds("(10^500001/(10^500001+2))^100 < 1", true);
    walk.holds("(10^500001/(10^500001-7))^2 > 1", true);
    for (entry, expected) in [
        ("(10^333334/(10^333334+2))^3", "0.99999999999999999999e0"),
        ("(1-1/10^999999)^2", "0.99999999999999999999e0"),
        ("(3-1/10^600000)^2", "8.99999999999999999999e0"),
        ("(3+1/10^600000)^2", "9.00000000000000000000e0"),
        ("(10^2097152/(10^2097152+2))^2", "0.99999999999999999999e0"),
        ("(205022!/(205022!+1))^3", "0.99999999999999999999e0"),
        ("(205023!/(205023!+1))^3", "0.99999999999999999999e0"),
        ("(10^3000000/(10^3000000+2))^2-1", "−3.99999999999999999999e-3000000"),
        ("(10^2097153/(10^2097153+2))^3-1", "−5.99999999999999999999e-2097153"),
        ("(10^5000000/(10^5000000+2))^2-1", "−3.99999999999999999999e-5000000"),
    ] {
        walk.shows(entry, expected);
    }
    walk.end();
}

/// A quotient with a sum below the line stays one: as another sum it would lie on the same side of 1, but its powers and what cancels against it
/// would be much harder to find. Two million units are what the page has for an entry without its worker.
#[test]
fn a_quotient_with_a_sum_below_the_line_stays_a_quotient() {
    let mut walk = Walk::default();
    for (statement, expected) in [
        ("(1/(9^9^9+1))^17*(9^9^9+1)^17 = 1", true),
        ("(1/(205023!+1))^17*(205023!+1)^17 = 1", true),
        ("1/(1/(205023!+1)) = 205023!+1", true),
        ("√(1/(205023!+1))*√(205023!+1) = 1", true),
        ("(1/(9^9^9^9+1))^2 > 0", true),
    ] {
        walk.holds_for(3_000_000, statement, expected);
    }
    for (statement, expected) in [
        ("1/(X+1)-1/(X+2) = 1/((X+1)*(X+2))", true),
        ("1/(X+1)*(1/(X+2)) = 1/((X)^2+3*X+2)", true),
        ("1/(X+1)*(1/(X+2)) = 1/((X)^2+3*X+1)", false),
        ("(300000!/(300000!+2))^100 = ((300000!+2)/300000!)^(-100)", true),
    ] {
        walk.holds_for(150_000_000, &statement.replace('X', "10^3000000"), expected);
    }
    let spellings = "1/((10007*10009)^(10^9)+1) = 1/(10007^(10^9)*10009^(10^9)+1)";
    walk.holds_for(50_000_000, spellings, true);
    for (statement, expected) in [
        ("(X/(X+2))^(5/2) = ((X+2)/X)^(-5/2)", true),
        ("(3*X/(X+2))^(5/2) = ((X+2)/(3*X))^(-5/2)", true),
        ("(X/(X+2))^(5/2) = ((X+3)/X)^(-5/2)", false),
        ("(X/(X+2))^20*((X+2)/X)^20 = 1", true),
        ("(X/(X+2))^20 > (X/(X+1))^20", false),
    ] {
        walk.holds_for(1_000_000_000, &statement.replace('X', "10^3000000"), expected);
    }
    // Some powers are short enough to be written out for their sign, and the others do not cost more.
    for times in [5, 30] {
        walk.holds_for(800_000_000, &format!("(1-1/10^999999)^{times} < 1"), true);
    }
    // Of these not even the logarithm of the logarithm is short, or there is no digit of it.
    for x in ["7^10^11", "7^10^12", "10^10^20", "9^9^9^9", "3^3^3^3^3", "(10^12)!", "(2^70)!"] {
        for (statement, expected) in [
            ("(X/(X+2))^2 < 1", true),
            ("(X/(X+2))^2 = 1", false),
            ("(X/(X+2))^(-3) > 1", true),
            ("(X/(X-2))^17 < 1", false),
            ("(X/(X-2))^(-17) < 1", true),
            ("(X/(X-2))^(-3) > 1", false),
            ("(1-1/X)^17 < 1", true),
            ("X-3*√2-127 > 0", true),
            ("√(X/(X+2)) < 1", true),
            ("(X/(X+2))^π < 1", true),
            ("(X/(X-2))^√2 > 1", true),
            ("X/(X+2)*(X/(X+3)) < 1", true),
        ] {
            walk.holds_for(50_000_000, &statement.replace('X', x), expected);
        }
    }
    // A power of these still has a size.
    for x in ["9^9^9", "7^10^11", "7^10^12"] {
        walk.shows(&format!("({x}/({x}+2))^2"), "0.99999999999999999999e0");
        walk.shows(&format!("({x}/({x}-2))^2"), "1.00000000000000000000e0");
    }
    walk.end();
}

/// Of a number that is longer than the sum below the line, the whole part cancels first: nobody sees in a value that it is made of the same numbers.
#[test]
fn a_number_is_divided_by_a_shorter_sum_with_a_rest() {
    let mut walk = Walk::default();
    for (statement, expected) in [
        ("(X^3+1)/(X+1) = X^2-X+1", true),
        ("(X^3+2)/(X+1) = X^2-X+1", false),
        ("X^2/(X+1) = X-1+1/(X+1)", true),
        ("X^2/(X+1) > X-1", true),
        ("X^2/(X+1) < X", true),
        ("X^2/(X+1)-X < -1", false),
    ] {
        walk.holds_for(400_000_000, &statement.replace('X', "(10^3000000)"), expected);
    }
    for x in ["9^9^9^9", "(10^12)!"] {
        for (statement, expected) in [("(X^3+1)/(X+1) = X^2-X+1", true), ("(X^3+2)/(X+1) = X^2-X+1", false)] {
            walk.holds_for(20_000_000, &statement.replace('X', &format!("({x})")), expected);
        }
    }
    walk.end();
}

/// The largest of several terms decides only when it is larger than all others together. The truth is from the terms divided by the largest power.
#[test]
fn a_sum_of_towers_has_the_sign_of_a_term_that_outweighs_the_others() {
    let mut walk = Walk::default();
    for x in ["(9^9^9)", "(7^10^12)"] {
        for (entry, truth) in [("√5*e^(X+9)-e^X-√2*e^(X-1) > 0", true), ("√5*e^(-X)-e^(9-X)-√2*e^(-X-1) > 0", false)]
        {
            walk.holds_for(2_000_000_000, &entry.replace('X', x), truth);
        }
        for entry in ["17*√3*10^(2*X-1)-3*10^(2*X)+100*√7+3*√5*10^(2*X-1) > 0", "√5*e^X-e^X-√2*e^(X-1) > 0"] {
            // These are closer to each other than the rule looks, and the largest one does not decide.
            let said = eval(&entry.replace('X', x), Locale::En, 20, &mut Fuel::new(2_000_000_000)).said;
            walk.count(entry, said == Said::False, false);
        }
    }
    walk.end();
}

/// What is left of a quotient beside 1 has a sign and digits, also next to a number of which nobody can see a digit.
#[test]
fn a_number_without_a_digit_does_not_hide_the_others() {
    let mut walk = Walk::default();
    walk.shows("1/(1+3^(-10^7))-1+e^(-10^20)", "−2.83663446744626865430e-4771213");
    for (statement, expected) in [
        ("1/(1+3^(-10^7))-1+e^(-10^20) < 0", true),
        ("9^9^9/(9^9^9+2)-1+e^(-10^20) > 0", false),
        ("(300000!/(300000!+2))^2-1/(1+e^(10^20)) = 1", false),
        ("1/(1-10^(-3000000))-e^(-10^20) < 1", false),
        // Here the number without a digit is all there is.
        ("9^9^9/(9^9^9+2)-1+2/(9^9^9+2)-e^(-10^20) < 0", true),
    ] {
        walk.holds_for(2_000_000_000, statement, expected);
    }
    walk.end();
}

/// Two powers of e are compared by their exponents before anybody asks for a thousand of their digits.
#[test]
fn powers_of_e_beside_each_other_cost_little() {
    let mut walk = Walk::default();
    for (statement, truth) in [
        ("e^√2 ÷ e^(√2+10^(-2000)) < 1", true),
        ("e^π - e^(π+10^(-5000)) > 0", false),
        ("e^(√3+10^(-5000)) > e^√3", true),
    ] {
        walk.holds_for(1_000_000, statement, truth);
    }
    walk.end();
}

/// (1 + 1 ÷ N)^N is below e and (1 + 1 ÷ N)^(N + 1) above it, by about e ÷ 2N: the logarithms are as close to each other as numbers of that
/// length can be.
#[test]
fn powers_that_come_as_close_as_their_length_allows_are_told_apart() {
    let mut walk = Walk::default();
    for (statement, truth) in [
        ("(1+10^(-900))^(10^900) < e", true),
        ("(1+10^(-1100))^(10^1100) < e", true),
        ("(1+10^(-1100))^(10^1100+1) > e", true),
        ("(1+10^(-3000))^(10^3000) > e", false),
    ] {
        walk.holds_for(1_000_000_000, statement, truth);
    }
    walk.end();
}

/// `X` is a long number, and what is asked is made of quotients next to 1. There may be no answer, but never one from the wrong side.
struct BesideOne {
    walk: Walk,
    answers: usize,
}

impl BesideOne {
    /// `size` is the whole number that the entry is next to, `is_less` whether it is nearer to zero than that.
    fn shows(&mut self, entry: &str, size: i64, is_less: bool) {
        let said = answer(entry);
        let (int, digit) = if is_less { (size.abs() - 1, "9") } else { (size.abs(), "0") };
        let (negative, int, frac) = (size < 0, int.to_string(), digit.repeat(20));
        let truth = Written { negative, int, frac, more: true, ..Written::default() };
        self.count(entry, said, Said::Number(truth));
    }

    fn count(&mut self, entry: &str, said: Said, truth: Said) {
        if matches!(said, Said::Much | Said::Cant) {
            self.walk.asked += 1;
        } else {
            self.walk.count(entry, said, truth);
            self.answers += 1;
        }
    }

    fn side(&mut self, entry: &str, is_less: bool) {
        for (sign, truth) in [("<", is_less), (">", !is_less), ("=", false)] {
            let statement = format!("{entry} {sign} 1");
            self.count(&statement, answer(&statement), if truth { Said::True } else { Said::False });
        }
    }

    fn all(&mut self, x: &str, n: u32) {
        let (less, more, other) =
            (format!("(({x}-1)/({x}+8))"), format!("(({x}+8)/({x}-1))"), format!("(({x}+1)/({x}+5))"));
        for (quotient, is_less) in [(&less, true), (&more, false)] {
            self.side(&format!("{quotient}^{n}"), is_less);
            self.shows(&format!("{quotient}^{n}"), 1, is_less);
            self.shows(&format!("{quotient}^(-{n})"), 1, !is_less);
            self.shows(&format!("1/{quotient}^{n}"), 1, !is_less);
            self.shows(&format!("-3*{quotient}^{n}"), -3, is_less);
            self.shows(&format!("√({quotient}^{n})"), 1, is_less);
            self.shows(&format!("{quotient}^(1/{n})"), 1, is_less);
        }
        self.shows(&format!("(-{less})^{n}"), if n.is_multiple_of(2) { 1 } else { -1 }, true);
        self.shows(&format!("{less}^{n}*{other}^{n}"), 1, true);
        // 9n is more than 4n + 4 from here on.
        self.shows(&format!("{less}^{n}/{other}^({n}+1)"), 1, true);
        self.shows(&format!("{more}^{n}*{other}^{n}"), 1, false);
    }

    #[track_caller]
    fn end(self, least: usize) {
        assert!(self.answers >= least, "only {} of {} have an answer", self.answers, self.walk.asked);
        self.walk.end();
    }
}

/// The numbers are held in one way or another by their lengths: 2^21, 2^22, 2^24 and 2^25 binary digits, and a million decimal ones.
#[test]
fn a_number_without_a_function_is_never_shown_on_the_wrong_side() {
    let mut beside = BesideOne { walk: Walk::default(), answers: 0 };
    for x in ["2^16777215", "2^16777217", "(10^7)!", "9^9^9"] {
        for n in [2, 32, 63, 64] {
            beside.all(x, n);
        }
    }
    beside.end(1);
}

#[test]
fn every_power_of_a_quotient_is_on_its_side_of_one() {
    let mut beside = BesideOne { walk: Walk::default(), answers: 0 };
    for x in ["10^5000000", "9^9^9"] {
        for n in (2..30).step_by(9).chain(30..=66).chain([100, 200]) {
            beside.shows(&format!("(({x}-1)/({x}+8))^{n}"), 1, true);
            beside.shows(&format!("(({x}+8)/({x}-1))^{n}"), 1, false);
        }
    }
    let asked = beside.walk.asked;
    beside.end(asked);
}

/// What is added here to a round number is above zero and too small for any digit, so each entry says on which side it lies.
#[test]
fn a_tiny_power_of_any_number_is_on_its_side() {
    let mut beside = BesideOne { walk: Walk::default(), answers: 0 };
    let numbers = ["π", "√π", "(π+e)", "(√2+√3)", "√(2+√3)", "√(1+e)*π", "ln(1+√2)*π", "cos(π/7)*π", "sin(1)"];
    for n in 2..=130 {
        // The dearer ones have their turn at the ends of the ranges.
        for number in &numbers[..if [2, 31, 32, 33, 63, 64, 65, 130].contains(&n) { numbers.len() } else { 5 }] {
            let tiny = format!("(10^{}*{number})^(-{n})", 1200 / n + 1);
            beside.shows(&format!("√(1/(1+{tiny}))"), 1, true);
            beside.shows(&format!("∛((1+{tiny})/(1-{tiny}))"), 1, false);
            beside.shows(&format!("√(36/(4+{tiny}))"), 3, true);
        }
        beside.side(&format!("√(1+(10^{}*π)^(-{n}))", 1200 / n + 1), false);
    }
    for (entry, is_less) in [
        ("√(1/(1+(10^32*π)^(-32)))", true),
        ("√(1/(1+(10^60*π)^(-31)))", true),
        ("√(1+(10^60*π)^(-59))", false),
        ("√((1-(10^300*(π+e)+7)^(-50))/(1+(10^300*(π+e)+7)^(-50)))", true),
    ] {
        beside.shows(entry, 1, is_less);
        beside.side(entry, is_less);
    }
    beside.shows("∛(1/(1+(10^60*π)^(-59)))", 1, true);
    let asked = beside.walk.asked;
    beside.end(asked);
}

/// Two numbers that nobody can tell apart are not compared by the logarithms of their logarithms, and so on, and `cos x` is not compared with 1 by
/// the sign of `ln cos x`, which is asked of `cos x − 1`.
#[test]
fn the_search_for_a_side_does_not_go_round_in_circles() {
    let mut walk = Walk::default();
    for statement in [
        "ln(π+cos(10^-3000)) < ln(π+1)",
        "√ln(2+cos(10^-3000)) < √ln(3)",
        "cos(1/(9^9^9+1)) < 1",
        "cos(1/(9^9^9+1)) < cos(1/(9^9^9+2))",
        "cos(1/(9^9^9+1))*√2 < √2",
        "√(cos(1/(9^9^9+1))+3)*cos(1/(9^9^9+2)) < 2",
        "sin(cos(1/(9^9^9+1))*π/2) < 1",
        "ln(1+cos(1/(9^9^9+1)))*cos(1/(9^9^9+2)) < ln(2)",
    ] {
        walk.holds_for(20_000_000, statement, true);
    }
    // Whether the angle is 1 without the cosine is not known, and the search ends all the same.
    for statement in [
        "asin(sin(1)*cos(10^-3000)) < 1",
        "ln(π+2*atan(√2)+atan(2*√2)) < ln(2*π)",
        "√ln(π+2*atan(√2)+atan(2*√2)) < √ln(2*π)",
    ] {
        let said = eval(statement, Locale::En, 20, &mut Fuel::new(200_000_000)).said;
        walk.count(statement, said, Said::Cant);
    }
    walk.end();
}

/// A power of a quotient is multiplied out above the line. Where that has fewer terms than the power is high, nobody needs the divisor's power.
#[test]
fn a_power_of_a_quotient_with_pi_costs_little() {
    let mut walk = Walk::default();
    for (entry, expected) in [
        ("(10^1500/(10^1500+π))^62", "0.99999999999999999999e0"),
        ("(10^1500/(10^1500+π+√2))^40", "0.99999999999999999999e0"),
        ("((10^5000-3+√5)/(10^5000+π+√2))^(-40)", "1.00000000000000000000e0"),
        ("(10^1500/(10^1500+√2+√3+√5+√7))^40", "0.99999999999999999999e0"),
    ] {
        let said = eval(entry, Locale::En, 20, &mut Fuel::new(20_000_000)).said;
        walk.count(entry, shown(said), expected.into());
    }
    let (x, y) = ("(1+e)^(-63)", "(10^60*π)^(-58)");
    let square = format!("((3+({x}+{y}))+3)^2 = 36+12*({x}+{y})+({x}+{y})^2");
    walk.holds_for(200_000_000, &square, true);
}

/// A long number is written out up to a length that is measured by its base, and one over it is asked for by its own length. Between the two a root
/// in a denominator must not be lost. The digits are from logarithms with 80 digits.
#[test]
fn a_root_in_a_denominator_is_found_at_every_length() {
    let mut walk = Walk::default();
    for (base, first, last) in [
        (3_u64, 2646310_u64, 4194306_u64),
        (5_u64, 1806387_u64, 2097154_u64),
        (7_u64, 1494040_u64, 2097154_u64),
        (10_u64, 1262610_u64, 2097154_u64),
        (11_u64, 1212424_u64, 1398103_u64),
    ] {
        for n in [first, first + 1, first + 2, first.midpoint(last), last - 2, last - 1, last] {
            walk.holds_for(1_000_000_000, &format!("1/√({base}^{n}+1) > 0"), true);
        }
    }
    for statement in
        ["1/√((10^900000+1)*(10^900000+3)) > 0", "1/root(3; 10^2000000+1)^2 < 10^(-1333333)", "1/√(400000!+1) > 0"]
    {
        walk.holds_for(2_000_000_000, statement, true);
    }
    for (entry, expected) in [
        ("1/√(3^3789381+10^(-7))", "7.78636172289037599179e-903998"),
        ("1/root(3; 7^2000000+7^1999999+1)", "1.93787836033312756134e-563399"),
        ("sin(1/√(6^1700000+5))", "2.73636421903288797346e-661429"),
        ("1/√((3^1800000+1)*(3^1900000+2))", "4.77274932061067307522e-882675"),
    ] {
        walk.shows(entry, expected);
    }
    walk.end();
}

/// A product of sums is also looked at as a power of a sum. The parts of such a root can be too long to be written out where the product is not:
/// then it is no power, and it is still a product. The digits are from logarithms with 80 digits.
#[test]
fn a_product_of_sums_is_kept_where_its_root_cannot_be_written() {
    let mut walk = Walk::default();
    for (base, first, last) in [
        (3_u64, 4266817_u64, 6267959_u64),
        (7_u64, 2097895_u64, 2966465_u64),
        (9_u64, 2097154_u64, 3035249_u64),
        (10_u64, 4194305_u64, 6291457_u64),
    ] {
        for n in [first - 1, first, first + 1, first.midpoint(last), last - 1, last, last + 1] {
            for product in ["(X+√2)*(X+√3)", "(X+√2)*(X+π)", "(X-5)*(X-√2)*(X+√3)"] {
                let x = format!("{base}^{n}");
                walk.holds_for(1_000_000_000, &format!("1/({product}) > 0").replace('X', &x), true);
            }
        }
    }
    for (entry, expected) in [
        ("1/((9^2646311+√2)*(9^2646311+√3))", "1.26242684628561135233e-5050445"),
        ("4/((9^3427774+√2)*(π-9^3427774))", "−1.88346800258442403616e-6541855"),
        ("1/((7^2500000+√2)*(7^2500000-7)*(7^2500000+√3))", "5.01063853139506511858e-6338236"),
        ("1/((3^5000000+√2)*(3^5000000*√2-1))", "2.00580346767874745613e-4771213"),
    ] {
        walk.shows(entry, expected);
    }
    walk.end();
}

/// The digits of a long number can be had for longer than those of a function of it, and there it has to be known as large by other means.
#[test]
fn a_function_with_an_end_is_short_of_it_for_every_large_number() {
    let mut walk = Walk::default();
    let ends = [("tanh(X)", "0.99999999999999999999e0"), ("atan(X)", "1.57079632679489661923e0")];
    for x in [
        "10^477511832731",
        "10^477511832732",
        "3^10^12",
        "10^10^13+1",
        "10^347063955532709820",
        "10^347063955532709821",
        "exp(27)^(10^11)",
        "exp(10^13)",
        "√5*10^(10^14)",
        "10^10^14/√5",
    ] {
        for (function, end) in ends {
            walk.shows(&function.replace('X', x), end);
            walk.shows(&function.replace('X', &format!("-({x})")), &format!("−{end}"));
        }
        walk.holds(&format!("tanh({x}) < 1"), true);
    }
    walk.shows("1/tanh(10^10^12)", "1.00000000000000000000e0");
    // Such a quotient is made of giants and no giant itself.
    walk.shows("tanh(e^(10^13)/e^(10^13+1))", "0.35213549054658698153e0");
    walk.end();
}

/// However large the number is, a function of it is equal to itself, as long as one digit of it can be had.
#[test]
fn a_function_of_a_giant_is_equal_to_itself() {
    let mut walk = Walk::default();
    for x in ["2^(2^40)+1", "10^10^12", "3^3^27", "10^10^17", "e^(10^12)", "π*10^10^12", "-(π*10^10^12)"] {
        for f in ["tanh", "atan"] {
            walk.holds(&format!("{f}({x}) = {f}({x})"), true);
            walk.holds(&format!("{f}({x})+{f}(-({x})) < 0"), false);
            walk.shows(&format!("{f}({x})-{f}({x})"), "0.e0");
        }
    }
    for (statement, expected) in [
        ("tanh(10^10^12)*tanh(10^10^13) < 1", true),
        ("tanh(10^100) < tanh(10^100*10^330985980541)", true),
        ("2*atan(10^10^12) = atan(10^10^12)+atan(10^10^12)", true),
        ("sin(atan(10^10^12)) < 1", true),
        ("tanh(10^10^12)^2+1/cosh(10^10^12)^2 = 1", true),
        ("atan(π*10^10^12)+atan(1/(π*10^10^12)) > π/2", false),
        ("tanh(-(π*10^10^12))*tanh(2^(2^39)) = -1", false),
        ("1/tanh(exp(2^39))+1/tanh(10^330985980542) <= 2", false),
    ] {
        walk.holds(statement, expected);
    }
    walk.shows("sin(atan(10^10^12))", "0.99999999999999999999e0");
    walk.end();
}

/// A coefficient that has a prime in common with the power makes it a little shorter, and the term stays beside the others all the same.
#[test]
fn a_power_of_a_sum_costs_little_at_every_length() {
    let mut walk = Walk::default();
    for n in [999_999, 1_000_000, 1_000_001, 1_000_021, 1_000_022] {
        for k in [2, 3, 4, 5, 10, 16] {
            walk.holds_for(1_000_000_000, &format!("(1-3/10^{n})^{k} < 1"), true);
            walk.holds_for(1_000_000_000, &format!("(1/3+1/10^{n})^{k} > (1/3)^{k}"), true);
        }
        let known = eval(&format!("(1-3/10^{n})^5"), Locale::En, 20, &mut Fuel::new(1_000_000_000)).said;
        walk.count("^5", matches!(known, Said::Number(w) if w.frac == "9".repeat(20) && w.int == "0"), true);
    }
    // The same sum written out, with long numbers in hand on both sides, and powers whose terms are of all lengths.
    for (statement, expected) in [
        ("1-15/10^1000000+90/10^2000000-270/10^3000000+405/10^4000000-243/10^5000000 = (1-3/10^1000000)^5", true),
        ("1-15/10^1000000+90/10^2000000-270/10^3000000+405/10^4000000-242/10^5000000 = (1-3/10^1000000)^5", false),
        ("(1-3*10^500000/10^1000000)^5 < 1", true),
        ("(1/7-3*10^500000/10^1000000)^16 < (1/7)^16", true),
        ("(10^1000000-3)^5/10^5000000 < 1", true),
        ("(3^1000000-3/10^1000000)^5 < 3^5000000", true),
        ("(1/3^1000000+3/10^1000000)^5 > 1/3^5000000", true),
        ("3^2000000/7^1000000 = (3/7)^1000000*3^1000000", true),
        ("(3^2000000+1)/7^1000000 = (3/7)^1000000*3^1000000", false),
    ] {
        walk.holds_for(1_000_000_000, statement, expected);
    }
    // A small fraction is its own remainder.
    for n in [1_000_000, 1_000_021, 1_000_022, 10_000_000] {
        walk.shows(&format!("(7/10^{n}*20) mod 7"), &format!("1.4e-{}", n - 2));
        walk.shows(&format!("(-7/10^{n}*20) mod 7"), "6.99999999999999999999e0");
    }
    walk.end();
}

/// Of these the sign is known, but the first digit is too far down to be found. The search for it has a price of its own, and then they are zeros
/// like any number of which nothing is seen.
#[test]
fn a_first_digit_that_is_too_far_down_is_given_up() {
    let mut walk = Walk::default();
    for entry in ["√(7^10^12/(7^10^12+2))-1", "7^10^12/(7^10^12+2)-1"] {
        let said = eval(entry, Locale::En, 20, &mut Fuel::new(3_000_000_000)).said;
        let zeros = Written { int: "0".into(), frac: "0".repeat(20), more: true, ..Written::default() };
        walk.count(entry, said, Said::Number(zeros));
    }
    walk.shows("2-√(4-1/9^9^9)", "5.83941915216791092291e-369693101");
    // This one has a first digit, but whether it is above or below 2.5 is not proven.
    walk.count("2-√(4-10^(-2100000))", answer("2-√(4-10^(-2100000))"), Said::Much);
    walk.end();
}

/// Whether the arguments are one number is asked inside a search for a zero, and what is asked there must leave it enough to spend.
#[test]
fn functions_of_one_number_in_two_spellings_are_one_number() {
    let mut walk = Walk::default();
    for statement in [
        "cosh(tanh(cot(3*π/10)+√(√3+√2)/√(√3-√2))) = cosh(tanh(1/tan(3*π/10)+(√2+√3)))",
        "tanh(tanh(2*sin(π/4)*√(5-2*√5)+√7)) = tanh(tanh((tan(3*π/8)-1)*1/tan(3*π/10)+√7))",
    ] {
        walk.holds_for(100_000_000, statement, true);
    }
    // Here the search for a zero finds none, and the logarithms that show the difference need as much again.
    let x = "√7-sin(ln(7)+root(3;sin(3)+2))";
    walk.holds_for(1_000_000_000, &format!("exp(tanh(√(exp(16*ln({x}))))) = exp(tanh(({x})^8+10^-1992))"), false);
    walk.end();
}

/// `ln x` is above zero where `x` is above 1, however close to it.
#[test]
fn the_logarithm_of_a_quotient_beside_one_has_a_sign() {
    let mut walk = Walk::default();
    for (statement, expected) in [
        ("ln(((7^300000+2)^5+3)/((7^300000+2)^5+1)) > 0", true),
        ("ln((10^500001+3)/(10^500001+1)) > 0", true),
        ("ln((10^1100+1)/(10^1100+3)) < 0", true),
        ("ln(9^9^9/(9^9^9+1)) < 0", true),
        ("ln(9^9^9/(9^9^9-1)) = 0", false),
        ("ln(10^1100+3) < ln(10^1100+1)", false),
        ("2*ln(10^1100+1) < ln(10^2200+1)", false),
        ("ln(10^1100+1) = ln(10^1100+1)", true),
    ] {
        walk.holds(statement, expected);
    }
    walk.end();
}

/// What one power says about the logarithm holds only if all the others agree.
#[test]
fn a_logarithm_of_products_is_read_off_only_where_every_power_agrees() {
    let mut walk = Walk::default();
    for (statement, expected) in [
        ("log(300000!; 300000!*7) = 1", false),
        ("log(7^10^12; 7^10^12*300000!) = 1", false),
        ("log(6^3000000; 2^3000000*3^5000000) = 1", false),
        ("log(300000!*7^10^12; 7^(2*10^12)*300000!^2) = 2", true),
    ] {
        walk.holds(statement, expected);
    }
    walk.shows("log(6^3000000; 2^3000000*3^5000000)", "1.40876479517697227541e0");
    walk.end();
}

/// Each of them alone would be soon written out, all together over one line would not.
#[test]
fn the_lengths_of_all_terms_count_together() {
    let entry = "1/2^6000000+1/3^3785578+1/5^2584059+1/7^2137243";
    let said = eval(entry, Locale::En, 20, &mut Fuel::new(20_000_000)).said;
    let Said::Number(said) = said else { panic!("{said:?}") };
    assert_eq!((said.int.as_str(), said.frac.as_str(), said.e), ("6", "15267069949710355685", -1806180));
}

/// Two products are one number as soon as their quotient is 1, also where the quotient cannot be seen before the factors are gathered: a long
/// factor in hand beside a factorial that is not, or what is left of two factorials beside the powers of its primes.
#[test]
fn products_that_are_one_number_are_seen_to_be() {
    let mut walk = Walk::default();
    for (statement, expected) in [
        ("(100*300000*299999!)^150000 = (100*300000!)^150000", true),
        ("(12*300000*299999!)^182000 = (12*300000!)^182000", true),
        ("205023*205022!*9^(9^9) = 205023!*9^(9^9)", true),
        ("205023*205022!*100!^(10^9) = 205023!*100!^(10^9)", true),
        ("205023*205022!*100!^(10^9) < 205023!*100!^(10^9)+1", true),
        ("(100*300001*299999!)^150000 > (100*300000!)^150000", true),
        // These numbers are further apart than any two whose factorials are always divided, but the quotient is in hand.
        ("(10^6)!/940000!*(940000!/930000!)*930000! = (10^6)!", true),
    ] {
        walk.holds(statement, expected);
    }
    walk.shows("(100*300000*299999!)^150000-(100*300000!)^150000", "0.e0");
    // A factorial in hand is divided by one that is not, whatever their exponents are: the digits are those of 205023^(10^9) ⋯ 205030^(10^9).
    let Said::Huge(long) = answer("205030!^(10^9)/205022!^(10^9)") else { panic!("not a long number") };
    assert_eq!((long.count.as_deref(), long.first.as_deref()), (Some("42494479984"), Some("17881432195547869434")));
    walk.end();
}

/// One giant in two spellings, above and below the line of a quotient with something added to it: the giants cancel all the same.
#[test]
fn spellings_do_not_matter_inside_a_sum() {
    let mut walk = Walk::default();
    for (x, y) in [
        ("60017!^9", "(60017^9*60016!^9)"),
        ("((7^300000+2)*2003)^5", "(2003^5*(7^300000+2)^5)"),
        ("(3*3^4194304)", "3^4194305"),
        ("(10007*10009)^(10^9)", "10007^(10^9)*10009^(10^9)"),
    ] {
        for (statement, expected) in [("X/(Y+5) < 1", true), ("X/(Y-5) > 1", true), ("X/(Y+5) = 1", false)] {
            walk.holds(&statement.replace('X', x).replace('Y', y), expected);
        }
        walk.shows(&format!("{x}/({y}+1)"), "0.99999999999999999999e0");
    }
    walk.holds("(205023*205022!)^2/(205023!^2+5) < 1", true);
    // The largest term is not always the first one.
    walk.holds("(7^2000000+(10007*10009)^(10^9))/(10007^(10^9)*10009^(10^9)+5) > 1", true);
    walk.holds("(7^2000000+(10007*10009)^(10^9))/(7^2000001+10007^(10^9)*10009^(10^9)) < 1", true);
    walk.holds("(-(10^1000001)+(10007*10009)^(10^9))/(10007^(10^9)*10009^(10^9)+5) < 1", true);
    // What is left over is known to its first digit.
    for (entry, expected) in [
        ("1-9*3^4194304/(3^4194306+1)", "2.87476131167658730516e-2001193"),
        ("(9^9^9+8^8^8)/(9^9^9-8^8^8)", "1.00000000000000000000e0"),
        ("7-3*9^3481177/(9^3481177-1)", "3.99999999999999999999e0"),
        ("10^2000000/(10^3000000+7)*10^1000000", "0.99999999999999999999e0"),
    ] {
        walk.shows(entry, expected);
    }
    walk.end();
}

/// What is not a multiple of the number below the line is not divided by it for long.
#[test]
fn a_quotient_of_giants_times_a_number_with_pi_costs_little() {
    let mut walk = Walk::default();
    for (entry, expected) in [
        ("3/(12^1009420-6^(9^9))*(1+π)", "−1.42789404580203967673e-301471737"),
        ("(10^999996-π)/(2*10^999996+12^9^9)", "8.64171365859381961029e-417096931"),
        ("exp((12^2309955-π)/(12^2309955/12+1))", "162754.79141900392080800520e0"),
        ("60^593638/(215464!-60^593638)*(1+π)", "3.51949300382496320395e0"),
    ] {
        let said = eval(entry, Locale::En, 20, &mut Fuel::new(5_000_000_000)).said;
        walk.count(entry, shown(said), expected.into());
    }
    walk.end();
}
