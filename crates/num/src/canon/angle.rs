//! Sines, cosines and the angles that belong to them.
use super::product::half;
use super::{Base, Canon, Power, Size, Term, one, ratio};
use crate::factor::{factor, is_surely_prime};
use crate::{Fuel, Int, Rat, Stop};
use alloc::rc::Rc;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;

/// `cos(n · atan x)` is worked out from `x` for an `n` up to this size.
const MOST_TIMES: u64 = 8;

/// The same for a fraction `x`, if its binary digits taken `n` times are no more than this. The angles of other fractions are such multiples,
/// so `tan(atan y)` needs them.
const LONGEST_TURN: u64 = 1 << 15;

/// The cosine and the sine of one angle.
#[derive(Clone)]
pub(crate) struct Direction {
    pub cos: Canon,
    pub sin: Canon,
}

impl Direction {
    fn ahead() -> Direction {
        Direction { cos: Canon::whole(1), sin: Canon::whole(0) }
    }

    /// The direction of the sum of two angles.
    fn turned_by(&self, other: &Direction, fuel: &mut Fuel) -> Result<Direction, Stop> {
        let cos = self.cos.mul(&other.cos, fuel)?.sub(&self.sin.mul(&other.sin, fuel)?, fuel)?;
        let sin = self.sin.mul(&other.cos, fuel)?.add(&self.cos.mul(&other.sin, fuel)?, fuel)?;
        Ok(Direction { cos, sin })
    }

    /// The direction of the angle taken `n` times.
    fn times(&self, n: u64, fuel: &mut Fuel) -> Result<Direction, Stop> {
        let mut direction = Direction::ahead();
        for index in (0..u64::BITS - n.leading_zeros()).rev() {
            direction = direction.turned_by(&direction, fuel)?;
            if n >> index & 1 == 1 {
                direction = direction.turned_by(self, fuel)?;
            }
        }
        Ok(direction)
    }
}

impl Canon {
    /// The cosine and the sine of the angle `self`.
    pub(crate) fn direction(&self, fuel: &mut Fuel) -> Result<Direction, Stop> {
        fuel.spend(1 + self.cost())?;
        let (mut turn, mut rest, mut known) = (Rc::new(Rat::from(Int::ZERO)), Vec::new(), Vec::new());
        for term in self.terms() {
            let times = term.factor.to_int().and_then(Int::to_i64).map(|times| (times.unsigned_abs(), times < 0));
            match (term.only_base(), times) {
                (Some(Base::Pi), _) => turn = term.factor,
                (Some(Base::Atan(x)), Some((times, is_back)))
                    if times <= MOST_TIMES
                        || x.as_rat().is_some_and(|x| times.saturating_mul(Size::of(x).digits) <= LONGEST_TURN) =>
                {
                    known.push((direction_of_atan(x, fuel)?, times, is_back));
                }
                (Some(Base::Asin(x)), Some((times @ ..=MOST_TIMES, is_back))) => {
                    known.push((direction_of_asin(x, fuel)?, times, is_back));
                }
                _ => rest.push(term),
            }
        }
        let rest = Canon::from_sorted(rest);
        let mut direction = if rest.is_zero() {
            Direction::ahead()
        } else if rest.starts_negative() {
            // cos(−x) = cos x and sin(−x) = −sin x
            let rest = rest.neg(fuel)?;
            Direction { cos: Base::Cos(rest.clone()).into(), sin: Canon::from(Base::Sin(rest)).neg(fuel)? }
        } else {
            Direction { cos: Base::Cos(rest.clone()).into(), sin: Base::Sin(rest).into() }
        };
        if !turn.is_zero() {
            direction = direction.turned_by(&direction_of_turn(&turn, fuel)?, fuel)?;
        }
        for (mut step, times, is_back) in known {
            if is_back {
                step.sin = step.sin.neg(fuel)?;
            }
            direction = direction.turned_by(&step.times(times, fuel)?, fuel)?;
        }
        Ok(direction)
    }

    /// `atan` or `asin` without looking for a known value. Both are odd functions.
    pub(crate) fn atan(&self, fuel: &mut Fuel) -> Result<Canon, Stop> {
        self.arc(Base::Atan, fuel)
    }

    /// For a number from −1 to 1.
    pub(crate) fn asin(&self, fuel: &mut Fuel) -> Result<Canon, Stop> {
        self.arc(Base::Asin, fuel)
    }

