//! Real numbers, worked out to as many binary digits as someone asks for.
//!
//! A [`Real`] is an operation on other numbers, down to fractions and constants. Asked for a precision, it asks its operands for what it
//! needs and remembers the result, so a number used in many places is worked out once, and fewer digits than before cost nothing.
//! Operands wait in a list instead of on the stack: however deep an expression is, it is worked out and dropped in little room.
mod functions;
mod operations;
mod series;
#[cfg(test)]
mod tests;

use crate::{CALL, Fuel, Int, Rat, Stop};
use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::vec::Vec;
use core::cell::{Cell, RefCell};
use core::sync::atomic::{AtomicU64, Ordering::Relaxed};
use functions::Constants;
use operations::Operation;

/// The sign of a number that is not zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    Negative,
    Positive,
}

/// A real number. A copy shares everything with the original, also what is worked out later.
///
/// Some operations are not defined for all numbers, and the caller has made sure of that before: see [`Real::inv`], [`Real::root`] and
/// [`Real::ln`]. A number built against this has no value, and every question about it ends with a [`Stop`], at the latest when the
/// budget is used up.
#[derive(Clone)]
pub struct Real(Rc<Node>);

struct Node {
    operation: Operation,
    /// How many units the remembered value may be off: 1, but in a sum 1 for each number that is added.
    /// Rounding every partial sum instead would ask for more digits with every step down a long sum.
    looseness: u64,
    /// The size is at most 2^top. Known from the first question on.
    top: Cell<Option<i64>>,
    best: RefCell<Option<Approximation>>,
    /// Numbers are counted as they are made. During work that leaves no trace, one that was there before counts as made at its beginning
    /// from when its way back is known.
    made: Cell<u64>,
}

static MADE: AtomicU64 = AtomicU64::new(0);

/// The number times 2^bits is at most the node's `looseness` away from `value`.
#[derive(Clone)]
struct Approximation {
    bits: i64,
    value: Int,
}

/// Looser sums are rounded. The limit keeps the digits this costs below 34.
const MOST_LOOSENESS: u64 = 1 << 32;

/// No precision and no size beyond 2^±LIMIT. A few such exponents can be added without a thought of overflow.
const LIMIT: i64 = 1 << 60;

/// Binary digits after the point that tell nearly every number from zero.
pub(crate) const FIRST_LOOK: i64 = 64;

/// Digits that are taken for granted before anything is known about the size of a number.
const MOST_EXPECTED: i64 = 1 << 12;

/// Something to find out about a number and to remember there.
#[derive(Clone, Copy)]
enum Ask {
    /// The bound `top`. Where that takes the value of an operand, it is worked out as if the number itself were wanted to so many digits.
    /// This is what will be asked next, so the value is there by then. In a long chain, where every link needs a few digits more than the
    /// one before, all would otherwise be worked out again for each link.
    Top(i64),
    /// The value times 2^bits, as exactly as the node remembers it.
    Value(i64),
}

/// Why something cannot be worked out right now.
enum Pause<'a> {
    First(&'a Real, Ask),
    Stop(Stop),
}

impl From<Stop> for Pause<'_> {
    fn from(stop: Stop) -> Self {
        Pause::Stop(stop)
    }
}

/// The highest binary digit of a number that is not zero: `2^bit ≤ |x| < 2^(bit + 2)`.
struct Lead {
    bit: i64,
    sign: Sign,
}

/// What an evaluation carries along.
struct Work<'f> {
    fuel: &'f mut Fuel,
    constants: Constants,
}

impl Real {
    fn new(operation: Operation) -> Real {
        let looseness = operation.looseness();
        let made = Cell::new(MADE.fetch_add(1, Relaxed));
        Real(Rc::new(Node { operation, looseness, top: Cell::new(None), best: RefCell::new(None), made }))
    }

    /// Does some work, after which every number knows as much of itself as before. With more digits at hand a look would go further for the
    /// same price, and what is said of a number would depend on what was asked before.
    pub fn without_trace<T>(fuel: &mut Fuel, work: impl FnOnce(&mut Fuel) -> T) -> T {
        fuel.without_trace(MADE.fetch_add(1, Relaxed), work)
    }

