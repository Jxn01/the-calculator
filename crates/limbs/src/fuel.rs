//! The work budget. Every loop whose length depends on the input spends from it, so any calculation can be stopped.

use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::vec::Vec;
use core::cell::{Cell, RefCell};

/// Why a calculation stopped before it had an answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// The budget is used up; a larger one may succeed.
    Budget,
    /// The result would not fit in memory; no budget helps.
    TooBig,
}

/// The memory in use is looked at each time the budget passes a multiple of 2 to this power.
const ASK_EVERY: u32 = 20;

/// What a call costs that makes a number, however short the number is. Budgets that a calculation sets itself are multiples of this, so that
/// they stand for the same work when it is measured again.
pub const CALL: u64 = 128;

/// A budget of work units. One unit is about 0.8 ns of WebAssembly on a desktop computer; a product of two limbs takes 2/5 of one.
#[derive(Clone)]
pub struct Fuel {
    left: u64,
    limited: bool,
    depth: u8,
    /// Tells how many bytes are allocated in all. It gets the number of those that are about to be allocated, and may make room for them.
    held: Option<fn(u64) -> u64>,
    trail: Option<Rc<Trail>>,
}

/// The way back to how things were before a piece of work.
pub struct Trail {
    /// Whoever remembers things numbers them as they are made. Those from this number on belong to the work, and nobody needs their way back.
    pub since: u64,
    /// So much of the budget may go to searches that need not find anything, however many there are in this work.
    pub aside: Cell<u64>,
    steps: RefCell<Vec<Box<dyn FnOnce()>>>,
}

impl Trail {
    /// Has this done at the end of the work, before all that was given earlier.
    pub fn back(&self, step: Box<dyn FnOnce()>) {
        self.steps.borrow_mut().push(step);
    }
}

impl Fuel {
    /// The largest single allocation, in bytes, that a calculation may ask for.
    pub const MAX_ALLOC: u64 = 64 << 20;

    /// The most that may be allocated in all, in bytes, where the caller can tell how much that is.
    pub const MAX_HELD: u64 = 1 << 30;

    pub const fn new(units: u64) -> Fuel {
        Fuel { left: units, limited: true, depth: 0, held: None, trail: None }
    }

    /// A budget that also ends when more than [`Fuel::MAX_HELD`] is allocated, as told by `held`. That is called with the number of bytes to come;
    /// where there is no room for them, it says [`u64::MAX`].
    pub const fn with_held(units: u64, held: fn(u64) -> u64) -> Fuel {
        Fuel { left: units, limited: true, depth: 0, held: Some(held), trail: None }
    }

    pub const fn unlimited() -> Fuel {
        Fuel { left: u64::MAX, limited: false, depth: 0, held: None, trail: None }
    }

    /// Takes `units` from the budget. One that is too small is empty afterwards, so the caller cannot carry on with smaller steps.
    // As a call it takes no time that can be measured, and copies of it weigh 1 KB.
    #[inline(never)]
    pub fn spend(&mut self, units: u64) -> Result<(), Stop> {
        if !self.limited {
            return Ok(());
        }
        let before = self.left;
        match before.checked_sub(units) {
            Some(left) => {
                self.left = left;
                // Many small allocations are only seen here, and asking at every step would take longer than the steps.
                if (before ^ left) >> ASK_EVERY == 0 { Ok(()) } else { self.fits(0) }
            }
            None => {
                self.left = 0;
                self.fits(0).and(Err(Stop::Budget))
            }
        }
    }

    /// Asks before allocating `bytes` at once.
    #[inline]
    pub fn allow(&self, bytes: u64) -> Result<(), Stop> {
        if bytes > Self::MAX_ALLOC { Err(Stop::TooBig) } else { self.fits(bytes) }
    }

    /// Whether so many bytes fit in beside all that is held.
    fn fits(&self, bytes: u64) -> Result<(), Stop> {
        match self.held {
            Some(held) if held(bytes).saturating_add(bytes) > Self::MAX_HELD => Err(Stop::TooBig),
            _ => Ok(()),
        }
    }

    pub const fn left(&self) -> u64 {
        self.left
    }

    /// A budget of no more than `most` out of this one, and limited even if this one is not. What is spent of it is still to be taken from this one.
    pub fn part(&self, most: u64) -> Fuel {
        let left = self.left.min(most);
        Fuel { left, limited: true, depth: self.depth.saturating_add(1), held: self.held, trail: self.trail.clone() }
    }

    /// Does some work and then goes the whole [`Trail`] back.
    pub fn without_trace<T>(&mut self, since: u64, work: impl FnOnce(&mut Fuel) -> T) -> T {
        let trail = Rc::new(Trail { since, aside: Cell::new(CALL << 20), steps: RefCell::default() });
        let outer = self.trail.replace(trail.clone());
        let result = work(self);
        self.trail = outer;
        trail.steps.take().into_iter().rev().for_each(|step| step());
        result
    }

