//! Whatever is written reads back as the same thing.

mod common;

use common::Dice;
use lang::{Const, Decimal, Expr, Func, Locale, Op, Read, Rel, Word, read, write, write_link};

const FUNCS: [Func; 21] = [
    Func::Sqrt,
    Func::Root,
    Func::Abs,
    Func::Exp,
    Func::Ln,
    Func::Log,
    Func::Sin,
    Func::Cos,
    Func::Tan,
    Func::Asin,
    Func::Acos,
    Func::Atan,
    Func::Sinh,
    Func::Cosh,
    Func::Tanh,
    Func::Asinh,
    Func::Acosh,
    Func::Atanh,
    Func::Cot,
    Func::Sec,
    Func::Csc,
];

fn number(dice: &mut Dice) -> Expr {
    let len = if dice.below(20) == 0 { 30 } else { 1 + dice.below(5) };
    let digits: String = (0..len).map(|_| (b'0' + dice.below(10) as u8) as char).collect();
    let digits = match digits.trim_start_matches('0') {
        "" => "0",
        rest => rest,
    };
    Expr::Num(Decimal { digits: digits.into(), scale: if dice.below(2) == 0 { 0 } else { dice.below(7) as u32 } })
}

/// Any tree that an entry can mean, at most `depth` levels deep.
fn tree(dice: &mut Dice, depth: usize) -> Expr {
    if depth == 0 || dice.below(6) == 0 {
        return match dice.below(8) {
            0 => Expr::Const(Const::Pi),
            1 => Expr::Const(Const::E),
            2 | 3 => Expr::Var(*dice.pick(&['x', 'y', 'n', 'd', 'E', 'α', 'i', 's'])),
            _ => number(dice),
        };
    }
    let part = |dice: &mut Dice| Box::new(tree(dice, depth - 1));
    match dice.below(16) {
        0 | 1 => Expr::Neg(part(dice)),
        2 => {
            let signs = 1 + dice.below(6) / 4 + dice.below(6) / 4;
            Expr::Fact((1..signs).fold(part(dice), |x, _| Box::new(Expr::Row(x))))
        }
        3 => Expr::Percent(part(dice)),
        4 => Expr::Degree(part(dice)),
        5..=7 => {
            let func = *dice.pick(&FUNCS);
            let two = func == Func::Root || func == Func::Log && dice.below(2) == 0;
            Expr::Call(func, (0..1 + usize::from(two)).map(|_| *part(dice)).collect())
        }
        _ => {
            let op = *dice.pick(&[Op::Add, Op::Sub, Op::Mul, Op::Mul, Op::Div, Op::Pow, Op::Pow, Op::Mod]);
            let left = part(dice);
            Expr::Bin(op, left, Box::new(right_side(dice, op, depth - 1)))
        }
    }
}

/// What may stand after `op`: after `+` and `−` also a percentage of what stands before.
fn right_side(dice: &mut Dice, op: Op, depth: usize) -> Expr {
    let right = tree(dice, depth);
    if matches!(op, Op::Add | Op::Sub) && dice.below(6) == 0 { Expr::Share(Box::new(right)) } else { right }
}

/// A whole entry: a tree, sometimes a relation of two, sometimes ending in a word that is not acted on yet.
fn entry(dice: &mut Dice, depth: usize) -> Expr {
    match dice.below(10) {
        0 => {
            let rel = *dice.pick(&[Rel::Eq, Rel::Ne, Rel::Lt, Rel::Le, Rel::Gt, Rel::Ge]);
            Expr::Rel(rel, Box::new(tree(dice, depth)), Box::new(tree(dice, depth)))
        }
        1 => {
            let word = *dice.pick(&[Word::Prove, Word::Integrate, Word::Solve, Word::Ceil, Word::Gcd, Word::Binomial]);
            let op = *dice.pick(&[Op::Add, Op::Sub, Op::Mul, Op::Div, Op::Mod, Op::Pow]);
            Expr::Bin(op, Box::new(tree(dice, depth)), Box::new(Expr::Later(word)))
        }
        _ => tree(dice, depth),
    }
}

fn reads_back(e: Expr, seed: u64) {
    let notations =
        [(write(&e, Locale::En), Locale::En), (write(&e, Locale::Hu), Locale::Hu), (write_link(&e), Locale::Hu)];
    let meant = Read::Done(e);
    for (text, locale) in notations {
        let got = read(&text, locale);
        assert!(got == meant, "seed {seed}: {text}\nmeant {meant:?}\n  got {got:?}");
    }
}