    /// A fraction. One that is shared stays shared, however long it is.
    pub fn from_rat(value: impl Into<Rc<Rat>>) -> Real {
        Real::new(Operation::Rat(value.into()))
    }

    pub fn pi() -> Real {
        Real::new(Operation::Pi)
    }

    pub fn add(&self, other: &Real) -> Real {
        Real::new(Operation::Add(self.clone(), other.clone()))
    }

    pub fn neg(&self) -> Real {
        Real::new(Operation::Neg(self.clone()))
    }

    /// Of `1 · n!` the logarithm would not be known, though that of `n!` is.
    pub fn mul(&self, other: &Real) -> Real {
        if self.is_whole(1) { other.clone() } else { Real::new(Operation::Mul(self.clone(), other.clone())) }
    }

    /// `1 ÷ self`, for a number that is not zero.
    pub fn inv(&self) -> Real {
        Real::new(Operation::Inv(self.clone()))
    }

    /// The `k`-th root of a number that is not negative, `k` not zero. A number below zero counts as zero as long as the digits that a
    /// question takes do not show the difference.
    pub fn root(&self, k: u32) -> Real {
        if k == 1 { self.clone() } else { Real::new(Operation::Root(self.clone(), k)) }
    }

    /// e to the power of the number, for a number from −2^40 to 2^40. Above it, every question about the power ends with [`Stop::TooBig`];
    /// below it, the power is only known to be less than 2^−(2^40), and questions about smaller digits end the same way.
    pub fn exp(&self) -> Real {
        Real::new(if self.is_whole(1) { Operation::E } else { Operation::Exp(self.clone()) })
    }

    /// `ln n!` for a whole number `n` from zero up, by Stirling's series:
    /// `ln n! = (n + 1/2) ln n − n + ln(2π) ÷ 2 + Σ B(2k) ÷ (2k (2k − 1) n^(2k − 1))`.
    ///
    /// The series does not reach every number of digits; for a `n` of 40 binary digits it ends near 60,000 of them.
    pub fn ln_factorial(n: &Int, fuel: &mut Fuel) -> Result<Real, Stop> {
        const LARGEST_IN_HAND: u64 = 1 << 10;
        fuel.spend(1 + n.bits() / 32)?;
        if let Some(n) = n.to_i64().and_then(|n| u64::try_from(n).ok()).filter(|n| *n <= LARGEST_IN_HAND) {
            return Ok(Real::from_rat(Rat::from(Int::factorial(n, fuel)?)).ln());
        }
        if n.signum() < 0 { Err(Stop::TooBig) } else { Ok(Real::by_stirling(n.clone().into())) }
    }

    /// For an `n` above zero.
    fn by_stirling(n: Rc<Int>) -> Real {
        let whole = |value: Int| Real::from_rat(Rat::from(value));
        let half = whole(Int::from_i64(2)).inv();
        let (n, series) = (whole(Int::clone(&n)), Real::new(Operation::Stirling(n)));
        let root = whole(Int::from_i64(2)).mul(&Real::pi()).ln().mul(&half);
        n.add(&half).mul(&n.ln()).add(&n.neg()).add(&root).add(&series)
    }

    /// `n!` for an `n` of 2^16 or more. Its first digits come from the logarithm, for which a smaller `n` has too few, and all others, if there are
    /// not too many, from the product.
    pub(crate) fn factorial(n: Rc<Int>) -> Real {
        let by_logarithm = Real::by_stirling(n.clone()).exp();
        Real::new(Operation::Factorial(n.clone(), by_logarithm, Real::new(Operation::Product(n))))
    }

    /// Some number above zero and below 2^−(2^40). No digit of it can be had.
    pub(crate) fn almost_zero() -> Real {
        Real::new(Operation::AlmostZero)
    }

