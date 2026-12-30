//! Exact numbers: whole numbers of any size, fractions, and real numbers to any precision.
//!
//! Every function that takes [`Fuel`] spends some before it answers, at least the length of the numbers it walks over, also when the
//! answer is none. Every function without a `fuel` parameter is free of charge and only walks over its operands, once or a few times:
//! adding, subtracting, comparing and shifting down, but also `neg`, `abs`, `magnitude` and `trailing_zeros`. A loop made only of these
//! spends by itself.
#![no_std]
extern crate alloc;
#[cfg(test)]
extern crate std;

mod bound;
pub mod canon;
pub mod consts;
pub mod factor;
pub mod int;
pub mod nat;
pub mod rat;
pub mod real;
mod root;
#[cfg(test)]
mod tests;
pub mod value;

pub use canon::{Canon, ExactForm};
pub use int::Int;
pub use limbs::{CALL, Fuel, Stop};
pub use nat::Nat;
pub use rat::Rat;
pub use real::{Real, Sign};
pub use value::{Known, Outcome, Value};

use limbs::{div, gcd, limb, mul, radix};
