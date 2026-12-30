use super::*;
use crate::clock::worked;
use std::{format, println};

const BUDGET: u64 = 20_000_000_000;

pub(super) fn answer(entry: &str) -> Said {
    eval(entry, Locale::En, 20, &mut Fuel::new(BUDGET)).said
}

/// `int.frac` and `…` if there is more, or the kind of reply.
fn text(entry: &str) -> String {
    match answer(entry) {
        Said::Number(w) => {
            format!("{}{}.{}{}", if w.negative { "−" } else { "" }, w.int, w.frac, if w.more { "…" } else { "" })
        }
        said => format!("{said:?}"),
    }
}

#[test]
fn whole_replies() {
    let mut wrong = 0;
    for line in include_str!("../../tests/replies.tsv").lines().filter(|line| !line.starts_with('#')) {
        let [locale, digits, entry, expected] = line.split('\t').collect::<Vec<_>>()[..] else { panic!("{line}") };
        let locale = if locale == "hu" { Locale::Hu } else { Locale::En };
        let start = worked();
        let reply = eval(entry, locale, digits.parse().unwrap(), &mut Fuel::new(BUDGET)).json();
        if reply != expected {
            println!("{entry}\n  expected {expected}\n  but got  {reply}");
            wrong += 1;
        }
        let took = worked() - start;
        assert!(took.as_secs() < 10, "{entry} took {took:?}");
    }
    assert_eq!(wrong, 0);
}

#[test]
fn a_small_budget_ends_at_once_and_leaves_no_trace() {
    let mut calculator = Calculator::default();
    for entry in ["99999!", "sin(1)^0.5", "9^9^9^9", "2^3000000", "√2^√3", "(10^9)!"] {
        for budget in [0, 10, 1000, 100_000, 1_000_000] {
            let start = worked();
            let reply = calculator.eval(entry, Locale::En, 100_000, &mut Fuel::new(budget));
            let took = worked() - start;
            assert!(took.as_millis() < 1500, "{entry} with {budget} took {took:?}");
            assert!(budget > 0 || reply.said == Said::Over, "{entry}: {reply:?}");
        }
    }
    let over = calculator.eval("99999!", Locale::En, 10, &mut Fuel::new(1_000_000));
    assert_eq!((over.entry.as_str(), over.said), ("99999!", Said::Over));
    let next = calculator.eval("1+1", Locale::En, 10, &mut Fuel::new(1_000_000));
    assert!(matches!(next.said, Said::Number(w) if w.int == "2"));
}

#[test]
fn more_digits_of_the_same_entry_go_on_from_the_last_ones() {
    let mut calculator = Calculator::default();
    for entry in ["1/7", "√2", "1/9^9^9", "e^(-100)"] {
        for digits in [20, 1000, 50] {
            let reply = calculator.eval(entry, Locale::En, digits, &mut Fuel::new(BUDGET));
            assert_eq!(reply, eval(entry, Locale::En, digits, &mut Fuel::new(BUDGET)));
        }
        // What is known already needs no budget; another entry or another language does.
        let again = calculator.eval(entry, Locale::En, 1000, &mut Fuel::new(0));
        assert!(matches!(again.said, Said::Number(_)), "{entry}: {again:?}");
        assert_eq!(calculator.eval(entry, Locale::Hu, 1000, &mut Fuel::new(0)).said, Said::Over);
        assert_eq!(calculator.eval(entry, Locale::En, 1000, &mut Fuel::new(0)).said, Said::Over);
        calculator.eval(entry, Locale::En, 1000, &mut Fuel::new(BUDGET));
        calculator.reset();
        assert_eq!(calculator.eval(entry, Locale::En, 1000, &mut Fuel::new(0)).said, Said::Over);
    }
}

/// Of a part whose side of zero cannot be told only the digits are left, and in a sum they are the same ones as in the part.
#[test]
fn a_reply_does_not_depend_on_what_was_asked_before() {
    let zero = "(2*atan(√2)+atan(2*√2)-π)";
    let tiny = |places| format!("abs({zero}+10^(-{places}))");
    let mut entries: Vec<_> =
        ["1/7", "√2-1", "sin(1)", "1/2+sin(10^(-1500))", "√(10^1000000+1)", "1/9^9^9", "2^3^99*√2", "200000!/7^5"]
            .map(String::from)
            .into();
    for places in [900, 1300, 1500, 2900] {
        let tiny = tiny(places);
        entries.extend([
            tiny.clone(),
            format!("1/2-{tiny}"),
            format!("√2*√2-1-{tiny}"),
            format!("(3-{tiny})^5"),
            format!("√(4-{tiny})"),
            format!("1/(1/4+{tiny})"),
            format!("1/2+{zero}-√2*10^(-{places})"),
            format!("{tiny}*10^500"),
        ]);
    }
    let mut wrong = 0;
    for entry in &entries {
        let alone = |digits| eval(entry, Locale::En, digits, &mut Fuel::new(BUDGET));
        for order in [[3000, 20, 400], [20, 1600, 20], [400, 3000, 1600]] {
            let mut calculator = Calculator::default();
            for digits in order {
                let said = calculator.eval(entry, Locale::En, digits, &mut Fuel::new(BUDGET));
                if said != alone(digits) {
                    println!("{entry} with {digits} digits, asked in the order {order:?}");
                    wrong += 1;
                }
            }
        }
    }
    assert_eq!(wrong, 0, "of {}", 9 * entries.len());
}