    /// The natural logarithm of a number above zero.
    pub fn ln(&self) -> Real {
        match &self.0.operation {
            Operation::Exp(x) => x.clone(),
            Operation::Factorial(_, by_logarithm, _) => by_logarithm.ln(),
            _ => Real::new(if self.is_whole(2) { Operation::Ln2 } else { Operation::Ln(self.clone()) }),
        }
    }

    pub fn sin(&self) -> Real {
        Real::new(Operation::Sin(self.clone()))
    }

    pub fn cos(&self) -> Real {
        Real::new(Operation::Cos(self.clone()))
    }

    pub fn atan(&self) -> Real {
        Real::new(Operation::Atan(self.clone()))
    }

    fn is_whole(&self, value: i64) -> bool {
        matches!(&self.0.operation, Operation::Rat(rat) if rat.to_int().and_then(Int::to_i64) == Some(value))
    }

    fn is_same(&self, other: &Real) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    /// A whole number `a` with `|self · 2^bits − a| ≤ 1`. With negative `bits` only the leading digits of a large number are worked out.
    pub fn approx(&self, bits: i64, fuel: &mut Fuel) -> Result<Int, Stop> {
        let value = settle(|| self.value(bits), fuel)?;
        fuel.spend(value.bits() / 32)?;
        Ok(value)
    }

    /// The sign, or none if the number cannot be told from zero at `bits` binary digits after the point: then `|self| ≤ 2^(1 − bits)`.
    pub fn sign_within(&self, bits: i64, fuel: &mut Fuel) -> Result<Option<Sign>, Stop> {
        Ok(settle(|| self.lead(i64::MIN, bits), fuel)?.map(|lead| lead.sign))
    }

    /// The sign, if the number is not much smaller than the numbers it is made of. A long one that is may be looked at down to the point, but
    /// only when nothing else helps: it takes all the digits of its parts.
    pub(crate) fn sign_at_first_look(&self, fuel: &mut Fuel) -> Result<Option<Sign>, Stop> {
        let look = || self.lead(i64::MIN, FIRST_LOOK.min(MOST_EXPECTED - self.first_top(i64::MIN)?));
        Ok(settle(look, fuel)?.map(|lead| lead.sign))
    }

    /// The place `m` of the highest binary digit, or one less: `2^m ≤ |self| < 2^(m + 2)`. None if `|self| ≤ 2^(floor + 1)`, as far as
    /// can be told at 2^floor.
    pub fn msb(&self, floor: i64, fuel: &mut Fuel) -> Result<Option<i64>, Stop> {
        self.place(floor, i64::MAX, fuel)
    }

    /// The same, but also none if the number is that many digits smaller than its first bound.
    fn place(&self, floor: i64, below: i64, fuel: &mut Fuel) -> Result<Option<i64>, Stop> {
        let look = || {
            let limit = below.saturating_sub(self.first_top(i64::MIN)?);
            self.lead(i64::MIN, limit.min(floor.saturating_neg()))
        };
        Ok(settle(look, fuel)?.map(|lead| lead.bit))
    }

    /// Digits that the remembered value has beyond those it can answer for with an error of 1: rounding takes half a unit, so what is
    /// left of the looseness has to fit in the other half.
    fn spare(&self) -> i64 {
        if self.0.looseness == 1 { 0 } else { loose_digits(self.0.looseness) + 1 }
    }