    fn arc(&self, of: fn(Canon) -> Base, fuel: &mut Fuel) -> Result<Canon, Stop> {
        if self.is_zero() {
            Ok(self.clone())
        } else if self.starts_negative() {
            Canon::from(of(self.neg(fuel)?)).neg(fuel)
        } else {
            Ok(of(self.clone()).into())
        }
    }
}

/// `atan x` but for a whole multiple of π/4, as a sum of angles that have nothing to do with each other; none if not all factors are found.
///
/// `atan(b ÷ a)` is the angle of `a + b i`. Whole numbers of this kind have unique factors, but for `i` and its powers: `1 + i`, whose angle is
/// π/4, and for each prime `p = u² + v²` with `u > v > 0` the two numbers `u ± v i`, whose angles are `± atan(v ÷ u)`. No other prime divides
/// `a² + b²`, and only one of the two divides `a + b i`, because `a` and `b` have no common divisor.
///
/// No sum of whole multiples of π and these angles is zero, unless all multiples are: with `n` times the angle of `p` in it, the product of all
/// `((u + v i) ÷ (u − v i))^n` would be 1, against unique factors.
pub(crate) fn angles_of_fraction(x: &Rat, fuel: &mut Fuel) -> Result<Option<Canon>, Stop> {
    // Of a longer sum of squares it is hopeless to find all factors.
    const LONGEST: u64 = 1 << 12;
    let (a, b) = (x.den(), x.num());
    if a.bits().max(b.bits()) > LONGEST {
        fuel.spend(1)?;
        return Ok(None);
    }
    let mut terms = Vec::new();
    for (prime, times) in factor(&a.mul(a, fuel)?.add(&b.mul(b, fuel)?).magnitude(), fuel)? {
        let Some(p) = prime.to_i64().filter(|_| is_surely_prime(&prime)) else { return Ok(None) };
        if p == 2 {
            continue;
        }
        let Some((u, v)) = squares(p, fuel)? else { return Ok(None) };
        // u + v i divides a + b i if p divides (a + b i) (u − v i).
        let product = a.mul(&Int::from_i64(u), fuel)?.add(&b.mul(&Int::from_i64(v), fuel)?);
        let is_back = !product.divide(&prime, fuel)?.1.is_zero();
        let times = Int::from(crate::Nat::from_u64(times));
        let base = Base::Atan(Canon::fraction(v, u, fuel)?);
        let factor = Rat::from(if is_back { times.neg() } else { times }).into();
        terms.push(Term { factor, powers: vec![Power { base, exponent: one() }] });
    }
    Canon::from_terms(terms, fuel).map(Some)
}

/// `(u, v)` with `u² + v² = p` and `u > v > 0`, which every prime `4 n + 1` has.
fn squares(p: i64, fuel: &mut Fuel) -> Result<Option<(i64, i64)>, Stop> {
    let (mut u, mut v) = (p.isqrt(), 1);
    fuel.spend(2 * u as u64)?;
    while u > v {
        match (u * u + v * v).cmp(&p) {
            Ordering::Equal => return Ok(Some((u, v))),
            Ordering::Less => v += 1,
            Ordering::Greater => u -= 1,
        }
    }
    Ok(None)
}

/// The angle lies between −π/2 and π/2, where the cosine is above zero: `cos = 1 ÷ √(1 + x²)`, `sin = x cos`.
fn direction_of_atan(x: &Canon, fuel: &mut Fuel) -> Result<Direction, Stop> {
    let square = Canon::whole(1).add(&x.mul(x, fuel)?, fuel)?;
    let cos = square.power_of_positive(&ratio(-1, 2, fuel)?, fuel)?;
    Ok(Direction { sin: x.mul(&cos, fuel)?, cos })
}

/// The angle lies between −π/2 and π/2, where the cosine is above zero: `cos = √(1 − x²)`.
fn direction_of_asin(x: &Canon, fuel: &mut Fuel) -> Result<Direction, Stop> {
    let square = Canon::whole(1).sub(&x.mul(x, fuel)?, fuel)?;
    Ok(Direction { cos: square.power_of_positive(&ratio(1, 2, fuel)?, fuel)?, sin: x.clone() })
}

/// The direction of `turn · π`.
fn direction_of_turn(turn: &Rat, fuel: &mut Fuel) -> Result<Direction, Stop> {
    let quarter = ratio(1, 2, fuel)?;
    // sin x = cos(π/2 − x)
    Ok(Direction { cos: cos_of_turn(turn, fuel)?, sin: cos_of_turn(&quarter.sub(turn, fuel)?, fuel)? })
}