#[test]
fn what_has_a_part_without_a_value_has_none_whatever_the_order() {
    let without = ["1/0", "ln(0)", "0^(-1)", "tan(π/2)", "(-3)!", "5 mod 0", "log(1; 7)"];
    let others = ["√(-1)", "ln(-6)", "sin(9^9^9)", "√2"];
    for part in without {
        assert_eq!(answer(part), Said::No, "{part}");
        for other in others {
            let mut entries = Vec::new();
            for operator in ["+", "-", "*", "/", "^", " mod ", "=", "<", "≠"] {
                entries.extend([format!("({part}){operator}({other})"), format!("({other}){operator}({part})")]);
            }
            entries.extend([format!("root({other}; {part})"), format!("root({part}; {other})")]);
            entries.extend([format!("log({other}; {part})"), format!("log({part}; {other})")]);
            entries.extend([
                format!("1+{other}+2*({part})+3"),
                format!("√({other}+({part}))"),
                format!("{other}+({part})%"),
            ]);
            for entry in entries {
                assert_eq!(answer(&entry), Said::No, "{entry}");
            }
        }
    }
    // Where every part has a value, what is done with them can still have none.
    for entry in ["log(0; -6)", "log(1; -6)", "root(0; -1)"] {
        assert_eq!(answer(entry), Said::No, "{entry}");
    }
    // And of two reasons it is always the same one.
    for (one, two) in [("√(-1)", "sin(9^9^9)"), ("acos(2)", "sin(9^9^9)")] {
        assert_eq!(answer(&format!("{one}+{two}")), answer(&format!("{two}+{one}")));
    }
}

/// By 0 nothing can be divided, 0 is the index of no root, and 0 and 1 are the bases of no logarithm: then the other part does not matter.
#[test]
fn one_part_can_decide_alone_that_there_is_no_value() {
    let without = [
        "M/Z",
        "M mod Z",
        "root(Z; M)",
        "log(Z; M)",
        "log(1+Z; M)",
        "log(M; Z)",
        "M/Z = 2",
        "3 < M mod Z",
        "1+M/Z*M-3",
        "√(M/Z)",
        "M+M/Z%",
        "2^(M/Z)",
        "0*(M/Z)",
    ];
    // Here a number in place of `M` would give a value.
    let open = [
        "Z/M",
        "M*Z",
        "M+Z",
        "M^Z",
        "Z^M",
        "root(M; Z)",
        "root(-2; M)",
        "log(M; 1+Z)",
        "log(2+Z; M)",
        "Z mod M",
        "M/(1+Z)",
        "M/100%",
        "2*M+Z%",
    ];
    for (missing, said) in [
        ("b", Said::NotYet),
        ("(x-3)^2", Said::NotYet),
        ("√(-1)", Said::NotYet),
        ("1/(2*atan(√2)+atan(2*√2)-π)", Said::Cant),
        ("sin(9^9^9)", Said::Much),
    ] {
        assert_eq!(answer(missing), said, "{missing}");
        for zero in ["0", "ln(1)", "√2*√3-√6", "9^9^9-9^9^9"] {
            let entry =
                |pattern: &str| pattern.replace('Z', &format!("({zero})")).replace('M', &format!("({missing})"));
            for pattern in without {
                assert_eq!(answer(&entry(pattern)), Said::No, "{}", entry(pattern));
            }
            for pattern in open {
                assert_eq!(answer(&entry(pattern)), said, "{}", entry(pattern));
            }
        }
    }
}

/// What is known to have no value costs nothing more.
#[test]
fn nothing_is_worked_out_beside_a_part_without_a_value() {
    let spent = |entry: &str| {
        let mut fuel = Fuel::new(BUDGET);
        assert_eq!(eval(&entry.replace('Z', "(√2-1-tan(π/8))"), Locale::En, 20, &mut fuel).said, Said::No, "{entry}");
        BUDGET - fuel.left()
    };
    let least = spent("1/0+Z");
    assert!(spent("√(-1)/Z") > least * 3 / 2, "it is not free to find this zero");
    for entry in ["(1/0)/Z", "(1/0) mod Z", "log(1/0; Z)", "log(Z; 1/0)", "root(Z; 1/0)"] {
        assert!(spent(entry) <= least, "{entry}");
    }
}