    /// The number times 2^bits with an error of at most 1.
    fn value(&self, bits: i64) -> Result<Int, Pause<'_>> {
        self.recall(bits, self.spare())
    }

    /// The number times 2^bits with an error of at most `looseness`.
    fn loose_value(&self, bits: i64) -> Result<Int, Pause<'_>> {
        self.recall(bits, 0)
    }

    /// Dropping digits divides the error and adds half a unit, so it never makes an error of 1 or more larger. Nobody pays for the digits
    /// dropped, so they are not read either.
    fn recall(&self, bits: i64, spare: i64) -> Result<Int, Pause<'_>> {
        match &*self.0.best.borrow() {
            Some(best) if best.bits >= bits.saturating_add(spare) => {
                Ok(best.value.shr_rounded(best.bits.abs_diff(bits)))
            }
            _ => Err(self.first(bits, spare)),
        }
    }

    /// Has [`Real::value`] worked out, without taking it.
    fn prepare(&self, bits: i64) -> Result<(), Pause<'_>> {
        match &*self.0.best.borrow() {
            Some(best) if best.bits >= bits.saturating_add(self.spare()) => Ok(()),
            _ => Err(self.first(bits, self.spare())),
        }
    }

    /// Has the value worked out before going on.
    fn first(&self, bits: i64, spare: i64) -> Pause<'_> {
        if bits > LIMIT { Pause::Stop(Stop::TooBig) } else { Pause::First(self, Ask::Value(bits.max(-LIMIT) + spare)) }
    }

    /// `|self| ≤ 2^top`. The caller expects to ask for the value to `bits` digits next.
    fn top(&self, bits: i64) -> Result<i64, Pause<'_>> {
        self.loose_top(bits.saturating_add(self.spare()))
    }

    /// The same for a caller who expects to ask for the [`Real::loose_value`].
    fn loose_top(&self, bits: i64) -> Result<i64, Pause<'_>> {
        let top = self.first_top(bits)?;
        Ok(self.0.best.borrow().as_ref().map_or(top, |best| {
            // The size of the value is below 2^its length, so with an error of 1 it is still at most that.
            let length = best.value.bits() as i64;
            let length = if self.0.looseness == 1 { length } else { length.max(loose_digits(self.0.looseness)) + 1 };
            top.min(length - best.bits)
        }))
    }

    /// Like [`Real::top`], but never far off for a large number. The bound of a product adds up those of its factors, and with them how
    /// far these are off: without a look at the value, that would double with every squaring.
    fn close_top(&self, bits: i64) -> Result<i64, Pause<'_>> {
        let top = self.top(bits)?;
        if top > 64 {
            self.lead(8 - top, 0)?;
        }
        self.top(bits)
    }

    /// The same for a number that is squared, whatever its size. It may be zero, so how deep the look goes depends only on the first bound:
    /// a product was made from close bounds, and in a sum more may cancel. Below `DEEPEST` the bound may be that of a power of e that nobody
    /// can work out.
    fn close_top_of_factor(&self, bits: i64) -> Result<i64, Pause<'_>> {
        const DEEPEST: i64 = -1 << 39;
        let first = self.first_top(bits)?;
        if (DEEPEST..=64).contains(&first) {
            let further = if let Operation::Mul(..) = self.0.operation { 8 } else { 72 };
            // No less deep than the value will be needed: each link of a long chain is to be worked out once.
            self.lead(bits, bits.max(further - first))?;
        }
        self.close_top(bits)
    }

    /// A bound for each of the n numbers that are added in a sum, and for any other number itself. The whole is at most n times as large
    /// as this. Going by the bound of the whole instead, a long sum would seem to become twice as large with every step.
    fn top_of_terms(&self, bits: i64) -> Result<i64, Pause<'_>> {
        if self.0.looseness == 1 {
            self.loose_top(bits)
        } else {
            // The first bound of a sum was made from those of its terms by adding just this.
            Ok(self.first_top(bits)? - loose_digits(self.0.looseness))
        }
    }

    /// The bound that the operation gives, which does not get better with more digits.
    fn first_top(&self, bits: i64) -> Result<i64, Pause<'_>> {
        self.0.top.get().ok_or(Pause::First(self, Ask::Top(bits.clamp(-LIMIT, LIMIT))))
    }

    /// The highest digit, looked for first at `first` binary digits after the point and then ever deeper; none if there is nothing down
    /// to `limit`, and so `|self| ≤ 2^(1 − limit)`.
    fn lead(&self, first: i64, limit: i64) -> Result<Option<Lead>, Pause<'_>> {
        let top = self.first_top(first.saturating_add(self.spare()))?;
        let mut next = first.max(8 - top);
        if let Some(best) = &*self.0.best.borrow() {
            // The first digits say enough, however long the value is.
            let dropped = self.spare().max(best.value.bits() as i64 - 60);
            let bits = best.bits - dropped;
            let value = best.value.shr_rounded(dropped.unsigned_abs());
            // The number times 2^bits is at least this large. Two more are less than four times as many.
            let sure = value.abs().sub(&Int::ONE);
            if sure.signum() > 0 {
                let sign = if value.signum() < 0 { Sign::Negative } else { Sign::Positive };
                return Ok(Some(Lead { bit: sure.bits() as i64 - 1 - bits, sign }));
            }
            if bits >= limit {
                return Ok(None);
            }
            // Twice as far below the top as last time.
            next = next.max(2 * bits + top);
        }
        Err(self.first(next.min(limit), self.spare()))
    }
}

