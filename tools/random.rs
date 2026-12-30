//! Numbers for the tests, included by path: the same seed always gives the same ones.

/// SplitMix64: neighbouring seeds give unrelated sequences, so a test can count its seeds up.
pub struct Random {
    seed: u64,
    state: u64,
}

/// A failure inside the library knows nothing of seeds, so the seed is told from here.
impl Drop for Random {
    fn drop(&mut self) {
        if std::thread::panicking() {
            std::eprintln!("failed with the numbers of seed {}", self.seed);
        }
    }
}

impl Random {
    pub fn new(seed: u64) -> Random {
        Random { seed, state: seed }
    }

    pub fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, end: u64) -> u64 {
        self.next() % end
    }
}