/// Only an entry with a word that is not built yet says nothing more: the word stands for everything after it.
#[test]
fn a_letter_does_not_hide_a_part_without_a_value() {
    for part in ["1/0", "ln(0)", "cot(π)", "5 mod 0", "log(1; 7)"] {
        for entry in ["b+P", "P+b", "b^P", "b = P", "P < b", "2*b-sin(b+P)", "b!+P", "root(b; P)", "log(P; b)"] {
            let entry = entry.replace('P', &format!("({part})"));
            assert_eq!(answer(&entry), Said::No, "{entry}");
        }
    }
    for entry in ["b", "b+1", "b = 1", "b = b", "0*b", "0/b", "b/b", "b+9^9^9", "sin(b)^2+cos(b)^2", "prove 1/0"] {
        assert_eq!(answer(entry), Said::NotYet, "{entry}");
    }
}

/// `√2 − 1` is the tangent of an eighth of π, so each of these divides by zero, at the pole of a function or behind it.
#[test]
fn an_identity_at_a_pole_leaves_no_value() {
    for zero in ["√2-1-tan(π/8)", "sec(e)^2-tan(e)^2-1"] {
        for function in [
            "1/(z)",
            "cot(z)",
            "csc(z)",
            "cot(π+z)",
            "tan(π/2+z)",
            "sec(π/2-(z))",
            "ln(z)",
            "log(sin(z))",
            "log(1+z; 5)",
            "atanh(1+z)",
            "1/atan(z)",
            "1/ln(1+z)",
            "1/tanh(z)",
            "1/(cos(z)-1)",
            "1/(cosh(z)-1)",
            "1/(e^(z)*√3-√3)",
            "1/(sinh(1+z)-sinh(1))",
            "(sin(z)*√3+sin(z))^(-2)",
            "7 mod sin(z)",
            "(z-1)!",
        ] {
            let entry = function.replace('z', zero);
            assert_eq!(answer(&entry), Said::No, "{entry}");
        }
        // The functions without a pole there have their value.
        for (function, value) in [("sin(z)", "0."), ("cosh(z)", "1."), ("0^(z)", "1."), ("√(sin(z))", "0.")] {
            let entry = function.replace('z', zero);
            assert_eq!(text(&entry), value, "{entry}");
        }
    }
}

/// Twenty decimals of the answer with the power of ten, or the kind of reply.
pub(super) fn digits(entry: &str) -> String {
    shown(answer(entry))
}

pub(super) fn shown(said: Said) -> String {
    match said {
        Said::Number(w) => format!("{}{}.{}e{}", if w.negative { "−" } else { "" }, w.int, w.frac, w.e),
        said => format!("{said:?}"),
    }
}

