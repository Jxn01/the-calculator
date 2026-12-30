//! What people type, and what it is understood as.

use lang::{Const, Expr, Func, Locale, Op, Read, Rel, Word, read, write, write_link};

/// The entry in link notation, or what became of it instead.
fn link(entry: &str, locale: Locale) -> String {
    match read(entry, locale) {
        Read::Done(e) => write_link(&e),
        other => format!("{other:?}"),
    }
}

/// Rows of what is typed, and what it means in English and in Hungarian.
#[track_caller]
fn by_language(rows: &[(&str, &str, &str)]) {
    let mut wrong = String::new();
    for (typed, en, hu) in rows {
        for (locale, understood) in [(Locale::En, en), (Locale::Hu, hu)] {
            let got = link(typed, locale);
            if got != **understood {
                wrong += &format!("\n{locale:?}: {typed:?} is {got:?}, not {understood:?}");
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong}");
}

/// Rows of what is typed, and what it means in both languages.
#[track_caller]
fn all(rows: &[(&str, &str)]) {
    by_language(&rows.iter().map(|(typed, understood)| (*typed, *understood, *understood)).collect::<Vec<_>>());
}

#[track_caller]
fn each(entries: &[&str], outcome: &str) {
    all(&entries.iter().map(|e| (*e, outcome)).collect::<Vec<_>>());
}

fn done(entry: &str) -> Expr {
    match read(entry, Locale::En) {
        Read::Done(e) => e,
        other => panic!("{entry:?} is {other:?}"),
    }
}

#[test]
fn everyday_entries() {
    all(&[
        ("2+3*4", "2 + 3 × 4"),
        ("-2^2", "−2^2"),
        ("2^3^2", "2^3^2"),
        ("2sin x cos x", "2 sin(x) cos(x)"),
        ("√2+1", "√2 + 1"),
        ("sin^2 1", "sin(1)^2"),
        ("6÷2(1+2)", "6 ÷ 2 × (1 + 2)"),
        ("1.234", "1.234"),
        ("log(2; 5)", "log_2(5)"),
        ("log(2, 5)", "log_2(5)"),
        ("sin 30°", "sin(30°)"),
        ("1 234,5", "1234.5"),
        ("1\u{a0}234,5", "1234.5"),
        ("1\u{202f}234,5", "1234.5"),
        ("1\u{2009}234,5", "1234.5"),
        ("1,234.56", "1234.56"),
        ("1.234,56", "1234.56"),
        ("3x²", "3 x^2"),
        ("2¹²³⁴⁵⁶⁷⁸⁹⁰", "2^1234567890"),
        ("2⁻¹", "2^(−1)"),
        ("１２＋３", "12 + 3"),
    ]);
}

#[test]
fn binding() {
    all(&[
        ("-7 mod 3", "−7 mod 3"),
        ("-(7 mod 3)", "−(7 mod 3)"),
        ("(-2)^2", "(−2)^2"),
        ("2^-3", "2^(−3)"),
        ("2^-3^2", "2^(−3^2)"),
        ("(2^3)^2", "(2^3)^2"),
        ("2^3!", "2^(3!)"),
        ("(2^3)!", "(2^3)!"),
        ("-5!", "−5!"),
        ("(-5)!", "(−5)!"),
        ("3!!", "3!!"),
        ("100+10%", "100 + 10%"),
        ("1-2-3", "1 − 2 − 3"),
        ("1-(2-3)", "1 − (2 − 3)"),
        ("1-(2+3)", "1 − (2 + 3)"),
        ("(1-2)-3", "1 − 2 − 3"),
        ("8/4/2", "8 ÷ 4 ÷ 2"),
        ("8/(4/2)", "8 ÷ (4 ÷ 2)"),
        ("8/(4*2)", "8 ÷ (4 × 2)"),
        ("7 mod 4 * 2", "7 mod 4 × 2"),
        ("1/2x", "1 ÷ 2 × x"),
        ("2x^2y", "2 x^2 y"),
        ("2^x y", "2^x y"),
        ("2^(x y)", "2^(x y)"),
        ("2*-3", "2 × (−3)"),
        ("2--3", "2 − (−3)"),
        ("--3", "−(−3)"),
        ("2+(-3)*4", "2 + (−3) × 4"),
        ("-3*4+2", "−3 × 4 + 2"),
        ("-(1+2)", "−(1 + 2)"),
        ("x=-2", "x = −2"),
        ("2+2=5", "2 + 2 = 5"),
        ("5!=120", "5! = 120"),
        ("(+5)+(-3)", "5 + (−3)"),
    ]);
    assert!(matches!(done("-2^2"), Expr::Neg(_)));
    assert!(matches!(done("-7 mod 3"), Expr::Bin(lang::Op::Mod, ..)));
    assert!(matches!(done("6÷2(1+2)"), Expr::Bin(lang::Op::Mul, ..)));
    assert!(matches!(done("1/2x"), Expr::Bin(lang::Op::Mul, ..)));
}

#[test]
fn functions_with_and_without_brackets() {
    all(&[
        ("sin 2x", "sin(2 x)"),
        ("sin 2x+1", "sin(2 x) + 1"),
        ("sin 2 × 3", "sin(2) × 3"),
        ("sin x ÷ x", "sin(x) ÷ x"),
        ("ln 8 ÷ ln 2", "ln(8) ÷ ln(2)"),
        ("sin -x", "sin(−x)"),
        ("sin x^2", "sin(x^2)"),
        ("sin(x)^2", "sin(x)^2"),
        ("sin (x) y", "sin(x) y"),
        ("sin cos x", "sin(cos(x))"),
        ("ln sin x cos x", "ln(sin(x)) cos(x)"),
        ("sin 2√3", "sin(2 √3)"),
        ("sin|x|", "sin(|x|)"),
        ("sin² x", "sin(x)^2"),
        ("sin^2(x)+cos^2(x)", "sin(x)^2 + cos(x)^2"),
        ("sin^2 100", "sin(100)^2"),
        ("sin^(n+1) x", "sin(x)^(n + 1)"),
        ("sin⁻¹ x", "asin(x)"),
        ("sin^-1(x)", "asin(x)"),
        ("tanh^(-1) x", "atanh(x)"),
        ("sin^-2 x", "sin(x)^(−2)"),
        ("ln^-1 x", "ln(x)^(−1)"),
        ("sin(x)^-1", "sin(x)^(−1)"),
        ("2^sin x", "2^sin(x)"),
        ("exp 1", "exp(1)"),
        ("sin 1!", "sin(1!)"),
        ("Sin 1", "sin(1)"),
        ("arcsin 1", "asin(1)"),
        ("tg x", "tan(x)"),
        ("arctg x", "atan(x)"),
        ("lg 5", "log(5)"),
        ("sh x + ch x + th x", "sinh(x) + cosh(x) + tanh(x)"),
        ("arsh x", "asinh(x)"),
        ("artanh x", "atanh(x)"),
    ]);
}

#[test]
fn roots_and_bars() {
    all(&[
        ("√(2+1)", "√(2 + 1)"),
        ("√2x", "√2 x"),
        ("√x²", "√(x^2)"),
        ("(√x)²", "(√x)^2"),
        ("√√2", "√√2"),
        ("√2÷2", "√2 ÷ 2"),
        ("2√2", "2 √2"),
        ("e^(π√163)", "e^(π √163)"),
        ("sqrt 2", "√2"),
        ("sqrt(2)", "√2"),
        ("gyök 2", "√2"),
        ("gyök(2)", "√2"),
        ("gyök(5; 2)", "root(5; 2)"),
        ("cbrt(8)", "∛8"),
        ("∛8", "∛8"),
        ("root(3; 8)", "∛8"),
        ("∜16", "∜16"),
        ("root(n; x)", "root(n; x)"),
        ("root(5; x)^2", "root(5; x)^2"),
        ("(-8)^(1/3)", "(−8)^(1 ÷ 3)"),
        ("|x|", "|x|"),
        ("|-3|", "|−3|"),
        ("abs(x)", "|x|"),
        ("||x|-|y||", "||x| − |y||"),
        ("2|x|", "2 × |x|"),
        ("|x||y|", "|x| × |y|"),
        ("|x|y", "|x| y"),
        ("|x|²", "|x|^2"),
        ("|2(|x|+1)|", "|2 × (|x| + 1)|"),
    ]);
}

#[test]
fn letters_and_constants() {
    all(&[
        ("pi", "π"),
        ("PI", "π"),
        ("2πr", "2 π r"),
        ("xy", "x y"),
        ("ex", "e x"),
        ("2e", "2 e"),
        ("2e−3", "2 e − 3"),
        ("E", "E"),
        ("x(y+1)", "x × (y + 1)"),
        ("(1+2)3", "(1 + 2) × 3"),
        ("(1+2)(3+4)", "(1 + 2) × (3 + 4)"),
        ("x2", "x × 2"),
        ("αx", "α x"),
        ("7mod3", "7 mod 3"),
    ]);
    assert_eq!(done("e"), Expr::Const(Const::E));
    assert_eq!(done("E"), Expr::Var('E'));
    each(&["hello", "abc", "2 hello", "ñ", "привет"], "Nonsense");
}

/// A row of `!` is one sign, of which only the single one is acted on: 5!! is 5 × 3 × 1, and not the factorial of 5!.
#[test]
fn a_row_of_factorial_signs() {
    all(&[
        ("5!!", "5!!"),
        ("5!!!", "5!!!"),
        ("5! !", "5!!"),
        ("5 ! ! ! !", "5!!!!"),
        ("５！！", "5!!"),
        ("(5!)!", "(5!)!"),
        ("((5!))!!", "(5!)!!"),
        ("(5!!)!", "(5!!)!"),
        ("3²!!", "(3^2)!!"),
        ("(3²)!!", "(3^2)!!"),
        ("x!!", "x!!"),
        ("|5!|!", "|5!|!"),
        ("2^5!!", "2^(5!!)"),
        ("-5!!", "−5!!"),
        ("5!!^2", "(5!!)^2"),
        ("5!!²", "(5!!)^2"),
        ("5!!%", "(5!!)%"),
        ("5%!!", "(5%)!!"),
        ("5!%!", "((5!)%)!"),
        ("5!!x3", "5!! × 3"),
        ("x!! y", "x!! y"),
        ("sin 5!!", "sin(5!!)"),
        ("5!!=15", "5!! = 15"),
    ]);
    assert_ne!(done("5!!"), done("(5!)!"));
    assert_ne!(done("5!!"), done("5!!!"));
}

/// Signs of a formula that no page shows. Times leaves two factors side by side; the plus joins a whole number and a fraction, and binds as nothing here does.
#[test]
fn signs_that_cannot_be_seen() {
    all(&[
        ("6\u{2062}3", "6 × 3"),
        ("6 \u{2062} 3", "6 × 3"),
        ("2\u{2062}x", "2 x"),
        ("2^3\u{2062}4", "2^3 × 4"),
        ("5%\u{2062}x", "5% x"),
        ("20%\u{2062}(50)", "20% × 50"),
        ("5.\u{2062}3", "5 × 3"),
        ("2\u{2062}e3", "2 e × 3"),
        ("2e\u{2062}3", "2 e × 3"),
        ("2\u{2062}x\u{2062}3", "2 x × 3"),
        ("2\u{2062}x3", "2 x × 3"),
        ("s\u{2062}i\u{2062}n", "s i n"),
        ("log2\u{2062}8", "log(2 × 8)"),
        ("sin\u{2061}2\u{2062}3", "sin(2 × 3)"),
        ("sin\u{2061}2\u{2062}π", "sin(2 π)"),
        ("cos\u{2061}2\u{2062}π", "cos(2 π)"),
        ("ln\u{2061}2\u{2062}e", "ln(2 e)"),
        ("sin\u{2061}2\u{2062}π/3", "sin(2 π ÷ 3)"),
        ("sin\u{2061}x\u{2062}cos\u{2061}x", "sin(x) cos(x)"),
        ("sin\u{2061}π/6\u{2062}cos\u{2061}x", "sin(π ÷ 6) cos(x)"),
        ("sin\u{2061}(x)", "sin(x)"),
        ("sin\u{2061}x", "sin(x)"),
        ("sin²\u{2061}x", "sin(x)^2"),
        ("sin^2\u{2061}3", "sin(3)^2"),
        ("log2\u{2061}8", "log_2(8)"),
        ("sh\u{2061}e", "sinh(e)"),
        // where a line may break, how letters join, which way the text runs
        ("1\u{ad}2", "12"),
        ("2\u{200c}3\u{200d}4\u{2060}5\u{feff}6", "23456"),
        ("\u{202a}1\u{202c}\u{202b}2\u{202c}\u{202d}3\u{202c}\u{200e}5\u{200f}6", "12356"),
        ("\u{2066}1\u{2069}\u{2067}2\u{2069}\u{2068}3\u{2069}", "123"),
    ]);
    each(&["2+\u{ad}", "6\u{2062}sqr"], "Unfinished");
    // times has no operand before it, or none behind it
    each(&["\u{2062}", "\u{2062}6", "sin\u{2062}x", "sin²\u{2062}x", "sin^2\u{2062}x", "log_2\u{2062}8"], "Nonsense");
    each(&["6\u{2062}", "(6\u{2062})", "|x\u{2062}|", "6\u{2062}\u{2062}3", "6\u{2062}!", "6\u{2062}%"], "Nonsense");
    each(&["2\u{2062}-3", "2\u{2062}−3", "2\u{2062}+3", "2\u{2062}×3", "2\u{2062},5", "2\u{2062}mod 3"], "Nonsense");
    // the third stands for nothing yet, and after the last one 12 is drawn as 21
    for sign in ['\u{2063}', '\u{2064}', '\u{2065}', '\u{202e}'] {
        for entry in
            ["6#3", "3#½", "#", "#6", "6#", "2+#3", "(6#)", "1 #234", "log(2#8)", "x#y", "sin#x", "5!#!", "6 # 3"]
        {
            let entry = entry.replace('#', &sign.to_string());
            each(&[&entry], "Nonsense");
        }
    }
}

/// Where an argument, an angle or a power ends does not depend on the invisible times: it is as if only a space stood there.
#[test]
fn invisible_times_is_not_a_written_one() {
    let starts = [
        "", "-", "(", "√", "1/", "2^", "sin ", "sin² ", "sin^2 ", "ln ", "log_2 ", "sin π/", "cos 2π/", "3+",
        "root(2;", "sin cos ",
    ];
    let lefts =
        ["2", "y", "π", "e", "(3)", "|y|", "5!", "5!!", "5%", "30°", "n²", "2^n", "√3", "cos y", "exp(1)", "2π"];
    let rights = ["y", "π", "e", "(4)", "[n]", "√2", "sin y", "ln(2)", "exp n", "floor y", "si", "sqr", "2^n"];
    let ends = ["", "/3", "/y", "^2", "²", "!", "%", "°", " n", "+1", ")", "=1", " cos n"];
    let (mut wrong, mut read, mut unlike_a_written_one) = (String::new(), 0, 0);
    for start in starts {
        for left in lefts {
            for right in rights {
                // two numbers stay two, and the first may be a percentage
                if right.starts_with('2') && left.ends_with(|c: char| c.is_ascii_digit() || c == '%') {
                    continue;
                }
                for end in ends {
                    for locale in [Locale::En, Locale::Hu] {
                        let with = |between: &str| link(&format!("{start}{left}{between}{right}{end}"), locale);
                        let (sign, space, written) = (with("\u{2062}"), with(" "), with("×"));
                        if sign != space {
                            wrong += &format!("\n{start}{left}#{right}{end} is {sign:?}, not {space:?}");
                        }
                        read += usize::from(sign != "Nonsense" && sign != "Unfinished");
                        unlike_a_written_one += usize::from(sign != written);
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} {}", wrong.lines().count(), wrong.lines().take(20).collect::<Vec<_>>().join("\n"));
    assert!(read > 10_000 && unlike_a_written_one > 1_000, "{read} {unlike_a_written_one}");
}

/// Nobody sees U+200B, so what is read is what is seen: next to an operator, a comparison, a bracket, a bar or a gap, and at both ends. Pages also
/// write it for a product and between a whole number and a fraction, so anywhere else it could change what is seen, and is refused.
#[test]
fn a_space_without_width() {
    // in a row, and with others in between that are nothing
    for sign in ["\u{200b}", "\u{200b}\u{200b}", "\u{ad}\u{200b}\u{2060}\u{200b}\u{200e}"] {
        for (entry, understood) in [
            ("#5#", "5"),
            ("2#+#3", "2 + 3"),
            ("2#-3", "2 − 3"),
            ("2−#3", "2 − 3"),
            ("2#×#3", "2 × 3"),
            ("2#*#*#3", "2^3"),
            ("1#/#3", "1 ÷ 3"),
            ("x#^#2", "x^2"),
            ("2e#-3", "2 × 10^(−3)"),
            ("2e-#3", "2 × 10^(−3)"),
            ("sin#(1)", "sin(1)"),
            ("log2#(8)", "log_2(8)"),
            ("(#2#)#3", "2 × 3"),
            ("[#2#]#{#3#}", "2 × 3"),
            ("|#x#|#|#y#|", "|x| × |y|"),
            ("2#<#=#3", "2 ≤ 3"),
            ("2#≥#3", "2 ≥ 3"),
            ("2#≤#3", "2 ≤ 3"),
            ("sin\u{2061}#x", "sin(x)"),
            ("2#=#3", "2 = 3"),
            ("5!#≠#3", "5! ≠ 3"),
            ("5%#>3", "5% > 3"),
            ("1 #234", "1234"),
            ("1# 234", "1234"),
            ("5 # ", "5"),
            ("2 #π", "2 π"),
            ("2#\tπ", "2 π"),
            ("7 #mod# 3", "7 mod 3"),
        ] {
            all(&[(&entry.replace('#', sign), understood)]);
        }
        by_language(&[(&format!("5,{sign}"), "Unfinished", "5")]);
        for entry in [
            // read as a gap, it would make these something else than what is seen
            "log10#5",
            "log10#0",
            "log12#345",
            "log_2#3(8)",
            "log#2(8)",
            "10²#³",
            "log(10,#000)",
            "log(1,#234)",
            "log(2,#5)",
            "gyök(2,#5)",
            "20%#π",
            "log(2,#234.5)",
            "sin#2(3)",
            "6.02#e23",
            "6.02e#23",
            "2e3#e4",
            // and read as nothing, some of these something else than what is meant
            "3#10−3",
            "1#3⁄4",
            "1#2",
            "1#234",
            "1,#234",
            "1#,234",
            "1.#5",
            "root(2#;3)",
            "root(2;#3)",
            "log_#2(8)",
            "sin#x",
            "sin#e",
            "si#n 1",
            "p#i",
            "sin 2#π",
            "2#x",
            "5!#!",
            "5#!",
            "30#°",
            "5#%",
            "x#²",
            "2#√3",
            "√#2",
            "3#x4",
            "int#x",
            "prove 2#3",
            // where it ended a word, this would be `floor`
            "floor#tan 2",
        ] {
            each(&[&entry.replace('#', sign)], "Nonsense");
        }
    }
}

/// What looks like 2e−3 is that or 2 × e − 3 when the sign between a function and its argument stands in it. A gap that is seen makes it the second.
#[test]
fn a_sign_without_width_in_a_power_of_ten() {
    for sign in ["\u{2061}", "\u{2061}\u{2061}"] {
        for entry in [
            "2e#-3",
            "6.02e#23",
            "2e-#3",
            "2e#3",
            "2E#3",
            "2e#+3",
            "2e+#3",
            "2e#-#3",
            "2#e3",
            "2#e-3",
            "6.02#e#23",
            "2.e#3",
            "1 234e#5",
            "1+2e#3",
            "sin 2e#3",
            "(2e#-3)",
            "2e#3x",
            "2e3#e4",
            "２ｅ#３",
            "log2e#3",
            "2^3e#4",
        ] {
            each(&[&entry.replace('#', sign)], "Nonsense");
        }
        for (entry, understood) in [
            ("2e#", "2 e"),
            ("2e#×3", "2 e × 3"),
            ("2e#+x", "2 e + x"),
            ("2e#−3", "2 e − 3"),
            ("2e−#3", "2 e − 3"),
            ("2#e", "2 e"),
            ("2#e-x", "2 e − x"),
            ("2#exp 3", "2 exp(3)"),
            ("sin#e", "sin(e)"),
            ("sin#e-3", "sin(e) − 3"),
            ("e#-3", "e − 3"),
            ("xe#-3", "x e − 3"),
            ("2e3#", "2 × 10^3"),
            ("2e3#x", "2 × 10^3 x"),
            // a gap that is seen
            ("2e# -3", "2 e − 3"),
            ("2e #-3", "2 e − 3"),
            ("2e-# 3", "2 e − 3"),
            ("2# e3", "2 e × 3"),
        ] {
            all(&[(&entry.replace('#', sign), understood)]);
        }
    }
    for gap in [" ", "\u{a0}", "\t", "\n"] {
        for (entry, understood) in [
            ("2e#-3", "2 e − 3"),
            ("6.02e#23", "6.02 e × 23"),
            ("2e-#3", "2 e − 3"),
            ("2#e3", "2 e × 3"),
            ("2#e-3", "2 e − 3"),
        ] {
            all(&[(&entry.replace('#', gap), understood)]);
        }
    }
}

#[test]
fn numbers() {
    all(&[
        ("007", "7"),
        ("0", "0"),
        ("0.0", "0.0"),
        ("1.50", "1.50"),
        (".5", "0.5"),
        ("5.+3", "5 + 3"),
        ("1 234 567", "1234567"),
        ("12 345.678 901", "12345.678901"),
        ("1 234x", "1234 x"),
        ("−5", "−5"),
        ("–5", "−5"),
        ("5.", "5"),
        ("2^5.", "2^5"),
        ("5+3.", "5 + 3"),
        ("0.", "0"),
        ("1 234.", "1234"),
        ("5. ", "5"),
        ("sin 5.", "sin(5)"),
        ("log2.", "log(2)"),
    ]);
    each(
        &["1 2345", "1234 567", "1  234", "1\t234", "0 123", "0.5 123", "1..2", "2^3 456 7+1", "√2 3+1", "5 .5"],
        "Nonsense",
    );
    each(&[".", "2+.", "x.", "(5.", "log_2.", "sin(5."], "Unfinished");
    each(&["1.2.", "5..", "5. .", "6e2."], "Nonsense");
}

#[test]
fn dot_and_comma() {
    by_language(&[
        ("1,234", "1234", "1.234"),
        ("0,5", "0.5", "0.5"),
        ("0,123", "0.123", "0.123"),
        ("3,14", "3.14", "3.14"),
        ("1.234.567", "1234567", "1234567"),
        ("1,234,567", "1234567", "1234567"),
        ("log(2,8)", "log_2(8)", "log(2.8)"),
        ("root(5,8)", "root(5; 8)", "root(5; 8)"),
        ("root(3,8)", "∛8", "∛8"),
        ("sin(0,5)", "sin(0.5)", "sin(0.5)"),
        ("ln(1,234)", "ln(1234)", "ln(1.234)"),
    ]);
}

#[test]
fn dot_and_comma_in_one_number() {
    all(&[
        ("1,234.56", "1234.56"),
        ("1.234,56", "1234.56"),
        ("1.234,567", "1234.567"),
        ("1,234.567", "1234.567"),
        ("1,234,567.89", "1234567.89"),
        ("1.234.567,89", "1234567.89"),
        ("1,234.+1", "1234 + 1"),
        ("1,234.", "1234"),
        ("1 234,567", "1234.567"),
    ]);
    each(
        &["1,23.45", "1.23,45", "1,234.567,8", "1.234,567.8", "0,123.4", "1234,567.8", "1 234,567.8", "1 234,567,890"],
        "Nonsense",
    );
    each(&["1.234.", "1,234,"], "Unfinished");
    by_language(&[("1.234,", "Unfinished", "1234"), ("1.234,+1", "Nonsense", "1234 + 1")]);
}

#[test]
fn groups_that_almost_fit() {
    by_language(&[
        ("1,2345", "1.2345", "1.2345"),
        ("12,345", "12345", "12.345"),
        ("123,456", "123456", "123.456"),
        ("1234,567", "1234.567", "1234.567"),
        ("1,23", "1.23", "1.23"),
        ("00,123", "0.123", "0.123"),
        ("1,234x", "1234 x", "1.234 x"),
        ("１，２３４", "1234", "1.234"),
        ("１,２３４", "1234", "1.234"),
        ("３,１４", "3.14", "3.14"),
        ("1，234．5", "1234.5", "1234.5"),
        ("log(２,８)", "log_2(8)", "log(2.8)"),
    ]);
    each(
        &[
            "12,34,567",
            "0,1,2",
            "1,2,3",
            "0,123,456",
            "1234,567,890",
            "1.2.3",
            "1,234,5678",
            "log(12,34,567)",
            "1,234,56+1",
            "1.234.5+1",
        ],
        "Nonsense",
    );
}

#[test]
fn a_mark_at_the_start_or_the_end() {
    by_language(&[
        // the decimal mark of the language may stand alone there, as the dot may everywhere
        (",5", "Nonsense", "0.5"),
        ("2+,5", "Nonsense", "2 + 0.5"),
        ("sin(,5)", "Nonsense", "sin(0.5)"),
        ("5,+3", "Nonsense", "5 + 3"),
        ("sin(5,)", "Nonsense", "sin(5)"),
        (",", "Nonsense", "Unfinished"),
        // in English it may be on the way to 5,000
        ("5,", "Unfinished", "5"),
        ("2^5,", "Unfinished", "2^5"),
        ("5+3,", "Unfinished", "5 + 3"),
        ("1 234,", "Unfinished", "1234"),
        ("sin 5,", "Unfinished", "sin(5)"),
        // more is to come
        ("(5,", "Unfinished", "Unfinished"),
        ("log(2,", "Unfinished", "Unfinished"),
        ("log(2, ", "Unfinished", "Unfinished"),
        ("root(2,", "Unfinished", "Unfinished"),
        ("1,234,", "Unfinished", "Unfinished"),
        ("sin(5,", "Unfinished", "Unfinished"),
        ("log(5,", "Unfinished", "Unfinished"),
        ("log(2; 5,", "Unfinished", "Unfinished"),
        ("log(2; 1,234,", "Unfinished", "Unfinished"),
    ]);
    // among arguments a comma beside no digit separates, and here it separates nothing
    each(
        &["log(,5)", "log(2,,5)", "log(2; ,5)", "log(5,)", "5, +3", "1, 5", "5, 3", "x,5", "1,2,", "log(2; 1,5,"],
        "Nonsense",
    );
}

#[test]
fn arguments() {
    by_language(&[
        ("log(2, 5)", "log_2(5)", "log_2(5)"),
        ("log(2 ,5)", "log_2(5)", "log_2(5)"),
        ("log(x,5)", "log(x; 5)", "log(x; 5)"),
        ("log(2,x)", "log_2(x)", "log_2(x)"),
        // one separator is enough, so the other comma belongs to a number
        ("log(2,5; 3)", "log_2.5(3)", "log_2.5(3)"),
        ("log(1,234; 3)", "log_1234(3)", "log_1.234(3)"),
        ("log(2, 1,5)", "log_2(1.5)", "log_2(1.5)"),
        ("log(2, 1,234)", "log_2(1234)", "log_2(1.234)"),
        ("log(x,1,234)", "log(x; 1234)", "log(x; 1.234)"),
        ("root(5; 3,2)", "root(5; 3.2)", "root(5; 3.2)"),
        ("root(5, 3,2)", "root(5; 3.2)", "root(5; 3.2)"),
        ("log(1,234)", "log(1234)", "log(1.234)"),
        ("log(1,000)", "log(1000)", "log(1.000)"),
        ("log(2+3,32)", "log(2 + 3; 32)", "log(2 + 3.32)"),
        ("root(2+3,32)", "root(2 + 3; 32)", "root(2 + 3; 32)"),
        ("log(1 234,5)", "log_1234(5)", "log(1234.5)"),
        ("gyök(5,3)", "root(5; 3)", "√5.3"),
        // a comma in an inner bracket is no concern of the function outside
        ("log((1,234); 2)", "log_1234(2)", "log_1.234(2)"),
        ("log((2,8))", "log(2.8)", "log(2.8)"),
        ("log(|2,8|)", "log(|2.8|)", "log(|2.8|)"),
        ("root((5,5),2)", "root(5.5; 2)", "root(5.5; 2)"),
        ("root(5,root(6,7))", "root(5; root(6; 7))", "root(5; root(6; 7))"),
        ("log(root(5,6),7)", "log(root(5; 6); 7)", "log(root(5; 6); 7)"),
        ("log(root(5,6))", "log(root(5; 6))", "log(root(5; 6))"),
        // a mark used twice groups, so nothing separates
        ("log(1,234,567)", "log(1234567)", "log(1234567)"),
        ("log(1.234.567)", "log(1234567)", "log(1234567)"),
        ("log(1,234,567.8)", "log(1234567.8)", "log(1234567.8)"),
        ("log(1,234,567+2,8)", "log(1234567 + 2; 8)", "log(1234567 + 2.8)"),
        // only one reading is left when the marks cannot belong to one number
        ("log(2,1.5)", "log_2(1.5)", "Nonsense"),
        ("log(1.5,2)", "log_1.5(2)", "Nonsense"),
        ("root(5,3.2)", "root(5; 3.2)", "root(5; 3.2)"),
        ("root(5,234.5)", "root(5; 234.5)", "root(5; 234.5)"),
        // 2234.5, or 2 and 234.5
        ("log(2,234.5)", "Nonsense", "log(2234.5)"),
        ("log(1.234,5)", "Nonsense", "log(1234.5)"),
        // either comma could separate
        ("log(2,8+1,5)", "Nonsense", "log(2.8 + 1.5)"),
        ("root(2,8+1,5)", "Nonsense", "Nonsense"),
    ]);
    each(
        &[
            "root(5)",
            "root 5",
            "root(5,1,234)",
            "root(1,234,567)",
            "sin(1; 2)",
            "sin(1, 2)",
            "log(1; 2; 3)",
            "log(1, 2, 3)",
            "(1; 2)",
            "1; 2",
            "sin()",
            "log(;2)",
            "log(2;)",
        ],
        "Nonsense",
    );
}

#[test]
fn a_group_half_typed() {
    // more digits are to come, so nothing is wrong yet
    each(
        &[
            "1 2", "1 23", "12 34", "1 234 5", "1 234 56", "1,234,5", "1,234,56", "1.234.5", "1.234.56", "0.123 4",
            "2^3 4", "√2 3", "log(1 2",
        ],
        "Unfinished",
    );
    // no further digit helps here
    each(
        &[
            "1 2 3",
            "1 2 ",
            "1 2+3",
            "(1 2)",
            "0 1",
            "1234 5",
            "0.5 1",
            "1,23,4",
            "0,123,4",
            "1234,567,8",
            "1\t2",
            "1, 2",
            "1,234,56 ",
        ],
        "Nonsense",
    );
}

#[test]
fn an_argument_never_starts_with_a_needless_zero() {
    by_language(&[
        ("log(10,050)", "log(10050)", "log(10.050)"),
        ("log(2,0.5)", "log_2(0.5)", "Nonsense"),
        ("log(2,0)", "log_2(0)", "log(2.0)"),
        ("log(2,05)", "log(2.05)", "log(2.05)"),
        ("log(0,050)", "log(0.050)", "log(0.050)"),
        ("log(1,000.5)", "log(1000.5)", "log(1000.5)"),
        ("log(1,000+2,8)", "log(1000 + 2; 8)", "log(1.000 + 2.8)"),
        ("log(1,000; 3)", "log_1000(3)", "log_1.000(3)"),
        ("log(1,000,000)", "log(1000000)", "log(1000000)"),
        ("gyök(1,000)", "√1000", "√1.000"),
        // one number, where two are needed
        ("root(5,032)", "Nonsense", "Nonsense"),
        ("root(5,032; 2)", "root(5032; 2)", "root(5.032; 2)"),
    ]);
}

#[test]
fn a_base_stuck_to_log() {
    all(&[
        ("log2(8)", "log_2(8)"),
        ("log2 8", "log_2(8)"),
        ("log_2(8)", "log_2(8)"),
        ("log_2 8", "log_2(8)"),
        ("log₂8", "log_2(8)"),
        ("log₂(8)", "log_2(8)"),
        ("log₁₀ 100", "log_10(100)"),
        ("log10(100)", "log_10(100)"),
        ("LOG10(100)", "log_10(100)"),
        ("log2 100", "log_2(100)"),
        ("log2.5(8)", "log_2.5(8)"),
        ("log2x", "log_2(x)"),
        ("log2 8x+1", "log_2(8 x) + 1"),
        ("log2(8)x", "log_2(8) x"),
        ("log2(8)^2", "log_2(8)^2"),
        ("log₂² 8", "log_2(8)^2"),
        ("log_2^2 8", "log_2(8)^2"),
        ("log2 log2 16", "log_2(log_2(16))"),
        ("log2|x|", "log_2(|x|)"),
        ("log_2 -x", "log_2(−x)"),
        ("log2 0.5", "log_2(0.5)"),
        ("log2(∫x)", "log_2(integrate)"),
        // no argument follows, so the number is the argument
        ("log2", "log(2)"),
        ("log2+1", "log(2) + 1"),
        ("log2 -1", "log(2) − 1"),
        ("(log2)", "log(2)"),
        ("|log2|", "|log(2)|"),
        ("log2 mod 3", "log(2) mod 3"),
        ("log2^3", "log(2^3)"),
        ("log10 000", "log(10000)"),
        // nothing is stuck
        ("log 2(8)", "log(2 × 8)"),
        ("log(2)(8)", "log(2) × 8"),
        // these have a base of their own, or none
        ("lg100", "log(100)"),
        ("ln2", "ln(2)"),
    ]);
    by_language(&[
        ("log2(1,234)", "log_2(1234)", "log_2(1.234)"),
        ("log2(8,5)", "log_2(8.5)", "log_2(8.5)"),
        ("log2,5", "log(2.5)", "log(2.5)"),
        ("log(log2,8)", "log(log(2); 8)", "log(log(2.8))"),
    ]);
    each(
        &[
            "log2(8; 3)",
            "log2(8, 3)",
            "log_2+1",
            "log_+1",
            "log_ 2 8",
            "log_x(8)",
            "x_2",
            "x₂",
            "log_2)",
            "lg(2; 5)",
            "log_2e3(8)",
        ],
        "Nonsense",
    );
    each(&["log_", "log_2", "log₂", "log2(", "log2(8", "log2 8+", "log₂²"], "Unfinished");
}

#[test]
fn powers_of_ten() {
    all(&[
        ("6e23", "6 × 10^23"),
        ("6E23", "6 × 10^23"),
        ("6.02e23", "6.02 × 10^23"),
        ("2e-3", "2 × 10^(−3)"),
        ("2e+3", "2 × 10^3"),
        ("1e-05", "1 × 10^(−5)"),
        (".5e3", "0.5 × 10^3"),
        ("1 234e5", "1234 × 10^5"),
        ("６ｅ２３", "6 × 10^23"),
        // one value, whatever stands beside it
        ("2e3^2", "(2 × 10^3)^2"),
        ("2^1e3", "2^(1 × 10^3)"),
        ("1/2e3", "1 ÷ (2 × 10^3)"),
        ("-2e3", "−(2 × 10^3)"),
        ("√2e4", "√(2 × 10^4)"),
        ("2e3!", "(2 × 10^3)!"),
        ("2e3x", "2 × 10^3 x"),
        ("x2e3", "x × (2 × 10^3)"),
        ("sin 1e3", "sin(1 × 10^3)"),
        ("2e-3-1", "2 × 10^(−3) − 1"),
        ("log2e3", "log(2 × 10^3)"),
        // the minus of the page's own key, or a space: e is the number
        ("2e−3", "2 e − 3"),
        ("2e–3", "2 e − 3"),
        ("2 e-3", "2 e − 3"),
        ("2e -3", "2 e − 3"),
        ("2e- 3", "2 e − 3"),
        ("2e + 3", "2 e + 3"),
        ("2 e3", "2 e × 3"),
        ("2e", "2 e"),
        ("2e-x", "2 e − x"),
        ("2e-e", "2 e − e"),
        ("e-3", "e − 3"),
        ("e3", "e × 3"),
        ("2x-3", "2 x − 3"),
    ]);
    by_language(&[
        ("1,234e5", "1234 × 10^5", "1.234 × 10^5"),
        ("log(8,2e3)", "log_8(2 × 10^3)", "log(8.2 × 10^3)"),
        // a decimal mark in the power, or two numbers
        ("log(6e2,5)", "log(6 × 10^2; 5)", "Nonsense"),
        ("root(6e2,5)", "root(6 × 10^2; 5)", "root(6 × 10^2; 5)"),
    ]);
    each(&["2e3.5", "2e-3.5", "2e3,5", "2e3 5+1", "2e3e4", "2e3e-4"], "Nonsense");
    each(&["2e-", "2e+", "2e−"], "Unfinished");
}

/// The keyboard's minus differs from the real one only in a power of ten.
#[test]
fn both_minus_signs() {
    for entry in
        ["-2", "3-2", "3--2", "2^-1", "sin -x", "sin^-1 x", "2e -3", "|-3|", "x=-2", "(-8)^(1/3)", "log(2; -1)"]
    {
        assert_eq!(done(entry), done(&entry.replace('-', "−")), "{entry}");
    }
    assert_ne!(done("2e-3"), done("2e−3"));
    // written with spaces, so that the number e stays what it is
    for entry in ["2e−3", "2e + 3", "5 E−3", "2 e3"] {
        let e = done(entry);
        for locale in [Locale::En, Locale::Hu] {
            assert_eq!(read(&write(&e, locale), locale), read(entry, locale), "{entry}");
            assert_eq!(read(&write_link(&e), locale), read(entry, locale), "{entry}");
            // and with the other minus
            assert_eq!(read(&write(&e, locale).replace('−', "-"), locale), read(entry, locale), "{entry}");
        }
    }
}

#[test]
fn a_letter_stuck_to_a_function() {
    all(&[
        ("sinx", "sin(x)"),
        ("lnx", "ln(x)"),
        ("logx", "log(x)"),
        ("sinπ", "sin(π)"),
        ("sinpi", "sin(π)"),
        ("lne", "ln(e)"),
        ("cosα", "cos(α)"),
        ("sinhx", "sinh(x)"),
        ("arctgx", "atan(x)"),
        ("cotx", "cot(x)"),
        ("sqrtx", "√x"),
        ("gyökx", "√x"),
        ("2sinx cosx", "2 sin(x) cos(x)"),
        ("sinx^2", "sin(x^2)"),
        ("sinx/2", "sin(x) ÷ 2"),
        ("SinX", "sin(X)"),
        // the longest known word comes first
        ("sinh 1", "sinh(1)"),
    ]);
    all(&[
        ("lgx", "log(x)"),
        ("tgx", "tan(x)"),
        ("lnpi", "ln(π)"),
        ("lnπ", "ln(π)"),
        ("sinc", "sin(c)"),
        ("lnE", "ln(E)"),
        ("sinx y", "sin(x y)"),
        ("sinπ x", "sin(π x)"),
    ]);
    each(&["sinxy", "2sinxcosx", "xsin(x)", "sinpix", "rootx", "gcdx", "sinñ", "pix"], "Nonsense");
    // the shortest names would turn words into functions
    each(&["the", "she", "che", "thx", "shx", "chπ", "thpi"], "Nonsense");
    // so would e
    each(
        &["sine", "sine(30)", "SINE(30)", "loge(5)", "loge", "tane", "lge", "expe", "cose+1", "cose(1)", "cose "],
        "Nonsense",
    );
    each(&["cose", "2+cose"], "Unfinished");
    // more follows, so it is the name of something else
    each(&["sinc(1)", "sinx(3)", "sinx (3)", "sinc[1]", "sinπ(3)", "sinx2", "sinπ2", "logb(8)"], "Nonsense");
}

#[test]
fn cotangent_secant_cosecant() {
    all(&[
        ("cot x", "cot(x)"),
        ("ctg x", "cot(x)"),
        ("cotg(x)", "cot(x)"),
        ("sec x", "sec(x)"),
        ("csc x", "csc(x)"),
        ("cosec x", "csc(x)"),
        ("cot² x", "cot(x)^2"),
        ("2cot x sec x", "2 cot(x) sec(x)"),
        // the inverse functions, as after sin
        ("cot⁻¹ x", "acot"),
        ("2+sec^-1 x", "2 + asec"),
        ("csc^(-1)(x)", "acsc"),
        ("cot(x)^-1", "cot(x)^(−1)"),
    ]);
    assert_eq!(done("cot x"), Expr::Call(Func::Cot, vec![Expr::Var('x')]));
    assert_eq!(done("sec x"), Expr::Call(Func::Sec, vec![Expr::Var('x')]));
    assert_eq!(done("csc x"), Expr::Call(Func::Csc, vec![Expr::Var('x')]));
}

/// While something is being typed, nothing on the way to it may be called nonsense.
#[test]
fn every_beginning_of_what_is_typed() {
    let both = [
        "log2(8)",
        "log2 8",
        "log_2(8)",
        "log₂8",
        "log₁₀(100)",
        "log10(100)",
        "6e23",
        "6.02E+23",
        "2e-3",
        "2e−3",
        "1e-05",
        "1,234,567",
        "1.234.567",
        "1 234 567,5",
        "12 345.678 901",
        "1,234.56",
        "1.234,56",
        "1 234 567+1",
        "log(1,000)",
        "log(2; 1,5)",
        "root(3,8)",
        "root(5; 3,2)",
        "2sinx cosx",
        "sinpi",
        "lnx",
        "cosec x",
        "cotg x",
        "sin^2 100",
        "sin⁻¹ x",
        "∛8",
        "|x|-|y|",
        "2+2=4",
        "gyök(5; 2)",
        "arctg x",
        "floor(2.5)",
        "kerekítsd 2,5",
        "binom(5; 2)",
        "nCr(5; 2)",
        "max(1; 2)",
        "oldd meg x^2=2",
        "bizonyítsd euler",
        "integrate x^2",
        "d/dx x^2",
        "5!",
        "30°",
        "x²y³",
        "log_2.5(8)",
        "log(1,250)",
        "log(1,234.5)",
        "1/2x",
        "7 mod 2x",
        "sin π/6",
        "cos 2π/3 + 1",
        "sin pi / 12",
        "sin π/6 cos π/3",
        "tg π/4 arctg x",
        "3x4",
        "3 x 4",
        "6.02x10^23",
        "10%3",
        "10 % 3",
        "5 % - 3",
        "20% of 50",
        "20%of 50",
        "[2+3]*4",
        "{1+2}",
        "sin[2(x+1)]",
        "log{2; 8}",
        "mod(7;3)",
        "mod (7, 3)",
        "10 mod 3",
        "1<2",
        "2>=1",
        "3≠4",
        "1<=2",
        "1<>2",
        "5!=120",
        "sign(-3)",
        "cosec(30)",
        "gyo\u{308}k 2",
        "sin π/2.5",
        "sin π/n cos π/n",
        "sin π/6 x 2",
        "sin π/6x2",
        "(1+2)x3",
        "πx3",
        "3X4",
        "5% x 3",
        "5x2+3x4",
        "2x3x4",
        "10 % (3)",
    ];
    for entry in both {
        for locale in [Locale::En, Locale::Hu] {
            for end in (0..=entry.len()).filter(|end| entry.is_char_boundary(*end)) {
                let got = read(&entry[..end], locale);
                assert!(
                    matches!(got, Read::Done(_) | Read::Unfinished),
                    "{locale:?}: {:?} of {entry:?} is {got:?}",
                    &entry[..end]
                );
            }
            assert!(matches!(read(entry, locale), Read::Done(_)), "{entry}");
        }
    }
}

#[test]
fn a_product_after_a_division() {
    all(&[
        ("1/2π", "1 ÷ 2 × π"),
        ("a/b*c", "a ÷ b × c"),
        ("7 mod 2x", "7 mod 2 × x"),
        ("1/2 sin x", "1 ÷ 2 × sin(x)"),
        ("1/2√3", "1 ÷ 2 × √3"),
        ("2x/3y z", "2 x ÷ 3 × y × z"),
        ("1/2 ∫x", "1 ÷ 2 × integrate"),
        // the sum starts a new product
        ("1/2+3x", "1 ÷ 2 + 3 x"),
        ("1/2-3x/4y", "1 ÷ 2 − 3 x ÷ 4 × y"),
        ("1/(2x)", "1 ÷ (2 x)"),
        ("(1/2x)^2", "(1 ÷ 2 × x)^2"),
        ("2^(1/2)x", "2^(1 ÷ 2) x"),
    ]);
}

#[test]
fn angles_with_pi() {
    all(&[
        ("sin π/6", "sin(π ÷ 6)"),
        ("cos 2π/3", "cos(2 π ÷ 3)"),
        ("sin pi / 2", "sin(π ÷ 2)"),
        ("sin π/2.", "sin(π ÷ 2)"),
        ("sinπ/6", "sin(π ÷ 6)"),
        ("sinpi/6", "sin(π ÷ 6)"),
        ("tg π/4", "tan(π ÷ 4)"),
        ("cot π/4 + sec π/4 + csc π/4", "cot(π ÷ 4) + sec(π ÷ 4) + csc(π ÷ 4)"),
        ("sin -π/6", "sin(−π ÷ 6)"),
        ("sin -2π/3", "sin(−2 π ÷ 3)"),
        ("sin xπ/6", "sin(x π ÷ 6)"),
        ("sin² π/6", "sin(π ÷ 6)^2"),
        ("sin^2 π/6", "sin(π ÷ 6)^2"),
        ("ln sin π/6", "ln(sin(π ÷ 6))"),
        ("sin cos π/3", "sin(cos(π ÷ 3))"),
        ("2 sin π/6 cos π/3", "2 sin(π ÷ 6) cos(π ÷ 3)"),
        ("sin π/6 × 2", "sin(π ÷ 6) × 2"),
        ("sin π/6 / 2", "sin(π ÷ 6) ÷ 2"),
        ("sin π/6 mod 2", "sin(π ÷ 6) mod 2"),
        ("sin π/6 = 1/2", "sin(π ÷ 6) = 1 ÷ 2"),
        ("|sin π/6|", "|sin(π ÷ 6)|"),
        ("root(sin π/6, 2)", "root(sin(π ÷ 6); 2)"),
        ("log(sin π/6; 2)", "log(sin(π ÷ 6); 2)"),
        ("sin π/2.5", "sin(π ÷ 2.5)"),
        ("sin π/.5", "sin(π ÷ 0.5)"),
        ("sin π/2e3", "sin(π ÷ (2 × 10^3))"),
        ("sin π/n", "sin(π ÷ n)"),
        ("cos 2π/n + 1", "cos(2 π ÷ n) + 1"),
        ("sin π/x", "sin(π ÷ x)"),
        ("sin π/e", "sin(π ÷ e)"),
        ("sin² π/n", "sin(π ÷ n)^2"),
        ("sin π/n cos π/n", "sin(π ÷ n) cos(π ÷ n)"),
        ("sin π/n / 2", "sin(π ÷ n) ÷ 2"),
        ("2^sin π/n", "2^sin(π ÷ n)"),
        ("sin π/6x2", "sin(π ÷ 6) × 2"),
        ("sin π/6 x 2", "sin(π ÷ 6) × 2"),
        ("sin π/d/dx x", "sin(π ÷ derivative)"),
        // no angle in π, or one in brackets
        ("sin x/2", "sin(x) ÷ 2"),
        ("sin 2/π", "sin(2) ÷ π"),
        ("sin(π)/6", "sin(π) ÷ 6"),
        ("sin π²/6", "sin(π^2) ÷ 6"),
        ("sin π", "sin(π)"),
        ("sin π × 2", "sin(π) × 2"),
        ("sin π mod 2", "sin(π) mod 2"),
        ("π/6", "π ÷ 6"),
        // these take no angle
        ("ln π/6", "ln(π) ÷ 6"),
        ("sinh π/6", "sinh(π) ÷ 6"),
        ("asin π/6", "asin(π) ÷ 6"),
        ("sin⁻¹ π/6", "asin(π) ÷ 6"),
        ("√π/6", "√π ÷ 6"),
    ]);
    // whether the rest belongs to the angle cannot be told
    each(
        &[
            "sin π/6x+1",
            "sin π/6 x 2x+1",
            "sin π/6xy",
            "sin π/6π",
            "sin π/6√3",
            "sin π/6(2)",
            "sin π/6^2",
            "sin π/6²",
            "sin π/6!",
            "sin π/6°",
            "sin π/6%",
            "sin π/2.5y",
            "sin π/n^2",
            "sin π/n!",
            "sin π/n x",
            "sin π/nx2",
            "sin π/nm",
            "sin π/x2",
            "sin π/π",
            "sin π/cos y",
            "sin π/(2+1)",
            "sin π/√2",
            "sin π/-6",
        ],
        "Nonsense",
    );
    each(&["sin π/", "sin π / ", "sin π/1 0", "sin π/6 c", "sin π/6 co", "sin π/6+", "sin π/n c"], "Unfinished");
    // the x may still become "times"
    each(&["sin π/6x", "sin π/6 x", "sin π/6 x ", "sin π/6X"], "Unfinished");
}

#[test]
fn there_is_no_base_one() {
    by_language(&[
        ("log(1,250)", "log(1250)", "log(1.250)"),
        ("log(1,234.5)", "log(1234.5)", "log(1234.5)"),
        ("log(1,250+3)", "log(1250 + 3)", "log(1.250 + 3)"),
        ("log(1,5)", "log(1.5)", "log(1.5)"),
        ("gyök(1,250)", "√1250", "√1.250"),
        // the base is not 1 here
        ("log(2+1,250)", "log(2 + 1; 250)", "log(2 + 1.250)"),
        ("log(11,250)", "log_11(250)", "log(11.250)"),
        ("log(.1,250)", "log_0.1(250)", "Nonsense"),
        ("log(-1,250)", "log(−1; 250)", "log(−1.250)"),
        // the first root exists
        ("root(1,250)", "root(1; 250)", "root(1; 250)"),
    ]);
    // said with a separator that is nothing else, it is what it is
    all(&[("log(1; 5)", "log_1(5)"), ("log(1, 5)", "log_1(5)"), ("log_1(5)", "log_1(5)"), ("log1", "log(1)")]);
    each(&["log(1,2.5)", "log1(5)", "log1 5+1", "log1x"], "Nonsense");
}

#[test]
fn an_x_between_digits() {
    all(&[
        ("3x4", "3 × 4"),
        ("3 x 4", "3 × 4"),
        ("3x 4", "3 × 4"),
        ("3 x4", "3 × 4"),
        ("6.02x10^23", "6.02 × 10^23"),
        ("2x3x4", "2 × 3 × 4"),
        ("2x3y", "2 × 3 y"),
        ("1.0x10", "1.0 × 10"),
        ("10x10", "10 × 10"),
        ("0 x 10", "0 × 10"),
        ("2^3x4", "2^3 × 4"),
        ("2e3x4", "2 × 10^3 × 4"),
        ("√2x3", "√2 × 3"),
        ("sin 2x3", "sin(2) × 3"),
        ("log2x3", "log(2) × 3"),
        ("３ｘ４", "3 × 4"),
        ("3X4", "3 × 4"),
        ("(1+2)x3", "(1 + 2) × 3"),
        ("[1+2] x 3", "(1 + 2) × 3"),
        ("sin(y)x3", "sin(y) × 3"),
        ("|y|x3", "|y| × 3"),
        ("πx3", "π × 3"),
        ("pi x 3", "π × 3"),
        ("2ex3", "2 e × 3"),
        ("5!x3", "5! × 3"),
        ("5%x3", "5% × 3"),
        ("5% x 3", "5% × 3"),
        ("30°x3", "30° × 3"),
        ("10²x3", "10^2 × 3"),
        ("2x3X4", "2 × 3 × 4"),
        ("log2X3", "log(2) × 3"),
        ("exp(1)x3", "exp(1) × 3"),
        ("5x2+∫x", "5 × 2 + integrate"),
        // the quantity
        ("3x", "3 x"),
        ("3X", "3 X"),
        ("(1+2)x", "(1 + 2) x"),
        ("x+3x", "x + 3 x"),
        ("sin²x3", "sin(x × 3)^2"),
        ("x4", "x × 4"),
        ("3x+4", "3 x + 4"),
        ("3xy", "3 x y"),
        ("3x(4)", "3 x × 4"),
        ("sin x4", "sin(x × 4)"),
        ("log₂ x4", "log_2(x × 4)"),
    ]);
    // either could be meant
    each(&["3x.5", "x²x3", "yx3", "y x 3", "yX3", "2yx3", "log_2x3", "sin^2x3"], "Nonsense");
    // 5x²+3x+1 without its raised 2: one x is a quantity, so the other may be too
    each(
        &[
            "5x2+3x+1", "3x+5x2", "x=3x4", "5x2=x", "x2+3x4", "3x4y+x", "5x2+x", "5x2+yx", "5X2+3x+1", "3x4 sinx",
            "x(1+2)x3",
        ],
        "Nonsense",
    );
    // or it is on the way to 5 × 2 + 3 × 4
    each(&["5x2+3x", "5x2+3x ", "5x2+(1+2)x", "2x3x", "5X2+3x"], "Unfinished");
}

#[test]
fn notation_of_programmers() {
    each(
        &[
            "0x10",
            "0X1A",
            "0xFF",
            "0xF",
            "0b101",
            "0B1",
            "0o17",
            "5+0x10",
            "exp2(3)",
            "atan2(1,2)",
            "atan2(1; 2)",
            "log1p(5)",
            "expm1(5)",
            "sin2(3)",
            "sin2 (3)",
            "sin2[3]",
            "sin2.5(3)",
            "ln2(8)",
            "lg2(8)",
            "sqrt2(3)",
            "7//2",
            "5%%3",
            "5 %% 3",
            "5% % 3",
            "2==2",
            "2=>1",
            "2=<1",
            "1<<2",
            "1_000",
        ],
        "Nonsense",
    );
    // a number may be stuck to a name when no bracket follows
    all(&[
        ("sin2x", "sin(2 x)"),
        ("sin30°", "sin(30°)"),
        ("exp2", "exp(2)"),
        ("sqrt2", "√2"),
        ("√2(3)", "√2 × 3"),
        ("sin 2(3)", "sin(2 × 3)"),
        ("0x", "0 x"),
        ("0b", "0 b"),
        ("0y1", "0 y × 1"),
    ]);
}

#[test]
fn percent_and_remainder() {
    all(&[
        ("10%3", "10 mod 3"),
        ("10 % 3", "10 mod 3"),
        ("x%y", "x mod y"),
        ("10 % (3)", "10 mod 3"),
        ("10 % √9", "10 mod √9"),
        ("5 % |x|", "5 mod |x|"),
        ("2^10%3", "2^10 mod 3"),
        ("100+10%3", "100 + 10 mod 3"),
        ("10%3%2", "10 mod 3 mod 2"),
        ("5!%3", "5! mod 3"),
        // a sign after it is an operator
        ("5 % - 3", "5% − 3"),
        ("5%-3", "5% − 3"),
        ("5%+3", "5% + 3"),
        ("5%*3", "5% × 3"),
        ("5% mod 3", "5% mod 3"),
        ("5 %", "5%"),
        ("5%!", "(5%)!"),
        ("|5%|", "|5%|"),
        ("|5%|x", "|5%| x"),
        // stuck to its number only, it is a percent
        ("20% x", "20% x"),
        ("20% (1+2)", "20% × (1 + 2)"),
        ("20% of 50", "20% × 50"),
        ("20%of 50", "20% × 50"),
        ("20% OF x", "20% x"),
        ("(20%) of 50", "20% × 50"),
        ("100-20% of 50", "100 − 20% × 50"),
    ]);
    each(&["20% 50", "20% .5", "20 %50", "20 %x", "20 of 50", "x of y", "of", "of 50", "20% of+3"], "Nonsense");
    // a remainder, or a share of what is in the bracket
    each(&["20%(50)", "20%[50]", "20%{50}", "20%(", "x%(y+1)", "20%|x|"], "Nonsense");
    each(&["20% of", "20% of ", "10 % ("], "Unfinished");
}

/// As a whole term after `+` or `−` a percentage is one of what stands before, and alone in brackets, whatever their kind, a number of its own: then
/// it is written in brackets. Everywhere else it is a number anyway, and has brackets only where `5!` would have them: `3 × 10%`, but `(10%)^2`.
#[test]
fn brackets_around_a_percentage_stay_where_they_mean_something() {
    all(&[
        ("100+(10%)", "100 + (10%)"),
        ("100-(10%)", "100 − (10%)"),
        ("100 + ( 10 % ) ", "100 + (10%)"),
        ("100+[10%]", "100 + (10%)"),
        ("100-{10%}", "100 − (10%)"),
        ("50+((10%))", "50 + (10%)"),
        ("50+[{(10%)}]", "50 + (10%)"),
        ("100+(+10%)", "100 + (10%)"),
        ("100+(10%)+(5%)-5%", "100 + (10%) + (5%) − 5%"),
        ("100+((1+2)%)", "100 + ((1 + 2)%)"),
        ("100+((10%)%)", "100 + ((10%)%)"),
        ("|100+(10%)|", "|100 + (10%)|"),
        ("root(2; 100+(10%))", "root(2; 100 + (10%))"),
        ("100+(10%)=100", "100 + (10%) = 100"),
        // a sign before the bracket is a sign of the number
        ("100+-(10%)", "100 + (−10%)"),
        ("100-(-(10%))", "100 − (−10%)"),
        ("100+-(-10%)", "100 + (−(−10%))"),
        // it belongs to the percentage of what is in the bracket
        ("100+(10)%", "100 + 10%"),
        ("100+(10%)%", "100 + (10%)%"),
        ("100+-(10%)%", "100 + −(10%)%"),
        // these mean nothing, and go
        ("(10%)", "10%"),
        ("(10%)+100", "10% + 100"),
        ("3*(10%)", "3 × 10%"),
        ("100+(10%)*3", "100 + 10% × 3"),
        ("100+3*(10%)", "100 + 3 × 10%"),
        ("100+(10%)/3", "100 + 10% ÷ 3"),
        ("100+(10%) of 50", "100 + 10% × 50"),
        ("100+(10%)x", "100 + 10% x"),
        // these stay for other reasons
        ("100+(10%)^2", "100 + (10%)^2"),
        ("100+(10%)!", "100 + (10%)!"),
        ("100+|10%|", "100 + |10%|"),
        ("100+(5%+5%)", "100 + (5% + 5%)"),
        ("100+(5%+(5%))", "100 + (5% + (5%))"),
        ("sin(10%)", "sin(10%)"),
    ]);
    by_language(&[("100+(1,250%)", "100 + (1250%)", "100 + (1.250%)")]);
    each(&["100+(10%", "100+(", "100+[(10%)"], "Unfinished");
}

#[test]
fn other_brackets() {
    all(&[
        ("[2+3]*4", "(2 + 3) × 4"),
        ("{1+2}*3", "(1 + 2) × 3"),
        ("{1+2}", "1 + 2"),
        ("2[3{4+(5)}]", "2 × (3 × (4 + 5))"),
        ("sin[x]y", "sin(x) y"),
        ("log[2; 8]", "log_2(8)"),
        ("log_2{8}", "log_2(8)"),
        ("[(1+2)]^2", "(1 + 2)^2"),
        ("|[x]|", "|x|"),
        ("［2+3］4", "(2 + 3) × 4"),
    ]);
    by_language(&[("root[5,3]", "root(5; 3)", "root(5; 3)"), ("log{2,8}", "log_2(8)", "log(2.8)")]);
    each(
        &["(1]", "[1)", "{1]", "[1}", "([1)]", "sin[x)", "sin(x]", "[]", "[1;2]", "{1,2,3}", "|[x|]", "]"],
        "Nonsense",
    );
    each(&["[", "{1", "[(1)", "sin[", "sin[x"], "Unfinished");
}

#[test]
fn remainder_as_a_function() {
    all(&[
        ("mod(7;3)", "7 mod 3"),
        ("mod(7,3)", "7 mod 3"),
        ("mod (7, 3)", "7 mod 3"),
        ("mod(-7; 3)", "−7 mod 3"),
        ("mod(1+2; 3+4)", "(1 + 2) mod (3 + 4)"),
        ("mod(7;3)^2", "(7 mod 3)^2"),
        ("2mod(7;3)", "Nonsense"),
        ("2+mod(7;3)", "2 + 7 mod 3"),
        ("2*mod(7;3)", "2 × (7 mod 3)"),
        ("mod(mod(9;5);3)", "9 mod 5 mod 3"),
        ("mod(9;mod(5;3))", "9 mod (5 mod 3)"),
        ("sin mod(7;3)", "sin(7 mod 3)"),
        ("mod(7;∫x)", "7 mod integrate"),
        ("mod(∫x;3)", "integrate"),
        ("7 mod (3)", "7 mod 3"),
    ]);
    each(&["mod(7)", "mod(7;3;2)", "mod 7", "mod^2(7;3)", "mod²(7;3)", "mod;", "modx"], "Nonsense");
    each(&["mod", "mod ", "mod(", "mod(7;"], "Unfinished");
}

#[test]
fn relations() {
    all(&[
        ("1<2", "1 < 2"),
        ("2>=1", "2 ≥ 1"),
        ("2≥1", "2 ≥ 1"),
        ("3≠4", "3 ≠ 4"),
        ("3=\u{338}4", "3 ≠ 4"),
        ("1<=2", "1 ≤ 2"),
        ("1≤2", "1 ≤ 2"),
        ("1<>2", "1 ≠ 2"),
        ("2 > 1", "2 > 1"),
        ("2=2", "2 = 2"),
        ("1<-2", "1 < −2"),
        ("1>+2", "1 > 2"),
        // the factorial, never "not equal"
        ("5!=120", "5! = 120"),
        ("x!=3", "x! = 3"),
        ("5!<=120", "5! ≤ 120"),
        ("2+3<2*3", "2 + 3 < 2 × 3"),
        ("sin x<1/2", "sin(x) < 1 ÷ 2"),
    ]);
    let power = |base, exponent| Expr::Bin(Op::Pow, Box::new(base), Box::new(exponent));
    assert_eq!(done("2^3^4"), power(done("2"), power(done("3"), done("4"))));
    assert_eq!(done("1<2"), Expr::Rel(Rel::Lt, Box::new(done("1")), Box::new(done("2"))));
    assert_ne!(done("1<2"), done("1>2"));
    each(&["1<x<2", "1=2<3", "(1<2)", "sin(1<2)", "<2", "1< =2", "1><2", "1<=>2", "1<2;3", "[1≤2]"], "Nonsense");
    each(&["1<", "1<=", "1<>", "1>=", "1≠", "1≤ "], "Unfinished");
}

/// Files and old documents keep the accent as a character of its own.
#[test]
fn accents_as_separate_characters() {
    all(&[("gyo\u{308}k 2", "√2"), ("GYO\u{308}K 2", "√2"), ("ko\u{308}bgyo\u{308}k 8", "∛8")]);
    for (entry, word) in [
        ("bizonyi\u{301}tsd x", Word::Prove),
        ("hata\u{301}re\u{301}rte\u{301}k x", Word::Limit),
        ("o\u{308}sszeg k", Word::Sum),
        ("felso\u{30b} ege\u{301}szre\u{301}sz 2", Word::Ceil),
    ] {
        assert_eq!(done(entry), Expr::Later(word));
    }
    // what is no quantity in one piece is none in two
    each(&["é+1", "e\u{301}+1", "x\u{301}", "x\u{304}", "\u{301}", "2\u{308}", "<\u{338}2"], "Nonsense");
}

#[test]
fn stand_ins() {
    all(&[
        ("2·3", "2 × 3"),
        ("2•3", "2 × 3"),
        ("2✕3", "2 × 3"),
        ("6∶3", "6 ÷ 3"),
        ("2⋅3", "2 × 3"),
        ("6:3", "6 ÷ 3"),
        ("6/3", "6 ÷ 3"),
        ("2**3", "2^3"),
        ("2⁻³", "2^(−3)"),
        ("x¹⁰", "x^10"),
        ("x²!", "(x^2)!"),
        ("2^x²", "2^x^2"),
        ("5!²", "(5!)^2"),
        ("ｓｉｎ（１）", "sin(1)"),
        ("30º", "30°"),
    ]);
}

#[test]
fn the_start_of_something() {
    each(
        &[
            "", " ", "2+", "(1", "sin", "√", "2^", "-", "(", "|", "|x", "sin(", "sin(1", "sin^", "sin^2", "sin²",
            "log(2;", "log(2,", "root(3", "root(3,", "root", "2+2=", "x⁻", "2(", "2 mod", "5*", "∛", "int", "2 bizony",
            "old", "gyö", "|(x|",
        ],
        "Unfinished",
    );
}

#[test]
fn not_mathematics() {
    each(
        &[
            "2)", "×÷", "hello", "()", "(1]", "(|x)", "×2", "2++3", "2×÷3", "=5", "2==2", "1=1=1", "(1=1)", "²", "!",
            "%5", "√^2 x", "mod 3", "2 # 3", "2×+3", "sin^2+1", "sin+1", "x⁻y", "🙂", "\u{0}",
        ],
        "Nonsense",
    );
}

#[test]
fn words_not_acted_on_yet() {
    for (entry, word) in [
        ("prove euler", Word::Prove),
        ("bizonyítsd euler", Word::Prove),
        ("∫ x", Word::Integrate),
        ("integrate x^2 )(", Word::Integrate),
        ("integráld x", Word::Integrate),
        ("INTEGRÁLD x", Word::Integrate),
        ("integrald x", Word::Integrate),
        ("solve x=2", Word::Solve),
        ("oldd meg x=2", Word::Solve),
        ("d/dx x^2", Word::Derivative),
        ("derivative x", Word::Derivative),
        ("deriváld x", Word::Derivative),
        ("lim x", Word::Limit),
        ("határérték x", Word::Limit),
        ("∑ k", Word::Sum),
        ("összeg k", Word::Sum),
        ("∏ k", Word::Product),
        ("szorzat k", Word::Product),
        ("factor 12", Word::Factor),
        ("faktorizáld 12", Word::Factor),
        ("expand x", Word::Expand),
        ("fejtsd ki x", Word::Expand),
        ("simplify x", Word::Simplify),
        ("egyszerűsítsd x", Word::Simplify),
        ("gcd(12,18)", Word::Gcd),
        ("lnko(12,18)", Word::Gcd),
        ("lcm(12,18)", Word::Lcm),
        ("lkkt(12,18)", Word::Lcm),
        ("prime 7", Word::Prime),
        ("prím 7", Word::Prime),
        ("coth x", Word::Coth),
        ("cth x", Word::Coth),
        ("sech x", Word::Sech),
        ("csch x", Word::Csch),
        ("acot x", Word::Acot),
        ("arccot x", Word::Acot),
        ("arcctg x", Word::Acot),
        ("arcsec x", Word::Asec),
        ("arccsc x", Word::Acsc),
        ("floor(2.5)", Word::Floor),
        ("egészrész 2,5", Word::Floor),
        ("alsó egészrész 2,5", Word::Floor),
        ("ceil(2.5)", Word::Ceil),
        ("felső egészrész 2,5", Word::Ceil),
        ("round(2.5)", Word::Round),
        ("kerekítsd 2,5", Word::Round),
        ("min(1; 2)", Word::Min),
        ("max(1, 2)", Word::Max),
        ("sgn x", Word::Sign),
        ("sign(-3)", Word::Sign),
        ("Σ k", Word::Sum),
        ("Π k", Word::Product),
        ("szignum x", Word::Sign),
        ("gamma(5)", Word::Gamma),
        ("zeta(2)", Word::Zeta),
        ("zéta(2)", Word::Zeta),
        ("erf 1", Word::Erf),
        ("binom(5; 2)", Word::Binomial),
        ("ncr(5; 2)", Word::Binomial),
        ("nCr(5; 2)", Word::Binomial),
        ("nPr(5; 2)", Word::Permutations),
        ("det x", Word::Determinant),
        ("determináns x", Word::Determinant),
    ] {
        for locale in [Locale::En, Locale::Hu] {
            let e = read(entry, locale);
            assert_eq!(e, Read::Done(Expr::Later(word)), "{entry}");
            let Read::Done(e) = e else { unreachable!() };
            assert_eq!(read(&write(&e, locale), locale), Read::Done(Expr::Later(word)), "{word:?} in {locale:?}");
        }
    }
    assert_eq!(write(&Expr::Later(Word::Solve), Locale::Hu), "oldd meg");
    // what stands before the word is kept
    all(&[
        ("2+∫x", "2 + integrate"),
        ("(2+∫x)", "2 + integrate"),
        ("sin ∫x", "sin(integrate)"),
        ("2 gcd(4,6)", "2 gcd"),
        ("2Σ", "2 sum"),
        ("xΠ", "x product"),
    ]);
    // every function keeps the number of arguments it needs
    assert_eq!(done("root(∫x; 2)"), Expr::Later(Word::Integrate));
    assert_eq!(done("sin^2 ∫x"), Expr::Call(Func::Sin, vec![Expr::Later(Word::Integrate)]));
    // d ÷ (d x), when spaces say so
    all(&[("d / d x", "d ÷ d × x")]);
}

#[test]
fn shown_for_debugging() {
    assert_eq!(
        format!("{:?}", read("sin(x)-2.5!<|-π|", Locale::En)),
        "Done(Rel(Lt, Bin(Sub, Call(Sin, [Var('x')]), Fact(Num(Decimal { digits: \"25\", scale: 1 }))), Call(Abs, [Neg(Const(Pi))])))"
    );
    assert_eq!(format!("{:?}", done("root(x%; y°)")), "Call(Root, [Percent(Var('x')), Degree(Var('y'))])");
    assert_eq!(format!("{:?}", done("∫x")), "Later(Integrate)");
}

#[test]
fn hungarian_notation() {
    for (typed, understood) in [
        ("1.234,5+1", "1234,5 + 1"),
        ("log(2,5; 3)", "log_2,5(3)"),
        ("root(5; 2.5)", "gyök(5; 2,5)"),
        ("log(2.5; 8)", "log_2,5(8)"),
        ("root(5; log(2.5; 0.5))", "gyök(5; log_2,5(0,5))"),
        ("log(x; 8)", "log(x; 8)"),
        ("root(3; 8)", "∛8"),
        ("sin(0.5)", "sin(0,5)"),
        ("7 mod 3", "7 mod 3"),
        ("prove x", "bizonyítsd"),
    ] {
        let e = done(typed);
        assert_eq!(write(&e, Locale::Hu), understood);
        assert_eq!(read(understood, Locale::Hu), Read::Done(e), "{understood}");
    }
}
