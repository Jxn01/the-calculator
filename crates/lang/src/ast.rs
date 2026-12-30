//! What an entry means, as a tree.

use alloc::{boxed::Box, string::String, vec, vec::Vec};
use core::{fmt, mem};

/// The language words are written in, and with it the decimal mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locale {
    En,
    Hu,
}

/// A number as it was typed: `digits` ÷ 10^`scale`. Never signed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decimal {
    /// No leading zeros; `0` for zero.
    pub digits: String,
    /// How many of the digits stand after the decimal mark.
    pub scale: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Mod,
}

/// How the two sides of a statement compare.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rel {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Const {
    Pi,
    E,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Func {
    Sqrt,
    /// Two arguments: which root, then of what.
    Root,
    Abs,
    Exp,
    Ln,
    /// One argument in base 10, or two: the base, then of what.
    Log,
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,
    Sinh,
    Cosh,
    Tanh,
    Asinh,
    Acosh,
    Atanh,
    Cot,
    Sec,
    Csc,
}

/// A word or sign that is understood but not yet acted on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    Prove,
    Integrate,
    Solve,
    Derivative,
    Limit,
    Sum,
    Product,
    Factor,
    Expand,
    Simplify,
    Gcd,
    Lcm,
    Prime,
    Coth,
    Sech,
    Csch,
    Acot,
    Asec,
    Acsc,
    Floor,
    Ceil,
    Round,
    Min,
    Max,
    /// −1, 0 or 1.
    Sign,
    Gamma,
    Zeta,
    Erf,
    /// The ways to choose, in any order.
    Binomial,
    /// The ways to choose, in order.
    Permutations,
    Determinant,
}

/// The meaning of an entry.
///
/// A long chain such as `1 + 1 + 1 + …` leans to the left, one level per term, so walk down the left side of [`Expr::Bin`] with a loop.
/// Every other way down is at most [`MAX_DEPTH`](crate::MAX_DEPTH) levels in anything [`read`](crate::read) returns.
pub enum Expr {
    Num(Decimal),
    Const(Const),
    Neg(Box<Expr>),
    Bin(Op, Box<Expr>, Box<Expr>),
    /// The number of arguments always fits the function.
    Call(Func, Vec<Expr>),
    Fact(Box<Expr>),
    /// With a `!` after it that is followed by another one. Only ever inside [`Expr::Fact`], or one of these: `5!!` is a `Fact` of a `Row` of 5, and
    /// `(5!)!` a `Fact` of a `Fact`.
    Row(Box<Expr>),
    /// So many hundredths, a number of its own.
    Percent(Box<Expr>),
    /// So many percent of what stands before. Only ever the right side of a sum or a difference.
    Share(Box<Expr>),
    Degree(Box<Expr>),
    /// Only ever the whole entry, never a part of it.
    Rel(Rel, Box<Expr>, Box<Expr>),
    /// A letter. Never `e`, which is the constant, nor `Σ` or `Π`, which are signs.
    Var(char),
    /// Stands for itself and for everything typed after it.
    Later(Word),
}

impl Expr {
    fn has_parts(&self) -> bool {
        !matches!(self, Expr::Num(_) | Expr::Const(_) | Expr::Var(_) | Expr::Later(_))
    }

    /// Moves the parts that have parts of their own to `waiting`.
    fn hand_over(&mut self, waiting: &mut Vec<Expr>) {
        let mut take = |part: &mut Expr| {
            if part.has_parts() {
                waiting.push(mem::replace(part, Expr::Var(' ')));
            }
        };
        match self {
            Expr::Bin(_, l, r) | Expr::Rel(_, l, r) => {
                take(l);
                take(r);
            }
            Expr::Neg(x) | Expr::Fact(x) | Expr::Row(x) | Expr::Percent(x) | Expr::Share(x) | Expr::Degree(x) => {
                take(x)
            }
            Expr::Call(_, args) => args.iter_mut().for_each(take),
            Expr::Num(_) | Expr::Const(_) | Expr::Var(_) | Expr::Later(_) => {}
        }
    }
}