impl Real {
    fn work_out(&self, ask: Ask, work: &mut Work) -> Result<(), Pause<'_>> {
        let top = match self.0.top.get() {
            Some(top) => top,
            None => {
                let top = self.0.operation.top(match ask {
                    Ask::Top(bits) => bits,
                    // Many digits after the point may be few digits of a tiny number, and then operands do not need as many.
                    Ask::Value(bits) => bits.min(MOST_EXPECTED),
                })?;
                if top > LIMIT {
                    return Err(Stop::TooBig.into());
                }
                self.learn(top.max(-LIMIT), None, work.fuel);
                top.max(-LIMIT)
            }
        };
        if let Ask::Value(bits) = ask {
            // The value has at most so many binary digits; without any it is at most 1, and zero is close enough.
            let size = u64::try_from(bits + top).unwrap_or(0);
            let value = if size == 0 {
                Int::ZERO
            } else {
                work.fuel.allow(size / 8)?;
                work.fuel.spend(size / 32)?;
                self.0.operation.value(bits, size, work)?
            };
            self.learn(top, Some(Approximation { bits, value }), work.fuel);
        }
        Ok(())
    }

    fn learn(&self, top: i64, best: Option<Approximation>, fuel: &Fuel) {
        let Real(node) = self;
        let (top, best) = (node.top.replace(Some(top)), node.best.replace(best));
        if let Some(trail) = fuel.trail()
            && node.made.get() < trail.since
        {
            let (made, node) = (node.made.replace(trail.since), node.clone());
            trail.back(Box::new(move || {
                node.made.set(made);
                node.top.set(top);
                node.best.replace(best);
            }));
        }
    }
}

/// The looseness is at most 2 to this power.
fn loose_digits(looseness: u64) -> i64 {
    (looseness - 1).bit_width().into()
}

/// Answers a question by first answering all that it depends on. Results are written into the nodes only when they are complete, so
/// after a stop everything found so far still holds.
fn settle<'a, T>(question: impl Fn() -> Result<T, Pause<'a>>, fuel: &mut Fuel) -> Result<T, Stop> {
    let mut work = Work { fuel, constants: Constants::default() };
    let mut open: Vec<(&Real, Ask)> = Vec::new();
    loop {
        work.fuel.spend(CALL)?;
        let pause = match open.last() {
            None => match question() {
                Ok(answer) => return Ok(answer),
                Err(pause) => pause,
            },
            Some((real, ask)) => match real.work_out(*ask, &mut work) {
                Ok(()) => {
                    open.pop();
                    continue;
                }
                Err(pause) => pause,
            },
        };
        match pause {
            Pause::First(real, ask) => open.push((real, ask)),
            Pause::Stop(stop) => return Err(stop),
        }
    }
}

impl Drop for Node {
    /// Operands that nobody else holds are taken out before they are dropped, so that a long chain does not fill the stack.
    fn drop(&mut self) {
        let mut orphans = Vec::new();
        self.operation.take_operands(&mut orphans);
        while let Some(real) = orphans.pop() {
            if let Some(mut node) = Rc::into_inner(real.0) {
                node.operation.take_operands(&mut orphans);
            }
        }
    }
}
