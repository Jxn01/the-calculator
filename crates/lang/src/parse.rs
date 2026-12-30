//! Reads an entry from left to right in one pass, with its own stacks, so no entry can exhaust the program's.

use crate::ast::{Const, Decimal, Expr, Func, Locale, Op, Rel, Word};
use crate::number::{Comma, Scan, Spot, is_needless_zero, listed, number, without_zeros};
use crate::print::left_is_bare;
use crate::token::{characters, closing, lowered, raised};
use crate::words::{Known, Name, Run, inverse, is_letter, may_become_a_word, run};
use crate::{MAX_DEPTH, Read};
use alloc::{boxed::Box, string::String, vec, vec::Vec};
use core::mem;

/// Reads mathematics as people type it.
///
/// The words of both languages are understood in either `locale`. Only the comma follows the language: `1,234` is 1234 in English and 1.234 in
/// Hungarian. So what [`write`](crate::write) returns reads back as the same expression in the language it was written in, and what
/// [`write_link`](crate::write_link) returns does so in both.
pub fn read(entry: &str, locale: Locale) -> Read {
    let Some(text) = characters(entry) else { return Read::Nonsense };
    let mut reader = Reader {
        text: &text,
        at: 0,
        locale,
        values: vec![],
        items: vec![],
        opens: vec![],
        lists: None,
        after_number: false,
        related: false,
        x_is_times: false,
        x_is_a_letter: false,
    };
    match reader.whole() {
        Ok(e) => Read::Done(e),
        Err(end) => end,
    }
}

/// Leaves two factors side by side, as a page shows them. The sine in `sin 2π` is that of 2π, and in `sin 2 × π` that of 2.
const INVISIBLE_TIMES: char = '\u{2062}';

/// What the next character must belong to.
enum Place {
    /// A number, a letter, an opening bracket, a sign: the start of something.
    Operand,
    /// Whatever may follow a complete operand.
    Operator,
}

/// `Err` ends the reading, for better or worse.
type Step = Result<Place, Read>;

/// Something read, and how deep it is nested in the sense of [`MAX_DEPTH`].
struct Value {
    expr: Expr,
    depth: u32,
}

/// Something begun that waits for what follows.
enum Item {
    Open(Open),
    Relation(Rel),
    Infix(Op),
    Minus,
    /// A function without brackets.
    Function(Head),
    /// Between the name of a function and its argument, reading the power in `sin^2 x`.
    Power(Head),
}

/// The name of a function and what is written between it and the argument.
struct Head {
    name: Name,
    /// The 2 in `log₂ 8`.
    base: Option<Decimal>,
    /// The 2 in `sin² x`.
    power: Option<Value>,
}

impl Head {
    /// The fewest and the most arguments that are still to come.
    fn arguments(&self) -> (usize, usize) {
        if self.base.is_some() { (1, 1) } else { self.name.arguments() }
    }

    fn takes_an_angle(&self) -> bool {
        matches!(self.name, Name::Func(Func::Sin | Func::Cos | Func::Tan | Func::Cot | Func::Sec | Func::Csc))
            && inverted(self).is_none()
    }
}

enum Open {
    Bracket {
        /// The character that closes it.
        close: char,
    },
    Bar,
    Call {
        close: char,
        head: Head,
        /// Where its arguments start among the values.
        first: usize,
        comma: Comma,
    },
}

/// How firmly operators bind, from loose to tight.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Bind {
    Relation,
    Sum,
    Product,
    /// Multiplication by standing side by side. It is a product, but one that a function without brackets takes in: `sin 2x`.
    Beside,
    Power,
}

impl Bind {
    fn of(op: Op) -> Bind {
        match op {
            Op::Add | Op::Sub => Bind::Sum,
            Op::Mul | Op::Div | Op::Mod => Bind::Product,
            Op::Pow => Bind::Power,
        }
    }
}

struct Reader<'a> {
    text: &'a [char],
    at: usize,
    locale: Locale,
    values: Vec<Value>,
    items: Vec<Item>,
    /// Where the open brackets are among the items.
    opens: Vec<usize>,
    /// For each opening bracket, whether a separator stands directly inside. Filled in when first needed.
    lists: Option<Vec<bool>>,
    after_number: bool,
    /// Whether the entry has its `=` or `<` already.
    related: bool,
    /// Whether an `x` meant "times" so far, and whether one was a quantity. Both in one entry are a guess too many.
    x_is_times: bool,
    x_is_a_letter: bool,
}

