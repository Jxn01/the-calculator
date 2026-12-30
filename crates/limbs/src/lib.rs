//! Rows of limbs, the digits that large whole numbers are made of: products, quotients, divisors and decimal digits. Nearly all the time of
//! a long calculation is spent here. Nothing in this crate knows a sign, a fraction or a formula.
//!
//! Every function that takes [`Fuel`] spends some before it answers. What takes none walks over its rows once.
#![no_std]
extern crate alloc;
#[cfg(test)]
extern crate std;

pub mod div;
mod fuel;
pub mod gcd;
mod lanes;
pub mod limb;
pub mod mul;
mod ntt;
pub mod radix;
#[cfg(test)]
mod tests;

pub use fuel::{CALL, Fuel, Stop};
