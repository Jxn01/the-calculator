//! From an entry to its reply.
#[cfg(test)]
mod borders;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tiny;

use crate::huge::Answer;
use crate::number::{Failure, Function, Number};
use crate::reply::{Reply, Said};
use crate::show::Shown;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;
use lang::{Const, Decimal, Expr, Func, Locale, Op, Read, Rel, read, write, write_link};
use num::{CALL, Fuel, Int, Rat, Real, Stop, Value};

/// Answers one entry after another, and keeps the last number: when the same entry comes again for more digits, it goes on from there.
#[derive(Default)]
pub struct Calculator {
    last: Option<Last>,
}

struct Last {
    typed: String,
    locale: Locale,
    /// The entry and the link of the reply.
    written: (String, String),
    shown: Shown,
}

/// Answers one entry.
pub fn eval(entry: &str, locale: Locale, digits: u32, fuel: &mut Fuel) -> Reply {
    Calculator::default().eval(entry, locale, digits, fuel)
}

impl Calculator {
    /// Lets go of the last number.
    pub fn reset(&mut self) {
        self.last = None;
    }

    pub fn eval(&mut self, entry: &str, locale: Locale, digits: u32, fuel: &mut Fuel) -> Reply {
        // It makes room before anything new is begun.
        self.last = self.last.take().filter(|last| last.typed == entry && last.locale == locale);
        let as_typed = |said| Reply { entry: entry.into(), link: entry.into(), said };
        if fuel.allow(0).is_err() {
            self.last = None;
            if let Err(stop) = fuel.allow(0) {
                return as_typed(Failure::from(stop).into());
            }
        }
        if let Some(last) = &mut self.last {
            match last.shown.write(digits, fuel) {
                // It may be what is kept that leaves no room. Then once more from the beginning, without it.
                Err(Stop::TooBig) => self.last = None,
                written => {
                    let said = written.map_or_else(|stop| Failure::from(stop).into(), Said::Number);
                    let (entry, link) = last.written.clone();
                    return Reply { entry, link, said };
                }
            }
        }
        let expression = match read(entry, locale) {
            Read::Done(expression) => expression,
            Read::Unfinished => return as_typed(Said::Unfinished),
            Read::Nonsense => return as_typed(Said::Pardon),
            Read::TooDeep => return as_typed(Said::Much),
        };
        if has(&expression, |part| matches!(part, Expr::Later(_))) {
            // The word stands for everything after it, too.
            return as_typed(Said::NotYet);
        }
        let written = (write(&expression, locale), write_link(&expression));
        // Numbers that are made here keep their digits.
        let said = match Real::without_trace(fuel, |fuel| say(&expression, digits, fuel)) {
            Ok((said, None)) => said,
            Ok((said, Some(shown))) => {
                self.last = Some(Last { typed: entry.into(), locale, written: written.clone(), shown });
                said
            }
            Err(failure) => failure.into(),
        };
        let (entry, link) = written;
        Reply { entry, link, said }
    }
}

/// A constant, or a function that is no root. Without one of them a number is made of fractions, roots and powers.
fn is_function(part: &Expr) -> bool {
    match part {
        Expr::Call(function, _) => !matches!(function, Func::Sqrt | Func::Root | Func::Abs),
        part => matches!(part, Expr::Const(_) | Expr::Degree(_)),
    }
}

/// Whether there is such a part in it.
fn has(expression: &Expr, is_wanted: fn(&Expr) -> bool) -> bool {
    let mut waiting = vec![expression];
    while let Some(part) = waiting.pop() {
        if is_wanted(part) {
            return true;
        }
        match part {
            Expr::Num(_) | Expr::Const(_) | Expr::Var(_) | Expr::Later(_) => {}
            Expr::Neg(x) | Expr::Fact(x) | Expr::Row(x) | Expr::Percent(x) | Expr::Share(x) | Expr::Degree(x) => {
                waiting.push(x)
            }
            Expr::Bin(_, l, r) | Expr::Rel(_, l, r) => waiting.extend([&**l, &**r]),
            Expr::Call(_, arguments) => waiting.extend(arguments),
        }
    }
    false
}