    /// Where to leave the way back for whatever is remembered now, if this work is to leave no trace.
    pub fn trail(&self) -> Option<Rc<Trail>> {
        self.trail.clone()
    }

    /// How many budgets this one is a part of, one inside the other.
    pub const fn depth(&self) -> u8 {
        self.depth
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spends_down_to_the_last_unit_and_then_stops() {
        let mut fuel = Fuel::new(10);
        assert_eq!(fuel.spend(4), Ok(()));
        assert_eq!(fuel.left(), 6);
        assert_eq!(fuel.spend(6), Ok(()));
        assert_eq!(fuel.spend(1), Err(Stop::Budget));
    }

    #[test]
    fn a_refused_spend_empties_the_budget() {
        let mut fuel = Fuel::new(10);
        assert_eq!(fuel.spend(11), Err(Stop::Budget));
        assert_eq!(fuel.left(), 0);
        assert_eq!(fuel.spend(1), Err(Stop::Budget));
    }

    #[test]
    fn a_part_ends_before_the_whole() {
        for (whole, most, least) in [(Fuel::new(10), 4, 4), (Fuel::new(10), 40, 10), (Fuel::unlimited(), 4, 4)] {
            let mut part = whole.part(most);
            assert_eq!(part.left(), least);
            assert_eq!(part.spend(least), Ok(()));
            assert_eq!(part.spend(1), Err(Stop::Budget));
        }
    }

    #[test]
    fn unlimited_never_stops() {
        let mut fuel = Fuel::unlimited();
        for _ in 0..3 {
            assert_eq!(fuel.spend(u64::MAX), Ok(()));
        }
    }

    #[test]
    fn the_way_back_is_gone_step_by_step() {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let step = |fuel: &Fuel, name| {
            let seen = seen.clone();
            fuel.trail().unwrap().back(Box::new(move || seen.borrow_mut().push(name)));
        };
        let fuel = &mut Fuel::new(10);
        fuel.without_trace(1, |fuel| {
            step(fuel, "first");
            step(&fuel.part(5), "second");
            fuel.without_trace(2, |fuel| step(fuel, "inside"));
            step(fuel, "third");
        });
        assert!(fuel.trail().is_none());
        assert_eq!(*seen.borrow(), ["inside", "third", "second", "first"]);
    }

    /// Reporters have no state of their own, so each stands for one amount.
    const NEARLY_ALL: fn(u64) -> u64 = |_| Fuel::MAX_HELD - 1000;
    const TOO_MUCH: fn(u64) -> u64 = |_| Fuel::MAX_HELD + 1;

    #[test]
    fn an_allocation_counts_together_with_what_is_held() {
        let fuel = Fuel::with_held(10, NEARLY_ALL);
        assert_eq!(fuel.allow(1000), Ok(()));
        assert_eq!(fuel.allow(1001), Err(Stop::TooBig));
        let fuel = Fuel::with_held(10, |more| if more > 500 { u64::MAX } else { 0 });
        assert_eq!(fuel.allow(500), Ok(()));
        assert_eq!(fuel.allow(501), Err(Stop::TooBig), "there is no room");
    }

    #[test]
    fn many_small_steps_notice_that_too_much_is_held() {
        let mut fuel = Fuel::with_held((3 << 20) + 5, TOO_MUCH);
        assert_eq!(fuel.spend(5), Ok(()));
        // The next unit is taken from another million.
        assert_eq!(fuel.spend(1), Err(Stop::TooBig));
        assert_eq!(fuel.left(), (3 << 20) - 1, "what is left is still there for a second try");
        let mut fuel = Fuel::with_held(3 << 20, NEARLY_ALL);
        assert_eq!(fuel.spend(2 << 20), Ok(()));
    }

    #[test]
    fn too_much_memory_is_a_better_reason_than_no_budget() {
        let mut fuel = Fuel::with_held(10, TOO_MUCH);
        assert_eq!(fuel.spend(11), Err(Stop::TooBig));
        let mut fuel = Fuel::with_held(10, NEARLY_ALL);
        assert_eq!(fuel.spend(11), Err(Stop::Budget));
    }

    #[test]
    fn an_allocation_over_the_limit_is_too_big_whatever_the_budget() {
        let fuel = Fuel::unlimited();
        assert_eq!(fuel.allow(Fuel::MAX_ALLOC), Ok(()));
        assert_eq!(fuel.allow(Fuel::MAX_ALLOC + 1), Err(Stop::TooBig));
    }
}