impl Reader<'_> {
    fn whole(&mut self) -> Result<Expr, Read> {
        let mut place = Place::Operand;
        loop {
            self.skip_spaces();
            place = match (place, self.peek()) {
                (Place::Operand, Some(c)) => self.operand(c)?,
                (Place::Operator, Some(c)) => self.operator(c)?,
                (Place::Operand, None) => return Err(Read::Unfinished),
                (Place::Operator, None) => {
                    if self.settle(Bind::Relation)?.is_some() || !self.opens.is_empty() {
                        return Err(Read::Unfinished);
                    }
                    return Ok(self.pop()?.expr);
                }
            };
        }
    }

    fn peek(&self) -> Option<char> {
        self.text.get(self.at).copied()
    }

    fn peek_after(&self, count: usize) -> Option<char> {
        self.text.get(self.at + count).copied()
    }

    fn skip_spaces(&mut self) {
        self.at = self.past_spaces(self.at);
    }

    fn rest(&self) -> &[char] {
        self.from(self.at)
    }

    fn from(&self, at: usize) -> &[char] {
        self.text.get(at..).unwrap_or(&[])
    }

    /// The first place from `at` on that is no space.
    fn past_spaces(&self, at: usize) -> usize {
        at + self.from(at).iter().take_while(|c| matches!(c, '\0'..=' ')).count()
    }

    /// The last character before `at` that is no space.
    fn before(&self, at: usize) -> Option<char> {
        self.text.get(..at)?.iter().rev().find(|c| !matches!(c, '\0'..=' ')).copied()
    }

    fn push(&mut self, expr: Expr, depth: u32) -> Result<(), Read> {
        if depth > MAX_DEPTH {
            return Err(Read::TooDeep);
        }
        self.values.push(Value { expr, depth });
        Ok(())
    }

    fn pop(&mut self) -> Result<Value, Read> {
        self.values.pop().ok_or(Read::Nonsense)
    }

    fn innermost(&self) -> Option<&Open> {
        match self.items.get(*self.opens.last()?) {
            Some(Item::Open(open)) => Some(open),
            _ => None,
        }
    }

    /// Whether what stands `at` this place starts an operand. A sign does not count, since after an operand it is an operator.
    fn starts_operand(&self, at: usize) -> bool {
        match self.text.get(at) {
            Some('0'..='9' | '.') => true,
            Some('|') => !matches!(self.innermost(), Some(Open::Bar)),
            Some('x' | 'X') if self.is_times(at) => false,
            Some(c) if closing(*c).is_some() => true,
            _ => !matches!(run(self.from(at)), Run::NoLetter | Run::Known(Known::Mod | Known::Of, _)),
        }
    }

    /// Whether an `x` stands `at` this place with a digit after it.
    fn is_x_before_digit(&self, at: usize) -> bool {
        matches!(self.text.get(at), Some('x' | 'X'))
            && self.text.get(self.past_spaces(at + 1)).is_some_and(char::is_ascii_digit)
    }

    /// Whether the `x` that stands `at` this place, after a number or a percent, means "times".
    fn is_times(&self, at: usize) -> bool {
        self.is_x_before_digit(at) && self.before(at).is_some_and(|c| c.is_ascii_digit() || c == '%')
    }

    /// Whether the entry ends with this `x`, so that it is not clear yet what it means.
    fn is_last_x(&self) -> bool {
        matches!(self.peek(), Some('x' | 'X')) && self.past_spaces(self.at + 1) >= self.text.len()
    }

    // ---- where an operand starts

    fn operand(&mut self, c: char) -> Step {
        match c {
            '0'..='9' | '.' | ',' => self.number(),
            '−' | '-' => {
                self.at += 1;
                self.items.push(Item::Minus);
                Ok(Place::Operand)
            }
            // `+5` is 5 where nothing stands before it
            '+' if matches!(self.items.last(), None | Some(Item::Open(_) | Item::Relation(_))) => {
                self.at += 1;
                self.skip_spaces();
                if self.peek() == Some('+') { Err(Read::Nonsense) } else { Ok(Place::Operand) }
            }
            '|' => self.open(Open::Bar),
            _ if let Some(close) = closing(c) => self.open(Open::Bracket { close }),
            _ => match run(self.rest()) {
                Run::Known(known, len) => {
                    self.at += len;
                    match known {
                        Known::Name(name) => self.function(name),
                        Known::Const(c) => self.leaf(Expr::Const(c)),
                        Known::Later(word) => Err(self.later(word)),
                        Known::Mod => self.function(Name::Mod),
                        Known::Of => Err(Read::Nonsense),
                    }
                }
                Run::Letters(c) => self.letter(c),
                Run::Beginning => Err(Read::Unfinished),
                Run::Unknown | Run::NoLetter => Err(Read::Nonsense),
            },
        }
    }

    fn leaf(&mut self, e: Expr) -> Step {
        self.push(e, 0)?;
        Ok(Place::Operator)
    }

    /// What a number that starts here must know.
    fn spot(&self, spaces: bool) -> Spot {
        let (comma, leads) = match self.innermost() {
            Some(Open::Call { comma, first, .. }) => {
                (*comma, self.values.len() == *first && matches!(self.items.last(), Some(Item::Open(_))))
            }
            _ => (Comma::InNumber, false),
        };
        Spot { locale: self.locale, comma, leads, spaces }
    }

    fn number(&mut self) -> Step {
        // in `sin^2 100` the 100 is not part of the power
        let in_power = matches!(self.items.as_slice(), [.., Item::Power(_)] | [.., Item::Power(_), Item::Minus]);
        let (value, ten, end) = match number(self.text, self.at, self.spot(!in_power)) {
            Scan::Number { value, ten, end } => (Expr::Num(value), ten, end),
            Scan::Unfinished => return Err(Read::Unfinished),
            Scan::Nonsense => return Err(Read::Nonsense),
        };
        self.at = end;
        self.after_number = true;
        let Some(ten) = ten else { return self.leaf(value) };
        // one value: `2e3^2` is (2 × 10^3)^2
        self.join(Op::Pow, whole("10", false), whole(&ten.digits, ten.negative))?;
        let power = self.pop()?;
        self.join(Op::Mul, Value { expr: value, depth: 0 }, power)?;
        Ok(Place::Operator)
    }

    fn letter(&mut self, c: char) -> Step {
        if self.is_times(self.at) {
            // `log_2x3` and `sin^2x3`: nothing stands here yet to be multiplied
            return Err(Read::Nonsense);
        }
        if let ('d', ['d', '÷', 'd', x, rest @ ..]) = (c, self.rest())
            && is_letter(*x)
            && !rest.first().is_some_and(|c| is_letter(*c))
        {
            return Err(self.later(Word::Derivative));
        }
        if matches!(c, 'x' | 'X') {
            if self.x_is_times {
                return Err(Read::Nonsense);
            }
            self.x_is_a_letter = true;
        }
        self.at += 1;
        self.leaf(if c == 'e' { Expr::Const(Const::E) } else { Expr::Var(c) })
    }

    fn open(&mut self, open: Open) -> Step {
        if self.opens.len() >= MAX_DEPTH as usize {
            return Err(Read::TooDeep);
        }
        self.at += 1;
        self.opens.push(self.items.len());
        self.items.push(Item::Open(open));
        Ok(Place::Operand)
    }

    /// Reads on after the name of a function.
    fn function(&mut self, name: Name) -> Step {
        let base = if name == Name::Func(Func::Log) { self.base()? } else { None };
        let is_word = self.at.checked_sub(1).and_then(|i| self.text.get(i)).is_some_and(|c| is_letter(*c));
        if is_word
            && matches!(self.peek(), Some('0'..='9' | '.'))
            && let Scan::Number { end, .. } = number(self.text, self.at, self.spot(false))
            && self.text.get(self.past_spaces(end)).is_some_and(|c| closing(*c).is_some())
        {
            // `atan2(1; 2)` is another function than `atan`
            return Err(Read::Nonsense);
        }
        self.after_name(Head { name, base, power: None })
    }

    /// The number stuck to `log` if it is the base: `log2(8)`, `log_2(8)`, `log₂8`.
    fn base(&mut self) -> Result<Option<Decimal>, Read> {
        let low: String = self.rest().iter().map_while(|c| lowered(*c)).collect();
        if !low.is_empty() {
            self.at += low.len();
            return Ok(Some(Decimal { digits: without_zeros(&low).into(), scale: 0 }));
        }
        let marked = self.peek() == Some('_');
        let start = self.at + usize::from(marked);
        let scan = match self.text.get(start) {
            Some('0'..='9' | '.') => number(self.text, start, self.spot(false)),
            None => Scan::Unfinished,
            Some(_) => Scan::Nonsense,
        };
        let (base, end) = match scan {
            Scan::Number { value, ten: None, end } => (value, end),
            Scan::Unfinished if marked => return Err(Read::Unfinished),
            _ if marked => return Err(Read::Nonsense),
            // the number is the argument itself, or there is none
            _ => return Ok(None),
        };
        let next = self.past_spaces(end);
        // `log10 000` is the logarithm of 10000, and `log1 250` that of 1250, as there is no base 1
        let is_one = base.scale == 0 && base.digits == "1";
        let goes_on =
            is_needless_zero(self.text, next) || is_one && self.text.get(next).is_some_and(char::is_ascii_digit);
        if !marked && (goes_on || !self.starts_operand(next)) {
            return Ok(None);
        }
        if !marked && is_one {
            // `log1p(5)`
            return Err(Read::Nonsense);
        }
        self.at = end;
        Ok(Some(base))
    }

    /// What follows the name of a function: a power, a bracket, or an argument without one.
    fn after_name(&mut self, mut head: Head) -> Step {
        self.skip_spaces();
        if head.power.is_none() && !head.name.is_sign() && head.name != Name::Mod {
            if self.eat_power_sign() {
                self.items.push(Item::Power(head));
                return Ok(Place::Operand);
            }
            head.power = self.raised_number()?;
            self.skip_spaces();
        }
        if let Some(Known::Later(word)) = inverted(&head) {
            return Err(self.later(word));
        }
        let arguments = head.arguments();
        match self.peek() {
            Some(c) if let Some(close) = closing(c) => {
                let listed = arguments.1 > 1 && self.is_list();
                let comma = Comma::inside(arguments, listed, self.locale);
                self.open(Open::Call { close, head, first: self.values.len(), comma })
            }
            Some(_) if arguments.0 > 1 => Err(Read::Nonsense),
            _ => {
                self.items.push(Item::Function(head));
                Ok(Place::Operand)
            }
        }
    }

    /// Whether the bracket that opens here has a separator directly inside.
    fn is_list(&mut self) -> bool {
        let text = self.text;
        self.lists.get_or_insert_with(|| listed(text)).get(self.at).copied().unwrap_or(false)
    }

    // ---- after an operand

    fn operator(&mut self, c: char) -> Step {
        let after_number = mem::take(&mut self.after_number);
        match c {
            '!' => {
                // `5!!` is not `(5!)!`
                let is_followed = self.text.get(self.past_spaces(self.at + 1)) == Some(&'!');
                self.sign_after(if is_followed { Expr::Row } else { Expr::Fact })
            }
            '%' => self.percent(),
            '°' => self.sign_after(Expr::Degree),
            _ if raised(c).is_some() => {
                if let Some(power) = self.raised_number()? {
                    let base = self.pop()?;
                    self.join(Op::Pow, base, power)?;
                }
                Ok(Place::Operator)
            }
            _ if self.eat_power_sign() => {
                self.items.push(Item::Infix(Op::Pow));
                Ok(Place::Operand)
            }
            '+' => self.infix(Op::Add, 1),
            '−' | '-' => self.infix(Op::Sub, 1),
            '×' | '*' => self.infix(Op::Mul, 1),
            '÷' => self.divide(),
            '=' | '≠' | '<' | '≤' | '>' | '≥' => self.relation(),
            ')' | ']' | '}' => self.close(c),
            '|' if matches!(self.innermost(), Some(Open::Bar)) => self.close(c),
            ';' | ',' => self.separator(),
            // two numbers side by side, unless the first was the power in `sin^2 1`
            '0'..='9' | '.' if after_number => self.settle(Bind::Beside)?.ok_or(Read::Nonsense),
            'x' | 'X' if self.is_x_before_digit(self.at) || self.x_is_times && self.is_last_x() => self.times(),
            // `3x.5`: "times", or a quantity
            'x' | 'X' if matches!(self.from(self.past_spaces(self.at + 1)), ['.', '0'..='9', ..]) => {
                Err(Read::Nonsense)
            }
            _ => match run(self.rest()) {
                Run::Known(Known::Mod, len) => self.infix(Op::Mod, len),
                Run::Known(Known::Of, len) => match self.values.last() {
                    Some(Value { expr: Expr::Percent(_), .. }) => self.infix(Op::Mul, len),
                    _ => Err(Read::Nonsense),
                },
                // what else is no letter starts no operand
                Run::NoLetter if !matches!(c, '0'..='9' | '.' | '(' | '[' | '{' | '|' | INVISIBLE_TIMES) => {
                    Err(Read::Nonsense)
                }
                _ => self.beside(),
            },
        }
    }

    fn sign_after(&mut self, sign: fn(Box<Expr>) -> Expr) -> Step {
        self.at += 1;
        let Value { expr, depth } = self.pop()?;
        self.push(sign(Box::new(expr)), depth + 1)?;
        Ok(Place::Operator)
    }

    /// An `x` that means "times": `3x4`, `(1+2)x3`. After a letter, as in `yx3`, it could be a quantity too.
    fn times(&mut self) -> Step {
        let after_letter = matches!(self.values.last(), Some(Value { expr: Expr::Var(_), .. }))
            && self.before(self.at).is_some_and(is_letter);
        if after_letter || self.x_is_a_letter {
            return Err(Read::Nonsense);
        }
        if let Some(place) = self.settle(Bind::Product)? {
            return Ok(place);
        }
        self.x_is_times = true;
        self.at += 1;
        self.items.push(Item::Infix(Op::Mul));
        Ok(Place::Operand)
    }

    /// `%`: "mod" between two operands with spaces on both sides or on neither, otherwise percent.
    fn percent(&mut self) -> Step {
        let is_space = |at: usize| matches!(self.text.get(at), Some('\0'..=' '));
        let spaces = (self.at.checked_sub(1).is_some_and(is_space), is_space(self.at + 1));
        let next = self.past_spaces(self.at + 1);
        if !self.starts_operand(next) {
            return self.sign_after(Expr::Percent);
        }
        if next == self.at + 1 && self.text.get(next).is_some_and(|c| *c == '|' || closing(*c).is_some()) {
            // `20%(50)`: a remainder, or a share
            return Err(Read::Nonsense);
        }
        match spaces {
            (true, true) | (false, false) if self.before(self.at) != Some('%') => self.infix(Op::Mod, 1),
            // `20% x` is a product, but `20% 50` are two numbers side by side
            (false, true) if !matches!(self.text.get(next), Some('0'..='9' | '.')) => self.sign_after(Expr::Percent),
            _ => Err(Read::Nonsense),
        }
    }

    /// `÷`. An angle in π without brackets takes one number or letter with it: `sin π/6` is sin(π ÷ 6).
    fn divide(&mut self) -> Step {
        // completes the angle, but not yet the function
        if let Some(place) = self.settle(Bind::Beside)? {
            return Ok(place);
        }
        let is_angle = matches!(self.items.last(), Some(Item::Function(head)) if head.takes_an_angle())
            && self.values.last().is_some_and(|angle| ends_in_pi(&angle.expr));
        if !is_angle {
            return self.infix(Op::Div, 1);
        }
        self.at = self.past_spaces(self.at + 1);
        self.items.push(Item::Infix(Op::Div));
        match (self.peek(), run(self.rest())) {
            (Some('0'..='9' | '.' | ','), _) => self.number()?,
            (_, Run::Letters(c)) => self.letter(c)?,
            (None, _) => return Err(Read::Unfinished),
            _ => return Err(Read::Nonsense),
        };
        self.skip_spaces();
        self.at = self.past_invisible_times();
        if self.clings() {
            // `sin π/6y`: what follows could belong to the angle or not
            let last = self.at.checked_sub(1).and_then(|i| self.text.get(i));
            let is_growing = if self.is_last_x() {
                self.before(self.at).is_some_and(|c| c.is_ascii_digit())
            } else {
                // a name may start here, but not in the middle of letters
                !last.is_some_and(|c| is_letter(*c))
                    && (matches!(run(self.rest()), Run::Beginning) || may_become_a_word(self.rest()))
            };
            return Err(if is_growing { Read::Unfinished } else { Read::Nonsense });
        }
        // the division is complete, and with it the function
        Ok(self.settle(Bind::Product)?.unwrap_or(Place::Operator))
    }

    /// Whether what stands here holds on to the number or letter before it: a sign after it, a power, or an operand that is not a function of its own.
    fn clings(&self) -> bool {
        let is_sign = match (self.peek(), self.peek_after(1)) {
            (Some('!' | '%' | '°' | '^'), _) | (Some('*'), Some('*')) => true,
            (c, _) => c.and_then(raised).is_some(),
        };
        is_sign || self.starts_operand(self.at) && !self.starts_function(self.at)
    }

    /// Whether the name of a function stands `at` this place, or a word that is not acted on yet. A root sign is none.
    fn starts_function(&self, at: usize) -> bool {
        match run(self.from(at)) {
            Run::Known(Known::Name(name), _) => !name.is_sign(),
            Run::Known(Known::Later(_), _) => true,
            _ => false,
        }
    }

    /// `^` or `**`
    fn eat_power_sign(&mut self) -> bool {
        let len = match (self.peek(), self.peek_after(1)) {
            (Some('^'), _) => 1,
            (Some('*'), Some('*')) => 2,
            _ => 0,
        };
        self.at += len;
        len > 0
    }

    /// The whole number in raised characters that starts here, if one does.
    fn raised_number(&mut self) -> Result<Option<Value>, Read> {
        let mut sign = None;
        let mut digits = String::new();
        while let Some(c) = self.peek().and_then(raised) {
            match c {
                '−' if sign.is_none() && digits.is_empty() => sign = Some(c),
                '−' => return Err(Read::Nonsense),
                _ => digits.push(c),
            }
            self.at += 1;
        }
        if digits.is_empty() {
            return match (sign, self.peek()) {
                (None, _) => Ok(None),
                (Some(_), None) => Err(Read::Unfinished),
                (Some(_), Some(_)) => Err(Read::Nonsense),
            };
        }
        Ok(Some(whole(&digits, sign.is_some())))
    }

    fn infix(&mut self, op: Op, len: usize) -> Step {
        if let Some(place) = self.settle(Bind::of(op))? {
            return Ok(place);
        }
        self.at += len;
        self.items.push(Item::Infix(op));
        Ok(Place::Operand)
    }

    /// An operand right after another one, which means "times".
    fn beside(&mut self) -> Step {
        let start = self.past_invisible_times();
        // the next function ends the argument of the one before: `sin x cos x`
        let bind = if self.starts_function(start) { Bind::Product } else { Bind::Beside };
        if let Some(place) = self.settle(bind)? {
            return Ok(place);
        }
        self.at = start;
        self.items.push(Item::Infix(Op::Mul));
        Ok(Place::Operand)
    }

    /// Where the operand behind an [`INVISIBLE_TIMES`] starts, if both are here. Otherwise this place, where the sign alone is no operand.
    fn past_invisible_times(&self) -> usize {
        let next = self.past_spaces(self.at + 1);
        if self.peek() == Some(INVISIBLE_TIMES) && self.starts_operand(next) { next } else { self.at }
    }

    fn relation(&mut self) -> Step {
        if let Some(place) = self.settle(Bind::Relation)? {
            return Ok(place);
        }
        if !self.opens.is_empty() || mem::replace(&mut self.related, true) {
            return Err(Read::Nonsense);
        }
        let (rel, len) = match (self.peek(), self.peek_after(1)) {
            (Some('<'), Some('=')) => (Rel::Le, 2),
            (Some('>'), Some('=')) => (Rel::Ge, 2),
            (Some('<'), Some('>')) => (Rel::Ne, 2),
            (Some('<'), _) => (Rel::Lt, 1),
            (Some('>'), _) => (Rel::Gt, 1),
            (Some('≤'), _) => (Rel::Le, 1),
            (Some('≥'), _) => (Rel::Ge, 1),
            (Some('≠'), _) => (Rel::Ne, 1),
            _ => (Rel::Eq, 1),
        };
        self.at += len;
        self.items.push(Item::Relation(rel));
        Ok(Place::Operand)
    }

    fn separator(&mut self) -> Step {
        if let Some(place) = self.settle(Bind::Relation)? {
            return Ok(place);
        }
        match self.innermost() {
            Some(Open::Call { head, first, .. }) if self.values.len().saturating_sub(*first) < head.arguments().1 => {
                self.at += 1;
                Ok(Place::Operand)
            }
            _ => Err(Read::Nonsense),
        }
    }

    /// Closes the innermost bracket or bar, if `c` is what closes it.
    fn close(&mut self, c: char) -> Step {
        if let Some(place) = self.settle(Bind::Relation)? {
            return Ok(place);
        }
        self.at += 1;
        self.opens.pop();
        match self.items.pop() {
            Some(Item::Open(Open::Bracket { close })) if close == c => {}
            Some(Item::Open(Open::Bar)) if c == '|' => {
                let inside = self.pop()?;
                self.absolute(inside)?;
            }
            Some(Item::Open(Open::Call { close, head, first, .. })) if close == c => {
                let args: Vec<Value> = self.values.drain(first.min(self.values.len())..).collect();
                self.call(head, args)?;
            }
            _ => return Err(Read::Nonsense),
        }
        Ok(Place::Operator)
    }

    // ---- putting it together

    /// Completes everything that binds at least as firmly as what comes next. When that ends the power after the name of a function, what comes
    /// next belongs to the function, and the place for it is returned.
    fn settle(&mut self, next: Bind) -> Result<Option<Place>, Read> {
        loop {
            let done = match self.items.last() {
                None | Some(Item::Open(_)) => false,
                Some(Item::Relation(_)) => next == Bind::Relation,
                Some(Item::Infix(op)) => next.min(Bind::Product) <= Bind::of(*op),
                Some(Item::Function(head)) => head.name.is_sign() || next < Bind::Beside,
                Some(Item::Minus | Item::Power(_)) => true,
            };
            if !done {
                return Ok(None);
            }
            match self.items.pop() {
                Some(Item::Power(head)) => {
                    let power = Some(self.pop()?);
                    return self.after_name(Head { power, ..head }).map(Some);
                }
                Some(item) => self.complete(item)?,
                None => return Ok(None),
            }
        }
    }

    fn complete(&mut self, item: Item) -> Result<(), Read> {
        let mut right = self.pop()?;
        match item {
            Item::Relation(rel) => {
                let left = self.pop()?;
                self.push(Expr::Rel(rel, Box::new(left.expr), Box::new(right.expr)), left.depth.max(right.depth + 1))
            }
            Item::Infix(op) => {
                // a percentage in brackets ends with the bracket, and stays a number of its own
                if matches!(op, Op::Add | Op::Sub) && self.before(self.at) == Some('%') {
                    make_share(&mut right.expr);
                }
                let left = self.pop()?;
                self.join(op, left, right)
            }
            Item::Minus => self.push(Expr::Neg(Box::new(right.expr)), right.depth + 1),
            Item::Function(head) => self.call(head, vec![right]),
            Item::Open(_) | Item::Power(_) => Err(Read::Nonsense),
        }
    }

    fn join(&mut self, op: Op, left: Value, right: Value) -> Result<(), Read> {
        // the left side of a chain adds no depth, unless it takes a bracket to write it
        let bracket = u32::from(!left_is_bare(op, &left.expr, false));
        let depth = (left.depth + bracket).max(right.depth + 1);
        self.push(Expr::Bin(op, Box::new(left.expr), Box::new(right.expr)), depth)
    }

    fn call(&mut self, head: Head, args: Vec<Value>) -> Result<(), Read> {
        let (fewest, most) = head.arguments();
        if args.len() < fewest || args.len() > most {
            return Err(Read::Nonsense);
        }
        let mut args = args.into_iter();
        if head.name == Name::Mod {
            let (Some(left), Some(right)) = (args.next(), args.next()) else { return Err(Read::Nonsense) };
            return self.join(Op::Mod, left, right);
        }
        let depth = 1 + args.as_slice().iter().map(|a| a.depth).max().unwrap_or(0);
        let inverse = inverted(&head);
        let (func, first) = match head.name {
            Name::Func(f) => (f, head.base),
            Name::Lg => (Func::Log, None),
            Name::Third => (Func::Root, Some(Decimal { digits: "3".into(), scale: 0 })),
            Name::Fourth => (Func::Root, Some(Decimal { digits: "4".into(), scale: 0 })),
            Name::AnyRoot => (if args.len() == 1 { Func::Sqrt } else { Func::Root }, None),
            Name::Mod => return Err(Read::Nonsense),
        };
        let args = first.map(Expr::Num).into_iter().chain(args.map(|a| a.expr)).collect();
        match (inverse, head.power) {
            (Some(Known::Name(Name::Func(inverse))), _) => self.push(Expr::Call(inverse, args), depth),
            (_, Some(power)) => self.join(Op::Pow, Value { expr: Expr::Call(func, args), depth }, power),
            (_, None) => self.push(Expr::Call(func, args), depth),
        }
    }

    fn absolute(&mut self, inside: Value) -> Result<(), Read> {
        self.push(Expr::Call(Func::Abs, vec![inside.expr]), inside.depth + 1)
    }

    /// Ends the entry with a word that swallows what follows it: everything still open is closed around the word.
    fn later(&mut self, word: Word) -> Read {
        match self.close_around(word) {
            Ok(value) => Read::Done(value.expr),
            Err(end) => end,
        }
    }

    fn close_around(&mut self, word: Word) -> Result<Value, Read> {
        self.push(Expr::Later(word), 0)?;
        while let Some(item) = self.items.pop() {
            match item {
                // the power has no function to belong to any more
                Item::Open(Open::Bracket { .. }) | Item::Power(_) => {}
                Item::Open(Open::Bar) => {
                    let inside = self.pop()?;
                    self.absolute(inside)?;
                }
                Item::Open(Open::Call { head, first, .. }) => {
                    // with an argument missing, the word stands alone
                    if self.values.len().saturating_sub(first) >= head.arguments().0 {
                        let args: Vec<Value> = self.values.drain(first..).collect();
                        self.call(Head { power: None, ..head }, args)?;
                    }
                }
                Item::Function(head) => self.complete(Item::Function(Head { power: None, ..head }))?,
                item => self.complete(item)?,
            }
        }
        self.pop()
    }
}

