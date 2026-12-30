//! Four numbers of 32 bits at once: with vector instructions in WebAssembly, and in plain steps elsewhere. The plain version also
//! checks in tests that no lane ever leaves its range.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use plain::{Lanes, Times, product};
#[cfg(target_arch = "wasm32")]
pub(crate) use vector::{Lanes, Times, product};

#[cfg(target_arch = "wasm32")]
mod vector {
    use core::arch::wasm32::*;

    #[derive(Clone, Copy)]
    pub struct Lanes(v128);

    impl Lanes {
        #[inline(always)]
        pub fn all(x: u32) -> Lanes {
            Lanes(u32x4_splat(x))
        }

        #[inline(always)]
        pub fn load(x: &[u32; 4]) -> Lanes {
            Lanes(u32x4(x[0], x[1], x[2], x[3]))
        }

        #[inline(always)]
        pub fn store(self) -> [u32; 4] {
            let x = self.0;
            [
                u32x4_extract_lane::<0>(x),
                u32x4_extract_lane::<1>(x),
                u32x4_extract_lane::<2>(x),
                u32x4_extract_lane::<3>(x),
            ]
        }

        #[inline(always)]
        pub fn add(self, other: Lanes) -> Lanes {
            Lanes(u32x4_add(self.0, other.0))
        }

        #[inline(always)]
        pub fn sub(self, other: Lanes) -> Lanes {
            Lanes(u32x4_sub(self.0, other.0))
        }

        /// The low half of the product.
        #[inline(always)]
        pub fn mul_low(self, other: Lanes) -> Lanes {
            Lanes(u32x4_mul(self.0, other.0))
        }

        /// Less `m` where that is not below zero.
        #[inline(always)]
        pub fn cut(self, m: Lanes) -> Lanes {
            Lanes(u32x4_min(self.0, u32x4_sub(self.0, m.0)))
        }
    }

    /// The same vector, but the compiler does not know it. Otherwise it widens a constant factor once, before the loop, or halves of
    /// different vectors, and is left with products of 64-bit lanes, which processors lack: they take twice as long.
    #[inline(always)]
    fn opaque(x: &v128) -> v128 {
        // SAFETY: both reads go through references. The address is read as volatile, so nothing is known about what it leads to.
        unsafe { v128_load(core::ptr::read_volatile(&core::ptr::from_ref(x))) }
    }

    /// Multiplication by one number modulo a prime.
    pub struct Times {
        factor: Lanes,
        quotient: Lanes,
    }

    impl Times {
        /// The quotient is `factor · 2^32 ÷ p`, rounded down.
        #[inline(always)]
        pub fn with_quotient(factor: u32, quotient: u32) -> Times {
            Times { factor: Lanes::all(factor), quotient: Lanes::all(quotient) }
        }

        /// `x · factor` modulo `p`, below 2p, for any `x` (Shoup).
        #[inline(always)]
        pub fn apply(&self, x: Lanes, p: Lanes) -> Lanes {
            let quotient = opaque(&self.quotient.0);
            let (low, high) = (u64x2_extmul_low_u32x4(x.0, quotient), u64x2_extmul_high_u32x4(x.0, quotient));
            let times = Lanes(u32x4_shuffle::<1, 3, 5, 7>(low, high));
            x.mul_low(self.factor).sub(times.mul_low(p))
        }
    }