#[track_caller]
fn have_digits(entries: &[(&str, &str)]) {
    let mut wrong = Vec::new();
    for (entry, expected) in entries {
        let said = digits(entry);
        if said != *expected {
            wrong.push(format!("{entry} is {said}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// What long numbers have in common cancels, and the little that remains decides on which side of a round number a quotient lies. The digits
/// are from mpmath and GMP.
#[test]
fn a_quotient_of_long_numbers_is_told_from_the_round_number_beside_it() {
    have_digits(&[
        ("1/(205023!+1/3)", "3.99377142323510826596e-1000005"),
        ("1/(205023!+π)", "3.99377142323510826596e-1000005"),
        ("1/(205023!+√2)", "3.99377142323510826596e-1000005"),
        ("1/(205023!+200000!)", "3.99377142323510826596e-1000005"),
        ("1/(2*205023!+5^1500000)", "9.85135505344351679463e-1048456"),
        ("1/(205023!*205023!+1)", "1.59502101810493822768e-2000009"),
        ("1/(300000!-9^9^9)", "−2.33576766086716436916e-369693100"),
        ("1-205023!/(205023!+1)", "3.99377142323510826596e-1000005"),
        ("1/205023!-1/(205023!+1)", "1.59502101810493822768e-2000009"),
        ("1-9^9^9/(9^9^9+1)", "2.33576766086716436916e-369693100"),
        ("√2/(300000!+√3)-√2/(300000!+√5)", "3.26564610268442808627e-3025703"),
        ("√(300000!+1)-√(300000!)", "1.30083496468831501105e-756426"),
        ("sinh(1/300000!)", "6.76868642142259904695e-1512852"),
        ("205023!/(205023!+1)", "0.99999999999999999999e0"),
        ("205023!/(1-205023!)", "−1.00000000000000000000e0"),
        ("(300000!+1)/(299999!+1)", "299999.99999999999999999999e0"),
        ("(300000!+1)/(2*300000!+3)", "0.49999999999999999999e0"),
        ("9^9^9/(9^9^9+1)", "0.99999999999999999999e0"),
        ("(9^9^9+1)/(2*9^9^9+3)", "0.49999999999999999999e0"),
        ("1/(1/2+e^(-10^20))", "1.99999999999999999999e0"),
        ("e^(-3000)+e^(-10^20)", "1.30783901892125043787e-1303"),
        ("(e^(10^30)+π)-e^(10^30)", "3.14159265358979323846e0"),
    ]);
    for (entry, expected) in [
        ("1/(205023!+1) = 1/205023!", Said::False),
        ("1/(205023!+1) = 0", Said::False),
        ("300000!/(300000!+1) = 1", Said::False),
        ("205023!/(205023!+1) + 1/(205023!+1) = 1", Said::True),
        ("1/(9^9^9+1) < 1/9^9^9", Said::True),
    ] {
        assert_eq!(answer(entry), expected, "{entry}");
    }
}

/// A factor in front moves into the exponent on one side only: `3 · 9^n` is `3^(2n + 1)`. The digits are from mpmath.
#[test]
fn a_factor_before_a_long_number_does_not_hide_what_cancels() {
    have_digits(&[
        ("3*9^9^9/(9^9^9+1)", "2.99999999999999999999e0"),
        ("3*9^9^9/(9^9^9-1)", "3.00000000000000000000e0"),
        ("-3*9^9^9/(9^9^9+1)", "−2.99999999999999999999e0"),
        ("9*9^9^9/(9^9^9+3)", "8.99999999999999999999e0"),
        ("9^9^9/(9*9^9^9+3)", "0.11111111111111111111e0"),
        ("(3*9^9^9+2)/9^9^9", "3.00000000000000000000e0"),
        ("(3*9^9^9-2)/9^9^9", "2.99999999999999999999e0"),
        ("8*10^(10^9)/(10^(10^9)+1)", "7.99999999999999999999e0"),
        ("10^(10^9)/(20*10^(10^9)+1)", "0.04999999999999999999e0"),
        ("7-3*9^3481177/(9^3481177-1)", "3.99999999999999999999e0"),
        ("2/(10^(9^9)+5)", "1.99999999999999999999e-387420489"),
        ("2/(10^(9^9)-5)", "2.00000000000000000000e-387420489"),
        ("2/(3^(9^9)+5)", "3.05664368932145204928e-184846550"),
        ("1/(5*10^(9^9)+√2)", "1.99999999999999999999e-387420490"),
        ("3-3*9^9^9/(9^9^9+1)", "7.00730298260149310749e-369693100"),
        ("3*9^9^9/(9^9^9+1)-3", "−7.00730298260149310749e-369693100"),
        ("√2*3-3*√2*9^9^9/(9^9^9+1)", "9.90982291365247164232e-369693100"),
    ]);
    for x in ["9^9^9", "10^(10^9)", "12^(7^9)", "300000!", "(6*10^9)!"] {
        for c in ["2", "3", "9", "10", "2/7", "√3"] {
            for (statement, expected) in [
                ("C*X/(X+1) < C", Said::True),
                ("C*X/(X-1) < C", Said::False),
                ("C*X/(X+1) ≥ C", Said::False),
                ("-C*X/(X+1) > -C", Said::True),
                ("X/(C*X+1) < 1/C", Said::True),
                ("C*(X+1)/X > C", Said::True),
                ("C-C*X/(X+1) > 0", Said::True),
                ("C-C*X/(X-1) > 0", Said::False),
                ("(C*X+C)/(X+1) = C", Said::True),
                ("(C*X+C+1)/(X+1) = C", Said::False),
            ] {
                let entry = statement.replace('X', x).replace('C', &format!("({c})"));
                assert_eq!(answer(&entry), expected, "{entry}");
            }
        }
    }
}

/// A factorial that is too long to be written goes by its logarithm. The digits are from mpmath.
#[test]
fn a_long_factorial_in_a_sum_leaves_a_sign_and_digits() {
    have_digits(&[
        ("1/(300000!+1)", "6.76868642142259904695e-1512852"),
        ("1/(205023!+1)", "3.99377142323510826596e-1000005"),
        ("1/(1-300000!)", "−6.76868642142259904695e-1512852"),
        ("-1/(300000!+1)", "−6.76868642142259904695e-1512852"),
        ("1/(2*300000!+1)", "3.38434321071129952347e-1512852"),
        ("1/(300000!^2+1)", "4.58151158715506701024e-3025703"),
        ("1/(300000!*250000!-1)", "2.24260153415392478447e-2753766"),
        ("1/(300000!/2!-250000!)", "1.35373728428451980939e-1512851"),
        ("1/(300000!+299999!)", "6.76866385920973501450e-1512852"),
        ("1/(300000!-3^3000000)", "6.76868642142259904695e-1512852"),
        ("1/(√(300000!)+1)", "2.60166992937663002211e-756426"),
        ("√2/(300000!+1)", "9.57236813662645029621e-1512852"),
        ("1/(300000!+√2)", "6.76868642142259904695e-1512852"),
        ("1/(π-300000!)", "−6.76868642142259904695e-1512852"),
        ("√(1/(300000!+1))", "2.60166992937663002211e-756426"),
        ("1/((9^9)!+1)", "1.48472157109660172094e-3158983321"),
        ("1/(ln(300000!)-300000!)", "−6.76868642142259904695e-1512852"),
        ("e^(-300000)/(300000!+1)", "3.06149404555453018169e-1643140"),
        ("(1/(300000!+1))^3", "3.10108152695668025239e-4538554"),
        ("(1-300000!)^(-3)", "−3.10108152695668025239e-4538554"),
        ("2-√(4-1/300000!)", "1.69217160535564976173e-1512852"),
        ("√(4+1/300000!)-2", "1.69217160535564976173e-1512852"),
        ("1-300000!/(300000!+1)", "6.76868642142259904695e-1512852"),
        ("sin(1/300000!)", "6.76868642142259904695e-1512852"),
        ("atan(1/(300000!+1))", "6.76868642142259904695e-1512852"),
        ("1/(300000!+1)-1/(300000!+2)", "4.58151158715506701024e-3025703"),
    ]);
    for (entry, expected) in [
        ("1/(300000!+1) > 0", Said::True),
        ("1/(1-300000!) > 0", Said::False),
        ("300000!/(300000!+1) < 1", Said::True),
        ("2-√(4-1/300000!) > 0", Said::True),
    ] {
        assert_eq!(answer(entry), expected, "{entry}");
    }
}

/// Each row is one number, tiny or large by a power. The first digits and the exponents are from PARI.
#[test]
fn a_number_has_one_price_however_it_is_written() {
    let rows: [(&[&str], &str); 13] = [
        (
            &["e^(-10^7)", "1/e^(10^7)", "(1/e)^(10^7)", "exp(-10^7)", "(e^(-10^7/2))^2", "2/(2*e^(10^7))"],
            "15169367808987343575e-4342945",
        ),
        (&["e^(-10^9)", "1/e^(10^9)", "exp(-10^9)", "(e^(-10^3))^(10^6)"], "12495342719210132809e-434294482"),
        (&["π^(-10^8)", "1/π^(10^8)", "(1/π)^(10^8)", "exp(-10^8*ln(π))"], "53775767142323302521e-49714988"),
        (&["(√2-1)^(10^7)", "1/(√2+1)^(10^7)", "exp(-10^7*ln(1+√2))"], "14015912230302831530e-3827757"),
        (
            &["(√2)^(-10^9)", "1/(√2)^(10^9)", "2^(-10^9/2)", "exp(-10^9*ln(√2))", "0.5^(5*10^8)"],
            "14723443780640906845e-150514998",
        ),
        (&["(√2)^(-10^9-1)", "1/(√2)^(10^9+1)", "√(2^(-10^9-1))"], "10411046939710083744e-150514998"),
        (
            &["(1-tanh(100))^(10^6)", "(2/(e^200+1))^(10^6)", "1/(1/(1-tanh(100)))^(10^6)"],
            "41211043906282069273e-86557867",
        ),
        (
            &["1/9^9^9", "1/(9^9^9+1)", "9^(-9^9)", "π/2-atan(9^9^9)", "tan(9^(-9^9))", "1/√(9^9^9)^2"],
            "23357676608671643691e-369693100",
        ),
        (
            &["1-tanh(10^8)", "2/(e^(2*10^8)+1)", "2*e^(-2*10^8)", "e^(-10^8)/cosh(10^8)"],
            "83249115920900652624e-86858897",
        ),
        (&["2^(-10^9)*√2", "√2/2^(10^9)", "2^(1/2-10^9)", "√(2^(1-2*10^9))"], "30657292862886995752e-301029996"),
        (&["1/3^(10^15)", "3^(-10^15)", "(1/3)^(10^15)", "√(9^(-10^15))"], "36534651759336360136e-477121254719663"),
        (&["sin(3^(-10^8))", "atan(3^(-10^8))", "asin(3^(-10^8))", "3^(-10^8)"], "33731352590222162242e-47712126"),
        (&["ln(2)^(10^7)", "1/(1/ln(2))^(10^7)", "exp(10^7*ln(ln(2)))"], "40780390870790605732e-1591746"),
    ];
    for (entries, expected) in rows {
        for entry in entries {
            let fuel = &mut Fuel::new(BUDGET);
            let Said::Number(w) = eval(entry, Locale::En, 19, fuel).said else { panic!("{entry}") };
            assert_eq!(format!("{}{}e{}", w.int, w.frac, w.e), expected, "{entry}");
            let price = BUDGET - fuel.left();
            assert!(price < 3_000_000, "{entry} costs {price}");
        }
    }
}

/// The digits are from PARI and mpmath.
#[test]
fn factorials_have_a_front_and_an_end_beyond_the_machine_word() {
    for (entry, count, first) in [
        ("(21!)!", "984729344827900257489", "13856085017673287006"),
        ("(10^19)!", "185657055180967481734", "24423097600682759066"),
        ("(2^64)!", "347382171305201285714", "23436911267968613484"),
        ("(10^20-1)!", "1956570551809674817226", "19328495143100977128"),
        ("(10^20)!", "1956570551809674817246", "19328495143100977128"),
    ] {
        let Said::Huge(long) = eval(entry, Locale::En, 20, &mut Fuel::new(20_000_000)).said else { panic!("{entry}") };
        assert_eq!((long.count.as_deref(), long.first.as_deref()), (Some(count), Some(first)), "{entry}");
        assert_eq!(long.last, "0".repeat(20), "{entry}");
    }
    assert_eq!(answer("(10^19)! mod 10^30"), answer("0"));
    // Nobody can multiply so many numbers for a remainder.
    assert_eq!(eval("(10^19)! mod (10^19+51)", Locale::En, 20, &mut Fuel::new(20_000_000)).said, Said::Over);
}

/// An exponent beyond the machine word can come back into its range by a root or a power, and only then the factorials can be divided. The digits
/// are from mpmath.
#[test]
fn factorials_are_divided_when_their_exponents_get_short() {
    let Said::Huge(long) = answer("root(10;900001!^(10^19)/900000!^10)") else { panic!("not a long number") };
    assert_eq!(long.count.as_deref(), Some("4967962555236686836930197"));
    assert_eq!((long.first.as_deref(), long.last), (Some("29797542870542908660"), "0".repeat(20)));
    for (entry, expected) in [
        ("root(10;900001!^(10^19)/900000!^10)=900001!^(10^18)/900000!", Said::True),
        ("√((10^9)!^(10^19)/(10^9-1)!^2) mod 1000", answer("0")),
        ("1/(900001!^(2^63)/900000!)=900000!/900001!^(2^63)", Said::True),
        ("1/(900001!^(2^63)/900000!)=900001!/900001!^(2^63)", Said::False),
    ] {
        assert_eq!(answer(entry), expected, "{entry}");
    }
}

/// The left side is 9^9^9 + 1. Its sign beside the right side is known long before its digits, for which 370 million would have to cancel.
#[test]
fn a_sign_is_known_without_the_digits() {
    let entry = "1/(1-9^9^9/(9^9^9+1)) > 9^9^9";
    assert_eq!(eval(entry, Locale::En, 20, &mut Fuel::new(300_000_000)).said, Said::True);
}

/// All are 2^8. That the exponent is 8 is seen where one of its numbers is a multiple of another one; in the last one they only share primes that
/// are too long to be found, and nothing is said then.
#[test]
fn a_small_exponent_that_is_not_in_hand_gives_no_wrong_end() {
    assert_eq!(text("2^((2^3321930-8)/(2^3321927-1)) mod 10^20"), "256.");
    assert_eq!(text("2^((10007*10009)^(9^9)*10037^(9^9)-(10007*10037)^(9^9)*10009^(9^9)+8) mod 10^20"), "256.");
    let twins = "(10007*10009)^(9^9)*(10037*10039)^(9^9)-(10007*10037)^(9^9)*(10009*10039)^(9^9)";
    assert_eq!(answer(&format!("2^({twins}+8) mod 10^20")), Said::Much);
}

/// What is longer than a million digits on the way there costs little more than a number of a million digits. The digits are from GMP.
#[test]
fn a_million_digits_are_written_however_long_the_parts_are() {
    for (entry, count, first, last, frac) in [
        ("(3^2093000+3^2089000)/7", 998614, "87303210231454142121", "82907351704304291428", "85714285714285714285"),
        ("3^2093000/7+3^2089000/7", 998614, "87303210231454142121", "82907351704304291428", "85714285714285714285"),
        ("250000!/(10^300000)", 940915, "30182296401470394696", "75615877154562189131", "04736684802689115600"),
        ("300000!/10^600000", 912852, "14773915317380390942", "41407717516513167924", "57687244745034881417"),
        ("3^4000000/7^1200000", 894368, "23488838482663653586", "82221592640023161985", "48950436259706101539"),
        ("3^4000000/10^1000000+1/3", 908486, "10444283450303758374", "39976474266827544235", "55385414111541616739"),
        ("10^(3*10^6)/3^4500000", 852955, "22581954032898189628", "80740015031822597805", "43371829135930836353"),
    ] {
        let fuel = &mut Fuel::new(BUDGET);
        let Said::Number(w) = eval(entry, Locale::En, 20, fuel).said else { panic!("{entry}") };
        assert_eq!((w.int.len(), &w.int[..20], &w.int[count - 20..], &*w.frac), (count, first, last, frac), "{entry}");
        assert!(w.more, "{entry}");
        let price = BUDGET - fuel.left();
        assert!(price < 250_000_000, "{entry} costs {price}");
    }
}

/// The digits are from mpmath, each for as many places as stand here.
#[test]
fn what_a_function_makes_of_a_long_number_is_shown() {
    let quarter = "1.5707963267948966192313216916397514420";
    let nines = "0.99999999999999999999999999999999999999";
    let rows: [(&[&str], &str); 6] = [
        (
            &[
                "atan(9^9^9)",
                "atan(3^2^7^7)",
                "atan(3^(10^7))",
                "atan(10^(10^7))",
                "atan((10^10)!)",
                "atan((10^30)!)",
                "atan(√2*9^9^9)",
            ],
            quarter,
        ),
        (
            &[
                "tanh(9^9^9)",
                "tanh(3^2^7^7)",
                "tanh(10^12)",
                "tanh(10^13)",
                "tanh((10^30)!)",
                "tanh(e^1000)",
                "tanh(√2*9^9^9)",
            ],
            nines,
        ),
        (
            &["ln(9^9^9)", "9^9*ln(9)", "ln(√2*9^9^9)-ln(√2)", "ln(9^9^9/7)+ln(7)"],
            "851249820.19441643069197000392689152721920",
        ),
        (&["asinh(9^9^9)", "acosh(9^9^9)", "ln(2*9^9^9)"], "851249820.88756361125191531334412364867737"),
        (&["ln((15!)!)"], "35175487706539.4918654676629028458524607932733"),
        (&["√2*9^9^9/9^9^9", "9^9^9*√2/9^9^9", "√(2*9^9^9)/√(9^9^9)"], "1.41421356237309504880168872420969807856"),
    ];
    for (entries, expected) in rows {
        for entry in entries {
            for (entry, sign) in [(String::from(*entry), ""), (format!("-({entry})"), "−")] {
                let fuel = &mut Fuel::new(BUDGET);
                let Said::Number(w) = eval(&entry, Locale::En, 60, fuel).said else { panic!("{entry}") };
                let shown = format!("{}.{}", w.int, w.frac);
                assert!(shown.starts_with(expected), "{entry}: {shown}");
                assert_eq!((w.negative, w.more, w.e), (!sign.is_empty(), true, 0), "{entry}");
                assert!(BUDGET - fuel.left() < 3_000_000, "{entry}");
            }
        }
    }
    for entry in ["atan(-9^9^9)", "atan(-3^2^7^7)", "tanh(-9^9^9)", "tanh(-3^2^7^7)"] {
        let Said::Number(w) = eval(entry, Locale::En, 38, &mut Fuel::new(BUDGET)).said else { panic!("{entry}") };
        assert!(w.negative && w.more, "{entry}");
    }
}

/// Where no answer can come of it, the budget is not used up first.
#[test]
fn too_much_is_said_at_once() {
    let towers = ["9^9^9", "3^2^7^7", "10^10^10^10", "(10^30)!", "e^(10^7)", "√2*10^(10^7)", "(√2)^(10^9+1)", "-9^9^9"];
    let functions = [
        "sin(X)",
        "cos(X)",
        "tan(X)",
        "cot(X)",
        "sec(X)",
        "csc(X)",
        "sin(X/7)",
        "√2*(X)",
        "(X) mod π",
        "(π*(X)) mod 1",
    ];
    for tower in towers {
        for function in functions {
            let entry = function.replace('X', tower);
            let fuel = &mut Fuel::new(BUDGET);
            assert_eq!(eval(&entry, Locale::En, 30, fuel).said, Said::Much, "{entry}");
            assert!(BUDGET - fuel.left() < 5_000_000, "{entry}: {}", BUDGET - fuel.left());
        }
    }
    for entry in ["π/2-atan(3^2^7^7)", "1-tanh(3^2^7^7)", "e^(-9^9^9)", "sinh(9^9^9)", "cosh(-9^9^9)"] {
        let fuel = &mut Fuel::new(BUDGET);
        assert_eq!(eval(entry, Locale::En, 30, fuel).said, Said::Much, "{entry}");
        assert!(BUDGET - fuel.left() < 5_000_000, "{entry}");
    }
}

#[test]
fn long_numbers_are_compared_with_all_others() {
    for (entry, expected) in [
        ("√2*9^9^9=9^9^9", Said::False),
        ("√2*9^9^9>9^9^9", Said::True),
        ("√2*9^9^9<10^10^10", Said::True),
        ("√2*9^9^9<1.5*9^9^9", Said::True),
        ("3^2^7^7>π", Said::True),
        ("π>3^2^7^7", Said::False),
        ("-3^2^7^7<-π", Said::True),
        ("atan(3^2^7^7)=π/2", Said::False),
        ("atan(3^2^7^7)<π/2", Said::True),
        ("atan(3^2^7^7)>1.57", Said::True),
        ("tanh(3^2^7^7)<1", Said::True),
        ("tanh(9^9^9)<1", Said::True),
        ("tanh(-9^9^9)>-1", Said::True),
        ("atan(3^2^7^7)<atan(3^2^7^7+1)", Said::Cant),
        ("ln(9^9^9)=9^9*ln(9)", Said::True),
    ] {
        assert_eq!(answer(entry), expected, "{entry}");
    }
}

#[test]
fn long_powers_of_roots_are_described() {
    // The digits are from mpmath and Python.
    for (entry, count, first, last) in [
        ("(√2)^(10^9)", "150514998", "67918892814658495381", "49675280561787109376"),
        ("(-√2)^(10^9)", "150514998", "67918892814658495381", "49675280561787109376"),
        ("(3√2)^(10^9)", "627636253", "35616647240167739705", "50008623281787109376"),
        ("(-∛2)^(3*10^9+3)", "301029996", "92259520023381387862", "83213642083574218752"),
    ] {
        let fuel = &mut Fuel::new(BUDGET);
        let Said::Huge(long) = eval(entry, Locale::En, 30, fuel).said else { panic!("{entry}") };
        assert_eq!(
            (long.count.as_deref(), long.first.as_deref(), long.last.as_str()),
            (Some(count), Some(first), last),
            "{entry}"
        );
        assert_eq!(long.negative, entry.contains('∛'), "{entry}");
        assert!(BUDGET - fuel.left() < 3_000_000, "{entry}");
    }
}

/// More memory than there may be in all is only seen by a budget that is told how much is held.
#[test]
fn what_is_kept_makes_room_when_there_is_none() {
    use std::cell::Cell;
    std::thread_local!(static ASKED: Cell<u32> = const { Cell::new(0) });
    // Full when it is asked for the second time: that is where the kept number goes on.
    fn held(_: u64) -> u64 {
        ASKED.set(ASKED.get() + 1);
        if ASKED.get() == 2 { u64::MAX } else { 0 }
    }
    let mut calculator = Calculator::default();
    calculator.eval("√2", Locale::En, 10, &mut Fuel::new(BUDGET));
    let reply = calculator.eval("√2", Locale::En, 2000, &mut Fuel::with_held(BUDGET, held));
    assert_eq!(reply, eval("√2", Locale::En, 2000, &mut Fuel::new(BUDGET)));
    assert!(ASKED.get() > 2);
    fn always_full(_: u64) -> u64 {
        u64::MAX
    }
    let reply = calculator.eval("√3", Locale::En, 2000, &mut Fuel::with_held(BUDGET, always_full));
    assert_eq!(reply.said, Said::Much);
}

#[test]
fn long_chains_and_deep_brackets_need_little_stack() {
    let work = || {
        let chain = "1+".repeat(5000) + "1";
        assert_eq!(text(&chain), "5001.");
        assert_eq!(text(&("√2+".repeat(3000) + "0")), "4242.64068711928514640506…");
        assert_eq!(text(&("2*".repeat(3000) + "0")), "0.");
        assert!(matches!(answer(&("(".repeat(5000) + &")".repeat(5000))), Said::Pardon | Said::Much));
        assert_eq!(text(&("√(".repeat(190) + "2" + &")".repeat(190))), "1.00000000000000000000…");
        assert_eq!(text(&("sin(".repeat(190) + "0" + &")".repeat(190))), "0.");
        answer(&("1/(1+".repeat(190) + "1" + &")".repeat(190)));
        assert!(matches!(answer(&("9^".repeat(190) + "9")), Said::Huge(_)));
        assert!(matches!(answer(&("(".repeat(190) + "9" + &"!)".repeat(190))), Said::Huge(_)));
    };
    std::thread::Builder::new().stack_size(1 << 20).spawn(work).unwrap().join().unwrap();
}

#[test]
fn tiny_powers_of_e_have_a_sign() {
    assert_eq!(answer("e^(-3000) > 0"), Said::True);
    // e^3000 and ln 2 − 3000, from mpmath.
    let Said::Number(large) = answer("1/e^(-3000)") else { panic!() };
    assert_eq!((large.int.len(), &large.int[..20]), (1303, "76462009890547048893"));
    assert_eq!(text("ln(2*e^(-3000))"), "−2999.30685281944005469058…");
    // 1 ÷ sin x is a little more than 1 ÷ x.
    let Said::Number(large) = answer("1/sin(10^-1200)") else { panic!() };
    assert_eq!((large.int.len(), large.more), (1201, true));
}

#[test]
fn numbers_of_both_kinds_meet() {
    for (entry, expected) in [
        ("9^9^9 mod 10", "9."),
        ("-9^9^9 mod 10", "1."),
        ("9^9^9 mod -10", "−1."),
        ("9^9^9 mod 9^9^8", "0."),
        ("-5 mod 9^9^9 - 9^9^9", "−5."),
        ("9^9^9 mod (9^9^9 - 5)", "Much"),
        ("0^(9^9^9)", "0."),
        ("0^(-9^9^9)", "No"),
        ("1^(9^9^9)", "1."),
        ("(9^9^9)^0", "1."),
        ("(9^9^9)^(1/2) - 3^9^9", "0."),
        ("2^(1/9^9^9)", "1.00000000000000000000…"),
        ("9^9^9 / (9^9^9 - 9^9^9)", "No"),
        ("9^9^9 mod (9^9^9 - 9^9^9)", "No"),
        ("ln(-9^9^9)", "NotYet"),
        ("√(-9^9^9)", "NotYet"),
        ("root(3; -8^9^9) + 2^9^9", "0."),
        ("log(9^9^9; 3)", "0.00000000129058739585…"),
        ("log(3; 9^9^9)", "774840978."),
        ("(-9^9^9)!", "No"),
        ("|-9^9^9| - 9^9^9", "0."),
        ("(1/9^9^9)!", "NotYet"),
        ("sin(1/2^4000000)*0", "0."),
        ("10^2000000/10^1999999", "10."),
        ("9^9^9 > e^100", "True"),
        ("e^100 >= 9^9^9", "False"),
        ("-9^9^9 < -e^100", "True"),
        ("9^9^9 ≠ 9^9^9 + 1/3", "True"),
        ("(10^9)! > 9^9^9", "True"),
        ("(9^9^9 + 1)*(9^9^9 - 1) = 81^9^9 - 1", "True"),
    ] {
        assert_eq!(text(entry), expected, "{entry}");
    }
}