/// Makes a percentage one of what stands before it. The signs before it go into it: in `100 + −10%` they belong to the 10.
fn make_share(e: &mut Expr) {
    let mut inner = &mut *e;
    let mut signs = 0;
    while let Expr::Neg(x) = inner {
        signs += 1;
        inner = x;
    }
    if let Expr::Percent(x) = inner {
        let part = mem::replace(&mut **x, Expr::Var(' '));
        let signed = (0..signs).fold(part, |x, _| Expr::Neg(Box::new(x)));
        *e = Expr::Share(Box::new(signed));
    }
}

/// A whole number, or its negative.
fn whole(digits: &str, negative: bool) -> Value {
    let n = Expr::Num(Decimal { digits: without_zeros(digits).into(), scale: 0 });
    if negative { Value { expr: Expr::Neg(Box::new(n)), depth: 1 } } else { Value { expr: n, depth: 0 } }
}

/// What the function becomes with `⁻¹` after its name: in `sin⁻¹ x` that is the inverse function, not 1 ÷ sin(x).
fn inverted(head: &Head) -> Option<Known> {
    let (Name::Func(f), Some(Expr::Neg(power))) = (head.name, head.power.as_ref().map(|p| &p.expr)) else {
        return None;
    };
    matches!(&**power, Expr::Num(n) if n.scale == 0 && n.digits == "1").then(|| inverse(f)).flatten()
}

/// Whether it is π, or a product or a negative that ends in one: 2π, −π.
fn ends_in_pi(mut e: &Expr) -> bool {
    while let Expr::Neg(last) | Expr::Bin(Op::Mul, _, last) = e {
        e = last;
    }
    matches!(e, Expr::Const(Const::Pi))
}
