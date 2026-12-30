//! Writes a tree in one clean notation that reads back as the same tree.

use crate::ast::{Decimal, Expr, Func, Locale, Op, Rel};
use crate::words;
use alloc::{string::String, vec::Vec};

/// The expression as people write it, with the decimal mark and the words of `locale`. It reads back as the same expression in that language, but
/// not in every other: `1,234` is 1.234 in Hungarian.
pub fn write(e: &Expr, locale: Locale) -> String {
    let mut pen = Pen { out: String::new(), locale };
    pen.expr(e, true);
    pen.out
}

/// The notation for links, the same for everyone: a decimal dot, `;` between arguments, English words. It reads back as the same expression in every
/// language.
pub fn write_link(e: &Expr) -> String {
    write(e, Locale::En)
}

/// How firmly an expression holds together when written without brackets.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Hold {
    Relation,
    Sum,
    Product,
    Minus,
    Power,
    /// Something with a sign before or after it: `√2`, `5!`.
    Signed,
    /// Numbers, letters, and whatever brings its own brackets.
    Whole,
}

fn hold(e: &Expr) -> Hold {
    match e {
        Expr::Rel(..) => Hold::Relation,
        Expr::Bin(Op::Add | Op::Sub, ..) => Hold::Sum,
        Expr::Bin(Op::Mul | Op::Div | Op::Mod, ..) => Hold::Product,
        Expr::Bin(Op::Pow, ..) => Hold::Power,
        Expr::Neg(_) => Hold::Minus,
        Expr::Fact(_) | Expr::Percent(_) | Expr::Share(_) | Expr::Degree(_) => Hold::Signed,
        Expr::Call(f, args) if root_sign(*f, args).is_some() => Hold::Signed,
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) | Expr::Call(..) | Expr::Later(_) | Expr::Row(_) => Hold::Whole,
    }
}

/// The sign of a root that has one, and what stands under it.
fn root_sign(f: Func, args: &[Expr]) -> Option<(char, &Expr)> {
    match (f, args) {
        (Func::Sqrt, [x]) => Some(('√', x)),
        (Func::Root, [Expr::Num(Decimal { digits, scale: 0 }), x]) => match digits.as_str() {
            "3" => Some(('∛', x)),
            "4" => Some(('∜', x)),
            _ => None,
        },
        _ => None,
    }
}

/// Whether the left side of `op` is written without brackets. A minus needs none at the `edge`, where nothing stands before it.
pub fn left_is_bare(op: Op, left: &Expr, edge: bool) -> bool {
    match (hold(left), op) {
        (hold, Op::Pow) => hold == Hold::Whole,
        (Hold::Minus, _) => edge,
        (hold, Op::Add | Op::Sub) => hold >= Hold::Sum,
        (hold, Op::Mul | Op::Div | Op::Mod) => hold >= Hold::Product,
    }
}

fn right_is_bare(op: Op, right: &Expr) -> bool {
    match (hold(right), op) {
        (Hold::Minus, _) => false,
        // without brackets it would be a share
        (_, Op::Add | Op::Sub) if matches!(right, Expr::Percent(_)) => false,
        (hold, Op::Add | Op::Sub) => hold >= Hold::Product,
        (hold, Op::Mul | Op::Div | Op::Mod) => hold >= Hold::Power,
        // `2^3^4` is 2^(3^4)
        (hold, Op::Pow) => hold == Hold::Whole || matches!(right, Expr::Call(..) | Expr::Bin(Op::Pow, ..)),
    }
}

/// Whether the expression starts with a letter or a root sign, so that a space before it is enough to mean "times".
fn starts_with_name(e: &Expr) -> bool {
    match e {
        Expr::Const(_) | Expr::Var(_) | Expr::Later(_) => true,
        Expr::Call(f, _) => *f != Func::Abs,
        Expr::Bin(Op::Pow, x, _) | Expr::Fact(x) | Expr::Row(x) | Expr::Percent(x) | Expr::Degree(x) => {
            hold(x) == Hold::Whole && starts_with_name(x)
        }
        _ => false,
    }
}

struct Pen {
    out: String,
    locale: Locale,
}

