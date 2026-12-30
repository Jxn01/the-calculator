#[path = "../../../../tools/random.rs"]
mod random;

mod decimals;
mod products;
mod quotients;
mod stops;

use crate::limb::Limb;
use alloc::vec::Vec;
use random::Random;

/// A row of so many limbs; half of the rows are of limbs with only zeros or only ones, where carries run far and sums are largest.
pub fn row(random: &mut Random, limbs: usize) -> Vec<Limb> {
    let shape = random.below(12);
    let limb = |i| match shape {
        0 => 0,
        1 | 2 => Limb::MAX,
        3 => Limb::MAX * (i % 2) as Limb,
        4 => Limb::MAX * random.below(2) as Limb,
        5 => [0, 1, Limb::MAX, Limb::MAX - 1, 1 << 31, 943_718_401][random.below(6) as usize],
        _ => random.next() as Limb,
    };
    (0..limbs).map(limb).collect()
}