/// What there is to say, and the number to keep.
fn say(expression: &Expr, digits: u32, fuel: &mut Fuel) -> Result<(Said, Option<Shown>), Failure> {
    if let Expr::Rel(relation, l, r) = expression {
        let (l, r) = (unless_over(number(l, fuel))?, unless_over(number(r, fuel))?);
        let (l, r) = both(l, r)?;
        let is_true = match (relation, l.compare(&r, fuel)?) {
            (Rel::Eq, order) => order == Some(Ordering::Equal),
            (Rel::Ne, order) => order != Some(Ordering::Equal),
            (_, None) => return Ok((Said::Cant, None)),
            (Rel::Lt, Some(order)) => order.is_lt(),
            (Rel::Le, Some(order)) => order.is_le(),
            (Rel::Gt, Some(order)) => order.is_gt(),
            (Rel::Ge, Some(order)) => order.is_ge(),
        };
        return Ok((if is_true { Said::True } else { Said::False }, None));
    }
    let mut shown = match number(expression, fuel)? {
        Number::Value(value) => Shown::new(&value, has(expression, is_function), fuel)?,
        Number::Huge(huge) => match huge.answer(fuel)? {
            Answer::Long(long) => return Ok((Said::Huge(long), None)),
            Answer::Fraction(value) => Shown::new(&value.into(), false, fuel)?,
            Answer::Number(shown) => shown,
        },
    };
    let written = shown.write(digits, fuel)?;
    Ok((Said::Number(written), Some(shown)))
}

/// Works out an expression without words and relations.
fn number(expression: &Expr, fuel: &mut Fuel) -> Result<Number, Failure> {
    // A long chain leans to the left, so its left side is walked down here and not by calls.
    let mut chain = Vec::new();
    let mut first = expression;
    while let Expr::Bin(op, l, r) = first {
        chain.push((*op, &**r));
        first = l;
    }
    let mut result = unless_over(operand(first, fuel))?;
    while let Some((op, right)) = chain.pop() {
        // This part of the entry has also been read, and written out twice.
        fuel.spend(4 * CALL)?;
        let part = unless_over(number(right, fuel))?;
        let work = |left: &Number, part: &Number, fuel: &mut Fuel| match right {
            // So many percent of what stands before.
            Expr::Share(_) => calculate(op, left, &left.mul(part, fuel)?, fuel),
            _ => calculate(op, left, part, fuel),
        };
        result = unless_over(together(result, part, matches!(op, Op::Div | Op::Mod), &work, fuel))?;
    }
    result
}

fn calculate(op: Op, left: &Number, right: &Number, fuel: &mut Fuel) -> Result<Number, Failure> {
    match op {
        Op::Add => left.add(right, fuel),
        Op::Sub => left.sub(right, fuel),
        Op::Mul => left.mul(right, fuel),
        Op::Div => left.div(right, fuel),
        Op::Pow => left.pow(right, fuel),
        Op::Mod => left.rem(right, fuel),
    }
}

/// A part that failed is no reason to stop: another one may have no value at all, and then that is what there is to say. Only an empty budget
/// ends everything.
fn unless_over(part: Result<Number, Failure>) -> Result<Result<Number, Failure>, Stop> {
    match part {
        Err(Failure::Stop(Stop::Budget)) => Err(Stop::Budget),
        part => Ok(part),
    }
}

/// Two parts of an entry, or the more important reason why there are not both.
fn both(left: Result<Number, Failure>, right: Result<Number, Failure>) -> Result<(Number, Number), Failure> {
    let weight = |failure: &Failure| match failure {
        Failure::Said(Said::No) => 3,
        Failure::Said(Said::NotYet) => 2,
        Failure::Said(_) => 1,
        Failure::Stop(_) => 0,
    };
    match (left, right) {
        (Ok(left), Ok(right)) => Ok((left, right)),
        (Err(left), Err(right)) => Err(if weight(&left) >= weight(&right) { left } else { right }),
        (Err(failure), _) | (_, Err(failure)) => Err(failure),
    }
}

/// What becomes of two parts. Where only one of them is there, 2 stands in for the other: a divisor, an index or a base that has no value with
/// it, and a number that has no logarithm to it, have none with any other number.
fn together(
    left: Result<Number, Failure>,
    right: Result<Number, Failure>,
    one_can_decide: bool,
    work: &dyn Fn(&Number, &Number, &mut Fuel) -> Result<Number, Failure>,
    fuel: &mut Fuel,
) -> Result<Number, Failure> {
    let alone = match (&left, &right) {
        // Then there is nothing left to decide.
        (Err(Failure::Said(Said::No)), _) | (_, Err(Failure::Said(Said::No))) => None,
        (Ok(left), Err(_)) if one_can_decide => Some(work(left, &whole(2), fuel)),
        (Err(_), Ok(right)) if one_can_decide => Some(work(&whole(2), right, fuel)),
        _ => None,
    };
    if let Some(Err(no @ Failure::Said(Said::No))) = alone.map(unless_over).transpose()? {
        return Err(no);
    }
    let (left, right) = both(left, right)?;
    work(&left, &right, fuel)
}