fn trees(part: u64) {
    for seed in part * 25_000..(part + 1) * 25_000 {
        let mut dice = Dice::new(seed);
        let depth = 1 + dice.below(8);
        reads_back(entry(&mut dice, depth), seed);
    }
}

#[test]
fn random_trees_1() {
    trees(0);
}

#[test]
fn random_trees_2() {
    trees(1);
}

#[test]
fn random_trees_3() {
    trees(2);
}

#[test]
fn random_trees_4() {
    trees(3);
}

#[test]
fn long_chains() {
    for seed in 0..200 {
        let mut dice = Dice::new(seed);
        let mut e = tree(&mut dice, 2);
        for _ in 0..500 {
            // powers would need a bracket each
            let op = *dice.pick(&[Op::Add, Op::Sub, Op::Mul, Op::Div, Op::Mod]);
            let right = right_side(&mut dice, op, 1);
            if matches!(op, Op::Add | Op::Sub) || !matches!(e, Expr::Bin(Op::Add | Op::Sub, ..)) {
                e = Expr::Bin(op, Box::new(e), Box::new(right));
            }
        }
        reads_back(e, seed);
    }
}

/// The same entry with other brackets, each closed by its own kind.
fn with_other_brackets(text: &str, dice: &mut Dice) -> String {
    let mut open = vec![];
    text.chars()
        .map(|c| match c {
            '(' => {
                let (start, end) = *dice.pick(&[('(', ')'), ('[', ']'), ('{', '}')]);
                open.push(end);
                start
            }
            ')' => open.pop().unwrap(),
            c => c,
        })
        .collect()
}

#[test]
fn other_ways_to_type_what_is_written() {
    let mut remainders = 0;
    for seed in 0..20_000 {
        let mut dice = Dice::new(seed);
        let e = entry(&mut dice, 4);
        for locale in [Locale::En, Locale::Hu] {
            let text = write(&e, locale);
            let meant = read(&text, locale);
            let brackets = with_other_brackets(&text, &mut dice);
            assert!(read(&brackets, locale) == meant, "seed {seed}: {brackets}");
            let signs = text.replace(" ≤ ", "<=").replace(" ≥ ", ">=").replace(" ≠ ", "<>").replace('−', "-");
            assert!(read(&signs, locale) == meant, "seed {seed}: {signs}");
            // `5% % 3` and a bar after `%` could be read in two ways
            if text.contains(" mod ") && !text.contains("% mod ") && !text.contains(" mod |") {
                let percent = text.replace(" mod ", " % ");
                assert!(read(&percent, locale) == meant, "seed {seed}: {percent}");
                remainders += 1;
            }
        }
    }
    assert!(remainders > 1000, "only {remainders}");
}

/// The exponent of an exponent needs no brackets, but everything else in an exponent does as before, and so does a power that is raised.
#[test]
fn a_tower_is_written_without_brackets() {
    let rows = [
        ("9^9^9", "9^9^9"),
        ("9^(9^9)", "9^9^9"),
        ("2^(3^(4^x))", "2^3^4^x"),
        ("(9^9)^9", "(9^9)^9"),
        ("2^(3^4)^5", "2^(3^4)^5"),
        ("2^(3^(-4))", "2^3^(−4)"),
        ("2^(-3^4)", "2^(−3^4)"),
        ("2^(√3)^4", "2^(√3)^4"),
        ("2^(sin(x)^2)", "2^sin(x)^2"),
        ("2^(3^4)!", "2^((3^4)!)"),
        ("2^(3^4!)", "2^3^(4!)"),
        ("-2^2^2 e^π^x x", "−2^2^2 e^π^x x"),
    ];
    for (typed, clean) in rows {
        let Read::Done(e) = read(typed, Locale::En) else { panic!("{typed}") };
        assert_eq!(write(&e, Locale::En), clean, "{typed}");
        reads_back(e, 0);
    }
}

