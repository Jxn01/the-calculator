//! Numbers for the tests: the same seed always gives the same ones.
#[path = "../../../../tools/random.rs"]
mod plain;

use crate::limb::{BITS, Limb};
use crate::{Fuel, Int, Nat, Rat};
use alloc::vec::Vec;
pub use plain::Random;

impl Random {
    /// A size from 1 to `most`: half the time any size alike, half the time any order of magnitude alike.
    fn size(&mut self, most: u64) -> u64 {
        if self.below(2) == 0 {
            return 1 + self.below(most);
        }
        let magnitude = self.below(u64::from(most.ilog2()) + 1);
        (1 + self.below(2 << magnitude)).min(most)
    }

    /// A number of at most `most` bits. Half of them are built from limbs of only zeros or only ones, where carries run far.
    pub fn nat(&mut self, most: u64) -> Nat {
        let bits = self.size(most);
        let shape = self.below(12);
        let mut limbs: Vec<Limb> = (0..bits.div_ceil(u64::from(BITS)))
            .map(|i| match shape {
                0 => 0,
                1 => Limb::MAX,
                2 => Limb::MAX * (i % 2) as Limb,
                3 => Limb::MAX * ((i + 1) % 2) as Limb,
                4 => Limb::MAX * self.below(2) as Limb,
                5 => [0, 1, Limb::MAX, Limb::MAX - 1, 1 << (BITS - 1), self.next() as Limb][self.below(6) as usize],
                _ => self.next() as Limb,
            })
            .collect();
        let spare = (limbs.len() as u64 * u64::from(BITS) - bits) as u32;
        if let Some(top) = limbs.last_mut() {
            // One time in sixteen the top bit may be missing, which is also how zero comes about.
            if self.below(16) > 0 {
                *top |= 1 << (BITS - 1);
            }
            *top >>= spare;
        }
        Nat::from_limbs(limbs)
    }

    pub fn int(&mut self, most: u64) -> Int {
        let size = Int::from(self.nat(most));
        if self.below(2) == 0 { size } else { size.neg() }
    }

    pub fn rat(&mut self, most: u64) -> Rat {
        let top = self.int(most);
        loop {
            if let Ok(Some(rat)) = Rat::new(top.clone(), self.int(most), &mut Fuel::unlimited()) {
                return rat;
            }
        }
    }
}