fn hundredth(expression: &Expr, fuel: &mut Fuel) -> Result<Number, Failure> {
    number(expression, fuel)?.div(&whole(100), fuel)
}

fn whole(value: i64) -> Number {
    Int::from_i64(value).into()
}

/// What is not a chain.
fn operand(expression: &Expr, fuel: &mut Fuel) -> Result<Number, Failure> {
    match expression {
        Expr::Num(decimal) => typed(decimal, fuel),
        Expr::Const(Const::Pi) => Ok(Value::pi().into()),
        Expr::Const(Const::E) => whole(1).apply(Value::exp, fuel),
        Expr::Neg(x) => number(x, fuel)?.neg(fuel),
        Expr::Fact(x) => number(x, fuel)?.factorial(fuel),
        // The double factorial, and so on.
        Expr::Row(x) => match number(x, fuel) {
            Err(failure @ (Failure::Said(Said::No) | Failure::Stop(Stop::Budget))) => Err(failure),
            _ => Err(Failure::Said(Said::NotYet)),
        },
        Expr::Percent(x) | Expr::Share(x) => hundredth(x, fuel),
        Expr::Degree(x) => number(x, fuel)?.mul(&Value::pi().into(), fuel)?.div(&whole(180), fuel),
        Expr::Call(function, arguments) => match arguments.as_slice() {
            [x] => {
                let x = number(x, fuel)?;
                call(*function, &x, fuel)
            }
            [first, x] => {
                let (first, x) = (unless_over(number(first, fuel))?, unless_over(number(x, fuel))?);
                let work = if *function == Func::Root { Number::root } else { Number::log };
                together(x, first, true, &work, fuel)
            }
            _ => Err(Failure::Said(Said::NotYet)),
        },
        Expr::Bin(..) => number(expression, fuel),
        Expr::Rel(..) | Expr::Var(_) | Expr::Later(_) => Err(Failure::Said(Said::NotYet)),
    }
}

fn typed(decimal: &Decimal, fuel: &mut Fuel) -> Result<Number, Failure> {
    let digits = Int::parse(&decimal.digits, fuel)?.ok_or(Failure::Said(Said::Pardon))?;
    let scale = Int::from_i64(10).pow(decimal.scale.into(), fuel)?;
    Ok(Value::from(Rat::new(digits, scale, fuel)?.ok_or(Stop::TooBig)?).into())
}

fn call(function: Func, x: &Number, fuel: &mut Fuel) -> Result<Number, Failure> {
    let (function, is_of_angle): (Function, bool) = match function {
        Func::Sqrt | Func::Root => return x.root(&whole(2), fuel),
        Func::Abs => return x.abs(fuel),
        Func::Ln => return x.ln(fuel),
        Func::Log => return x.log(&whole(10), fuel),
        Func::Atan => return x.atan(fuel),
        Func::Tanh => return x.tanh(fuel),
        Func::Cot => return call(Func::Cos, x, fuel)?.div(&call(Func::Sin, x, fuel)?, fuel),
        Func::Sec => return whole(1).div(&call(Func::Cos, x, fuel)?, fuel),
        Func::Csc => return whole(1).div(&call(Func::Sin, x, fuel)?, fuel),
        Func::Sin => (Value::sin, true),
        Func::Cos => (Value::cos, true),
        Func::Tan => (Value::tan, true),
        Func::Exp => (Value::exp, false),
        Func::Asin => (Value::asin, false),
        Func::Acos => (Value::acos, false),
        Func::Sinh => (Value::sinh, false),
        Func::Cosh => (Value::cosh, false),
        Func::Asinh => (Value::asinh, false),
        Func::Acosh => (Value::acosh, false),
        Func::Atanh => (Value::atanh, false),
    };
    if is_of_angle { x.apply_to_angle(function, fuel) } else { x.apply(function, fuel) }
}