/// Without recursion: a long chain would overflow the stack.
impl Drop for Expr {
    fn drop(&mut self) {
        let mut waiting = Vec::new();
        self.hand_over(&mut waiting);
        while let Some(mut e) = waiting.pop() {
            e.hand_over(&mut waiting);
        }
    }
}

/// As it would be derived, on one line. Without recursion, for the same reason.
impl fmt::Debug for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        enum Part<'a> {
            Expr(&'a Expr),
            Text(&'static str),
        }
        use Part::Text;
        // the last is written next
        let mut waiting = vec![Part::Expr(self)];
        while let Some(part) = waiting.pop() {
            let e = match part {
                Text(text) => {
                    f.write_str(text)?;
                    continue;
                }
                Part::Expr(e) => e,
            };
            match e {
                Expr::Num(n) => write!(f, "Num({n:?})")?,
                Expr::Const(c) => write!(f, "Const({c:?})")?,
                Expr::Var(c) => write!(f, "Var({c:?})")?,
                Expr::Later(w) => write!(f, "Later({w:?})")?,
                Expr::Neg(x) => waiting.extend([Text(")"), Part::Expr(x), Text("Neg(")]),
                Expr::Fact(x) => waiting.extend([Text(")"), Part::Expr(x), Text("Fact(")]),
                Expr::Row(x) => waiting.extend([Text(")"), Part::Expr(x), Text("Row(")]),
                Expr::Percent(x) => waiting.extend([Text(")"), Part::Expr(x), Text("Percent(")]),
                Expr::Share(x) => waiting.extend([Text(")"), Part::Expr(x), Text("Share(")]),
                Expr::Degree(x) => waiting.extend([Text(")"), Part::Expr(x), Text("Degree(")]),
                Expr::Bin(op, l, r) => {
                    write!(f, "Bin({op:?}, ")?;
                    waiting.extend([Text(")"), Part::Expr(r), Text(", "), Part::Expr(l)]);
                }
                Expr::Rel(rel, l, r) => {
                    write!(f, "Rel({rel:?}, ")?;
                    waiting.extend([Text(")"), Part::Expr(r), Text(", "), Part::Expr(l)]);
                }
                Expr::Call(func, args) => {
                    write!(f, "Call({func:?}, [")?;
                    waiting.push(Text("])"));
                    for (i, arg) in args.iter().enumerate().rev() {
                        waiting.push(Part::Expr(arg));
                        if i > 0 {
                            waiting.push(Text(", "));
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

/// Without recursion, for the same reason.
impl PartialEq for Expr {
    fn eq(&self, other: &Expr) -> bool {
        let mut pairs: Vec<(&Expr, &Expr)> = vec![(self, other)];
        while let Some(pair) = pairs.pop() {
            match pair {
                (Expr::Num(a), Expr::Num(b)) if a == b => {}
                (Expr::Const(a), Expr::Const(b)) if a == b => {}
                (Expr::Var(a), Expr::Var(b)) if a == b => {}
                (Expr::Later(a), Expr::Later(b)) if a == b => {}
                (Expr::Neg(a), Expr::Neg(b))
                | (Expr::Fact(a), Expr::Fact(b))
                | (Expr::Row(a), Expr::Row(b))
                | (Expr::Percent(a), Expr::Percent(b))
                | (Expr::Share(a), Expr::Share(b))
                | (Expr::Degree(a), Expr::Degree(b)) => pairs.push((a, b)),
                (Expr::Bin(o, a, b), Expr::Bin(p, c, d)) if o == p => pairs.extend([(&**a, &**c), (&**b, &**d)]),
                (Expr::Rel(o, a, b), Expr::Rel(p, c, d)) if o == p => pairs.extend([(&**a, &**c), (&**b, &**d)]),
                (Expr::Call(f, a), Expr::Call(g, b)) if f == g && a.len() == b.len() => pairs.extend(a.iter().zip(b)),
                _ => return false,
            }
        }
        true
    }
}