impl Pen {
    /// Loops down the left side and recurses only elsewhere, so a long chain needs no deep stack.
    fn expr(&mut self, e: &Expr, edge: bool) {
        let mut chain: Vec<(Op, &Expr)> = Vec::new();
        let mut first = e;
        let mut bare = true;
        while bare && let Expr::Bin(op, left, right) = first {
            chain.push((*op, right));
            bare = left_is_bare(*op, left, edge);
            first = left;
        }
        if bare {
            self.single(first)
        } else {
            self.part(first, false)
        }
        // `1 ÷ 2 x` would look like 1 ÷ (2 x), so from a division on a product shows its sign
        let mut divided = false;
        for (op, right) in chain.into_iter().rev() {
            divided = matches!(op, Op::Div | Op::Mod) || divided && op == Op::Mul;
            self.out.push_str(match op {
                Op::Add => " + ",
                Op::Sub => " − ",
                Op::Mul if !divided && starts_with_name(right) => " ",
                Op::Mul => " × ",
                Op::Div => " ÷ ",
                Op::Mod => " mod ",
                Op::Pow => "^",
            });
            if let Expr::Share(x) = right
                && let Expr::Neg(x) = &**x
            {
                // here `−10%` is (−10)%
                self.out.push('−');
                self.before(x, '%');
            } else {
                self.part(right, right_is_bare(op, right));
            }
        }
    }

    fn part(&mut self, e: &Expr, bare: bool) {
        if bare {
            self.expr(e, false);
        } else {
            self.bracket(e);
        }
    }

    fn bracket(&mut self, e: &Expr) {
        self.out.push('(');
        self.expr(e, true);
        self.out.push(')');
    }

    /// Anything but a [`Expr::Bin`].
    fn single(&mut self, e: &Expr) {
        match e {
            Expr::Num(n) => self.number(n),
            Expr::Const(crate::Const::Pi) => self.out.push('π'),
            Expr::Const(crate::Const::E) => self.out.push('e'),
            Expr::Var(c) => self.out.push(*c),
            Expr::Later(w) => self.out.push_str(words::later(*w, self.locale)),
            Expr::Neg(x) => {
                self.out.push('−');
                self.part(x, hold(x) >= Hold::Power);
            }
            Expr::Fact(x) | Expr::Row(x) => self.before(x, '!'),
            Expr::Percent(x) | Expr::Share(x) => self.before(x, '%'),
            Expr::Degree(x) => self.before(x, '°'),
            Expr::Rel(rel, l, r) => {
                self.expr(l, true);
                self.out.push_str(match rel {
                    Rel::Eq => " = ",
                    Rel::Ne => " ≠ ",
                    Rel::Lt => " < ",
                    Rel::Le => " ≤ ",
                    Rel::Gt => " > ",
                    Rel::Ge => " ≥ ",
                });
                self.expr(r, true);
            }
            Expr::Call(f, args) => self.call(*f, args),
            Expr::Bin(..) => self.bracket(e),
        }
    }

    fn before(&mut self, x: &Expr, sign: char) {
        self.part(x, hold(x) == Hold::Whole);
        self.out.push(sign);
    }

    fn call(&mut self, f: Func, args: &[Expr]) {
        if let Some((sign, x)) = root_sign(f, args) {
            self.out.push(sign);
            let clear = match x {
                Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => true,
                Expr::Call(g, args) => *g == Func::Abs || root_sign(*g, args).is_some(),
                _ => false,
            };
            return self.part(x, clear);
        }
        if let (Func::Log, [Expr::Num(base), x]) = (f, args) {
            // this shows which of the two is the base
            self.out.push_str("log_");
            self.number(base);
            return self.bracket(x);
        }
        let (open, close) = if f == Func::Abs { ("|", '|') } else { (words::name(f, self.locale), ')') };
        self.out.push_str(open);
        if f != Func::Abs {
            self.out.push('(');
        }
        for (i, arg) in args.iter().enumerate() {
            if i > 0 {
                self.out.push_str("; ");
            }
            self.expr(arg, true);
        }
        self.out.push(close);
    }

    fn number(&mut self, n: &Decimal) {
        let scale = n.scale as usize;
        let zeros = scale.saturating_add(1).saturating_sub(n.digits.len());
        let whole = (n.digits.len() + zeros) - scale;
        for (i, d) in core::iter::repeat_n('0', zeros).chain(n.digits.chars()).enumerate() {
            if i == whole {
                self.out.push(match self.locale {
                    Locale::En => '.',
                    Locale::Hu => ',',
                });
            }
            self.out.push(d);
        }
    }
}