/// `cos(turn · π)`.
fn cos_of_turn(turn: &Rat, fuel: &mut Fuel) -> Result<Canon, Stop> {
    let (one, half_turn) = (Rat::from(Int::ONE), ratio(1, 2, fuel)?);
    // A whole turn is 2π.
    let turns = turn.mul(&half_turn, fuel)?.floor(fuel)?;
    let mut angle = turn.sub(&turns.add(&turns).into(), fuel)?;
    // From here on between 0 and 2; cos(2π − x) = cos x.
    if angle.sub(&one, fuel)?.signum() > 0 {
        angle = one.add(&one, fuel)?.sub(&angle, fuel)?;
    }
    // Between 0 and 1; cos(π − x) = −cos x.
    if angle.sub(&half_turn, fuel)?.signum() > 0 {
        return cos_of_quarter(one.sub(&angle, fuel)?, fuel)?.neg(fuel);
    }
    cos_of_quarter(angle, fuel)
}

/// `cos(angle · π)` for an `angle` from 0 to 1/2.
fn cos_of_quarter(angle: Rat, fuel: &mut Fuel) -> Result<Canon, Stop> {
    // (a + b√c + √d) ÷ e, written as pairs of a factor and what stands under the root.
    let (parts, over): (&[(i64, i64)], i64) = match (angle.num().to_i64(), angle.den().to_i64()) {
        (Some(0), _) => (&[(1, 1)], 1),
        (Some(1), Some(2)) => (&[], 1),
        (Some(1), Some(3)) => (&[(1, 1)], 2),
        (Some(1), Some(4)) => (&[(1, 2)], 2),
        (Some(1), Some(5)) => (&[(1, 1), (1, 5)], 4),
        (Some(2), Some(5)) => (&[(-1, 1), (1, 5)], 4),
        (Some(1), Some(6)) => (&[(1, 3)], 2),
        (Some(1), Some(12)) => (&[(1, 6), (1, 2)], 4),
        (Some(5), Some(12)) => (&[(1, 6), (-1, 2)], 4),
        _ => return Ok(Base::Angle(angle.num().clone().into(), angle.den().clone().into()).into()),
    };
    let mut sum = Canon::whole(0);
    let half = ratio(1, 2, fuel)?;
    for &(factor, square) in parts {
        let root = Canon::whole(square).power_of_positive(&half, fuel)?;
        sum = sum.add(&root.mul(&Canon::fraction(factor, over, fuel)?, fuel)?, fuel)?;
    }
    Ok(sum)
}

/// `cos a cos b = ½(cos(a − b) + cos(a + b))` and its three likes, for two bases that are each a sine or cosine, or both a
/// [`Base::Angle`].
pub(super) fn product_of_waves(a: &Base, b: &Base, fuel: &mut Fuel) -> Result<Canon, Stop> {
    let sum = match (a, b) {
        (Base::Angle(top, bottom), Base::Angle(other_top, other_bottom)) => {
            let (a, b) = (turn_of(top, bottom, fuel)?, turn_of(other_top, other_bottom, fuel)?);
            cos_of_turn(&a.sub(&b, fuel)?, fuel)?.add(&cos_of_turn(&a.add(&b, fuel)?, fuel)?, fuel)?
        }
        (Base::Cos(x), Base::Cos(y)) => {
            x.sub(y, fuel)?.direction(fuel)?.cos.add(&x.add(y, fuel)?.direction(fuel)?.cos, fuel)?
        }
        (Base::Sin(x), Base::Sin(y)) => {
            x.sub(y, fuel)?.direction(fuel)?.cos.sub(&x.add(y, fuel)?.direction(fuel)?.cos, fuel)?
        }
        (Base::Sin(x), Base::Cos(y)) | (Base::Cos(y), Base::Sin(x)) => {
            x.sub(y, fuel)?.direction(fuel)?.sin.add(&x.add(y, fuel)?.direction(fuel)?.sin, fuel)?
        }
        // Nothing else gets here.
        _ => return Ok(Canon::opaque(None)),
    };
    half(sum, fuel)
}

fn turn_of(top: &Int, bottom: &Int, fuel: &mut Fuel) -> Result<Rat, Stop> {
    Rat::new(top.clone(), bottom.clone(), fuel)?.ok_or(Stop::TooBig)
}
