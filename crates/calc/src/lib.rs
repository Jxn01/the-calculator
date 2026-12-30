//! Evaluates what was read and says it in one reply.
#![no_std]
extern crate alloc;
#[cfg(test)]
extern crate std;

#[cfg(test)]
#[path = "../../../tools/clock.rs"]
mod clock;
mod eval;
mod huge;
mod number;
mod reply;
mod show;

pub use eval::{Calculator, eval};
pub use lang::Locale;
pub use reply::{Long, Reply, Said, Written};