/// After `+` and `−` a percentage is one of what stands before, and a sign without brackets belongs to it: 100 + −10% is 10 % less than 100. Alone
/// in brackets it is a number of its own: `(10%)` is 0.1 and `(−10%)` is −0.1.
#[test]
fn a_share_and_a_percentage_in_brackets_are_two_things() {
    let bin = |op, l, r| Expr::Bin(op, Box::new(l), Box::new(r));
    let n = |digits: &str| Expr::Num(Decimal { digits: digits.into(), scale: 0 });
    let neg = |x| Expr::Neg(Box::new(x));
    let percent = |x| Expr::Percent(Box::new(x));
    let share = |x| Expr::Share(Box::new(x));
    let sum = bin(Op::Add, n("1"), n("2"));
    let rows = [
        ("100+10%", "100 + 10%", bin(Op::Add, n("100"), share(n("10")))),
        ("100-[10%]", "100 − (10%)", bin(Op::Sub, n("100"), percent(n("10")))),
        ("100+((10%))", "100 + (10%)", bin(Op::Add, n("100"), percent(n("10")))),
        ("100+(10%)%", "100 + (10%)%", bin(Op::Add, n("100"), share(percent(n("10"))))),
        ("100+(10%%)", "100 + ((10%)%)", bin(Op::Add, n("100"), percent(percent(n("10"))))),
        ("100+-10%", "100 + −10%", bin(Op::Add, n("100"), share(neg(n("10"))))),
        ("100--10%", "100 − −10%", bin(Op::Sub, n("100"), share(neg(n("10"))))),
        ("100+(-10)%", "100 + −10%", bin(Op::Add, n("100"), share(neg(n("10"))))),
        ("100+(-10%)", "100 + (−10%)", bin(Op::Add, n("100"), neg(percent(n("10"))))),
        ("100+-(10%)", "100 + (−10%)", bin(Op::Add, n("100"), neg(percent(n("10"))))),
        ("100+-(-10%)", "100 + (−(−10%))", bin(Op::Add, n("100"), neg(neg(percent(n("10")))))),
        ("100+((-10)%)", "100 + ((−10)%)", bin(Op::Add, n("100"), percent(neg(n("10"))))),
        ("100+-(1+2)%", "100 + −(1 + 2)%", bin(Op::Add, n("100"), share(neg(sum)))),
        ("100+--10%", "100 + −(−10)%", bin(Op::Add, n("100"), share(neg(neg(n("10")))))),
        ("100+-10%-5%", "100 + −10% − 5%", bin(Op::Sub, bin(Op::Add, n("100"), share(neg(n("10")))), share(n("5")))),
        // Here it is a factor, not a percentage of what stands before.
        ("100+-10%*3", "100 + (−10%) × 3", bin(Op::Add, n("100"), bin(Op::Mul, neg(percent(n("10"))), n("3")))),
        ("100*-10%", "100 × (−10%)", bin(Op::Mul, n("100"), neg(percent(n("10"))))),
        ("-10%+100", "−10% + 100", bin(Op::Add, neg(percent(n("10"))), n("100"))),
        ("100+-10", "100 + (−10)", bin(Op::Add, n("100"), neg(n("10")))),
    ];
    for (typed, clean, meant) in rows {
        assert_eq!(write(&meant, Locale::En), clean, "{typed}");
        for text in [typed, clean] {
            let Read::Done(got) = read(text, Locale::En) else { panic!("{text}") };
            assert_eq!(got, meant, "{text}");
        }
        reads_back(meant, 0);
    }
}

/// After `÷` and `mod` a product shows its sign, as `1 ÷ 2 x` looks like 1 ÷ (2 x).
#[test]
fn a_product_after_a_division_shows_its_sign() {
    let mut products = 0;
    for seed in 0..20_000 {
        let mut dice = Dice::new(seed);
        let mut e = tree(&mut dice, 1);
        let mut shown = Vec::new();
        for _ in 0..4 {
            let (op, right) = (*dice.pick(&[Op::Mul, Op::Div, Op::Mod]), tree(&mut dice, 1));
            shown.push(op);
            e = Expr::Bin(op, Box::new(e), Box::new(right));
        }
        let divided = shown.iter().position(|op| *op != Op::Mul).unwrap_or(shown.len());
        let hidden = shown.iter().skip(divided).filter(|op| **op == Op::Mul).count();
        let text = write(&e, Locale::En);
        let signs = text.matches(" × ").count();
        assert!(signs >= hidden, "seed {seed}: {text}");
        products += hidden;
        reads_back(e, seed);
    }
    assert!(products > 10_000, "only {products}");
}

/// While an entry is being typed, nothing on the way to it may be called nonsense.
#[test]
fn every_beginning_of_an_entry_is_done_or_unfinished() {
    for seed in 0..20_000 {
        let e = entry(&mut Dice::new(seed), 3);
        for locale in [Locale::En, Locale::Hu] {
            let text = write(&e, locale);
            for (end, _) in text.char_indices() {
                let got = read(&text[..end], locale);
                assert!(
                    matches!(got, Read::Done(_) | Read::Unfinished),
                    "seed {seed}: {:?} of {text:?} is {got:?}",
                    &text[..end]
                );
            }
        }
    }
}