    /// `a · b ÷ 2^32` modulo `x^4 − c` and `p`, below 2p. `above` is `c · b`; none of the three is over `p` (Montgomery).
    #[inline(always)]
    pub fn product(a: Lanes, b: Lanes, above: Lanes, p: Lanes, negative_inverse: Lanes) -> Lanes {
        let (a, b, above) = (a.0, b.0, above.0);
        let zero = opaque(&u32x4_splat(0));
        let hidden = |x| v128_or(x, zero);
        let (a01, a23) = (hidden(u32x4_shuffle::<0, 0, 1, 1>(a, a)), hidden(u32x4_shuffle::<2, 2, 3, 3>(a, a)));
        let sum = |row_01, row_23| {
            let sum_01 = u64x2_add(u64x2_extmul_low_u32x4(a01, row_01), u64x2_extmul_high_u32x4(a01, row_01));
            let sum_23 = u64x2_add(u64x2_extmul_low_u32x4(a23, row_23), u64x2_extmul_high_u32x4(a23, row_23));
            u64x2_add(sum_01, sum_23)
        };
        let middle = hidden(u32x4_shuffle::<0, 1, 7, 0>(b, above));
        let low = sum(middle, hidden(u32x4_shuffle::<6, 7, 5, 6>(b, above)));
        let high = sum(hidden(u32x4_shuffle::<2, 3, 1, 2>(b, b)), middle);
        let times = Lanes(u32x4_shuffle::<0, 2, 4, 6>(low, high)).mul_low(negative_inverse).0;
        let p = opaque(&p.0);
        let (low, high) =
            (u64x2_add(low, u64x2_extmul_low_u32x4(times, p)), u64x2_add(high, u64x2_extmul_high_u32x4(times, p)));
        Lanes(u32x4_shuffle::<1, 3, 5, 7>(low, high))
    }
}

/// The same without vector instructions.
#[cfg(not(target_arch = "wasm32"))]
mod plain {
    use core::array::from_fn;

    #[derive(Clone, Copy)]
    pub struct Lanes([u32; 4]);

    impl Lanes {
        #[inline(always)]
        pub fn all(x: u32) -> Lanes {
            Lanes([x; 4])
        }

        #[inline(always)]
        pub fn load(x: &[u32; 4]) -> Lanes {
            Lanes(*x)
        }

        #[inline(always)]
        pub fn store(self) -> [u32; 4] {
            self.0
        }

        #[inline(always)]
        pub fn add(self, other: Lanes) -> Lanes {
            Lanes(from_fn(|i| self.0[i] + other.0[i]))
        }

        #[inline(always)]
        pub fn sub(self, other: Lanes) -> Lanes {
            Lanes(from_fn(|i| self.0[i] - other.0[i]))
        }

        #[inline(always)]
        pub fn mul_low(self, other: Lanes) -> Lanes {
            Lanes(from_fn(|i| self.0[i].wrapping_mul(other.0[i])))
        }

        #[inline(always)]
        pub fn cut(self, m: Lanes) -> Lanes {
            Lanes(from_fn(|i| self.0[i].min(self.0[i].wrapping_sub(m.0[i]))))
        }
    }

    pub struct Times {
        factor: u32,
        quotient: u32,
    }

    impl Times {
        #[inline(always)]
        pub fn with_quotient(factor: u32, quotient: u32) -> Times {
            Times { factor, quotient }
        }

        #[inline(always)]
        pub fn apply(&self, x: Lanes, p: Lanes) -> Lanes {
            Lanes(from_fn(|i| {
                let times = ((u64::from(x.0[i]) * u64::from(self.quotient)) >> 32) as u32;
                x.0[i].wrapping_mul(self.factor).wrapping_sub(times.wrapping_mul(p.0[i]))
            }))
        }
    }

    #[inline(always)]
    pub fn product(a: Lanes, b: Lanes, above: Lanes, p: Lanes, negative_inverse: Lanes) -> Lanes {
        Lanes(from_fn(|i| {
            let sum: u64 = (0..4)
                .map(|j| u64::from(a.0[j]) * u64::from(if j <= i { b.0[i - j] } else { above.0[4 + i - j] }))
                .sum();
            let times = (sum as u32).wrapping_mul(negative_inverse.0[i]);
            ((sum + u64::from(times) * u64::from(p.0[i])) >> 32) as u32
        }))
    }
}

impl Times {
    /// By `factor`, which is below `p`.
    pub(crate) fn new(factor: u32, p: u32) -> Times {
        Times::with_quotient(factor, ((u64::from(factor) << 32) / u64::from(p)) as u32)
    }
}
