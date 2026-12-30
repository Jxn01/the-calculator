//! Multiplication by a number-theoretic transform: limbs become the coefficients of polynomials, whose product is worked out
//! modulo three primes below 2^30.
//!
//! A transform splits the remainder modulo `x^2n − r²` into those modulo `x^n − r` and `x^n + r`, again and again, down to four
//! coefficients. There a product is short work, and going back up gives the product of the whole. No step ever mixes the lanes
//! of a vector, and nothing is put in another order.
//!
//! Uniqueness: a coefficient is a sum of at most 2^24 products below 2^64, and the primes multiply to more than 2^89.
use crate::Fuel;
use crate::lanes::{self, Lanes, Times};
use crate::limb::{BITS, Limb, Wide, high, low};
use crate::mul::add_to;
use alloc::vec;
use alloc::vec::Vec;
use core::array::from_fn;

/// Four neighbouring coefficients.
type Four = [u32; 4];

/// The longest product, in limbs.
pub(crate) const LONGEST: usize = 1 << 24;
const _: () = assert!(Fuel::MAX_ALLOC / size_of::<Limb>() as u64 <= LONGEST as u64);

/// How many times the table of roots can double, beginning with four.
const DOUBLINGS: usize = 19;

struct Field {
    p: u32,
    /// `−1 ÷ p` modulo 2^32.
    negative_inverse: u32,
    /// The first four [`Roots`].
    first: Four,
    /// What makes the next 4, 8, 16, … of them from those before.
    steps: [u32; DOUBLINGS],
}

const fn power(base: u32, mut exponent: u32, p: u32) -> u32 {
    let (mut square, mut product, p) = (base as u64, 1, p as u64);
    while exponent > 0 {
        if exponent & 1 == 1 {
            product = product * square % p;
        }
        square = square * square % p;
        exponent >>= 1;
    }
    product as u32
}

impl Field {
    const fn new(p: u32, generator: u32) -> Field {
        // Each step doubles the number of low bits that are right; any odd number begins with three.
        let mut inverse = p;
        let mut right = 3;
        while right < 32 {
            inverse = inverse.wrapping_mul(2_u32.wrapping_sub(p.wrapping_mul(inverse)));
            right *= 2;
        }
        let mut steps = [0; DOUBLINGS];
        let mut i = 0;
        while i < DOUBLINGS {
            steps[i] = power(generator, (p - 1) >> (i + 4), p);
            i += 1;
        }
        let eighth = power(generator, (p - 1) >> 3, p);
        let first = [1, power(eighth, 2, p), eighth, power(eighth, 3, p)];
        Field { p, negative_inverse: inverse.wrapping_neg(), first, steps }
    }
}

/// Rising, as [`limbs_of`] needs. `p − 1` is a multiple of 2^22, so that there are roots of one for [`LONGEST`].
const FIELDS: [Field; 3] = [Field::new(943_718_401, 7), Field::new(985_661_441, 3), Field::new(998_244_353, 3)];

/// A field with its table of roots.
///
/// The splitting begins with `x^n − 1`, node 0; node `j` splits into the nodes `2j` and `2j + 1`. Root `j` is the `r` by which
/// node `j` splits, so node `2j` is `x^n − r` and node `2j + 1` is `x^n + r`, whatever `n` is at that depth.
struct Ring {
    field: &'static Field,
    p: Lanes,
    twice: Lanes,
    /// Four roots and what [`Times`] needs with them.
    roots: Vec<[Four; 2]>,
}

impl Ring {
    /// With at least so many roots.
    fn new(field: &'static Field, count: usize) -> Ring {
        let (p, negative_inverse) = (Lanes::all(field.p), Lanes::all(field.negative_inverse));
        // Of w · 2^32 = q · p + rest both sides are known modulo 2^32 but q, so the rest gives q without a division.
        let shift = Times::new(power(2, 32, field.p), field.p);
        let with_quotients = |w: Lanes| {
            let rest = shift.apply(w, p).cut(p);
            [w.store(), rest.mul_low(negative_inverse).store()]
        };
        let fours = count.div_ceil(4);
        let mut roots = Vec::with_capacity(fours.next_power_of_two());
        roots.push(with_quotients(Lanes::load(&field.first)));
        for &step in &field.steps {
            if roots.len() >= fours {
                break;
            }
            let step = Times::new(step, field.p);
            for i in 0..roots.len() {
                let root = step.apply(Lanes::load(&roots[i][0]), p).cut(p);
                roots.push(with_quotients(root));
            }
        }
        Ring { field, p, twice: Lanes::all(2 * field.p), roots }
    }

    fn times(&self, factor: u32) -> Times {
        Times::new(factor, self.field.p)
    }

    #[inline(always)]
    fn root(&self, j: usize) -> [u32; 2] {
        let [roots, quotients] = &self.roots[j / 4];
        [roots[j % 4], quotients[j % 4]]
    }

    #[inline(always)]
    fn times_root(&self, j: usize) -> Times {
        let [root, quotient] = self.root(j);
        Times::with_quotient(root, quotient)
    }

    /// By 1 ÷ root `j`: it is the negative of the root whose place has all bits below the highest one flipped. The quotient that goes
    /// with a negative factor is the complement of the other one.
    #[inline(always)]
    fn over_root(&self, j: usize) -> Times {
        let Some(highest) = j.checked_ilog2() else { return self.times_root(0) };
        let [root, quotient] = self.root(j ^ ((1 << highest) - 1));
        Times::with_quotient(self.field.p - root, !quotient)
    }

    /// Splits `row`, the remainder at `node`, down to four coefficients each. Takes and leaves numbers below 4p.
    fn split(&self, row: &mut [Lanes], node: usize) {
        let (mut size, mut node) = (row.len(), node);
        if size > IN_CACHE {
            self.split_twice(row, node);
            return row.chunks_exact_mut(size / 4).enumerate().for_each(|(i, part)| self.split(part, 4 * node + i));
        }
        while size >= 4 {
            for (i, part) in row.chunks_exact_mut(size).enumerate() {
                self.split_twice(part, node + i);
            }
            size /= 4;
            node *= 4;
        }
        if size == 2 {
            for (i, [a, b]) in row.as_chunks_mut::<2>().0.iter_mut().enumerate() {
                let (x, y) = (a.cut(self.twice), self.times_root(node + i).apply(*b, self.p));
                *a = x.add(y);
                *b = x.add(self.twice).sub(y);
            }
        }
    }

    fn split_twice(&self, row: &mut [Lanes], node: usize) {
        let (p, twice) = (self.p, self.twice);
        let [upper, left, right] = [node, 2 * node, 2 * node + 1].map(|j| self.times_root(j));
        for (((a, b), c), d) in quarters(row) {
            let (x0, x1) = (a.cut(twice), b.cut(twice));
            let (x2, x3) = (upper.apply(*c, p), upper.apply(*d, p));
            let (y0, y1) = (x0.add(x2).cut(twice), left.apply(x1.add(x3), p));
            let (y2, y3) = (x0.add(twice).sub(x2).cut(twice), right.apply(x1.add(twice).sub(x3), p));
            *a = y0.add(y1);
            *b = y0.add(twice).sub(y1);
            *c = y2.add(y3);
            *d = y2.add(twice).sub(y3);
        }
    }

    /// Takes back what [`Ring::split`] did, but for a factor `row.len()`. Takes and leaves numbers below 2p.
    fn join(&self, row: &mut [Lanes], node: usize) {
        let whole = row.len();
        if whole > IN_CACHE {
            row.chunks_exact_mut(whole / 4).enumerate().for_each(|(i, part)| self.join(part, 4 * node + i));
            return self.join_twice(row, node);
        }
        let mut size = 1;
        if whole.ilog2() % 2 == 1 {
            for (i, [a, b]) in row.as_chunks_mut::<2>().0.iter_mut().enumerate() {
                let (x, y) = (*a, *b);
                *a = x.add(y).cut(self.twice);
                *b = self.over_root(node * (whole / 2) + i).apply(x.add(self.twice).sub(y), self.p);
            }
            size = 2;
        }
        while size < whole {
            size *= 4;
            for (i, part) in row.chunks_exact_mut(size).enumerate() {
                self.join_twice(part, node * (whole / size) + i);
            }
        }
    }

    fn join_twice(&self, row: &mut [Lanes], node: usize) {
        let (p, twice) = (self.p, self.twice);
        let [upper, left, right] = [node, 2 * node, 2 * node + 1].map(|j| self.over_root(j));
        for (((a, b), c), d) in quarters(row) {
            let (y0, y1, y2, y3) = (*a, *b, *c, *d);
            let (x0, x1) = (y0.add(y1).cut(twice), left.apply(y0.add(twice).sub(y1), p));
            let (x2, x3) = (y2.add(y3).cut(twice), right.apply(y2.add(twice).sub(y3), p));
            *a = x0.add(x2).cut(twice);
            *b = x1.add(x3).cut(twice);
            *c = upper.apply(x0.add(twice).sub(x2), p);
            *d = upper.apply(x1.add(twice).sub(x3), p);
        }
    }

    /// `row ← row · other`, or its square, each four coefficients modulo `x^4 − c`; and the factor that [`Ring::join`] leaves is
    /// taken out. Numbers below 4p become numbers below 2p.
    fn multiply(&self, row: &mut [Lanes], other: Option<&[Lanes]>, node: usize) {
        let p = self.field.p;
        // The products come out divided by 2^32.
        let scale = Wide::from(power(row.len() as u32, p - 2, p)) * Wide::from(power(2, 32, p)) % Wide::from(p);
        let scale = self.times(low(scale));
        let (row, other) = (row.as_chunks_mut::<2>().0, other.map(|other| other.as_chunks::<2>().0));
        // The roots split what had eight coefficients, so each is the c of one four and the −c of the next.
        let first = node * row.len();
        for (i, pair) in row.iter_mut().enumerate() {
            let [b, b_next] = other.map_or(*pair, |other| other[i]);
            let [a, a_next] = pair;
            let c = self.times_root(first + i);
            *a = self.product(*a, b, &scale, &c, false);
            *a_next = self.product(*a_next, b_next, &scale, &c, true);
        }
    }

    /// `a · b · scale ÷ 2^32` modulo `x^4 − c`, or `x^4 + c`.
    #[inline(always)]
    fn product(&self, a: Lanes, b: Lanes, scale: &Times, c: &Times, is_plus: bool) -> Lanes {
        let p = self.p;
        let a = a.cut(self.twice).cut(p);
        let b = scale.apply(b, p).cut(p);
        let above = c.apply(b, p).cut(p);
        let above = if is_plus { p.sub(above) } else { above };
        lanes::product(a, b, above, p, Lanes::all(self.field.negative_inverse))
    }
}

/// Rows of so many times four coefficients fit into the nearest cache, 32 KB; longer ones are split into such parts first.
const IN_CACHE: usize = 1 << 11;

type Quarters<'a> = core::iter::Zip<core::iter::Zip<core::iter::Zip<Part<'a>, Part<'a>>, Part<'a>>, Part<'a>>;
type Part<'a> = core::slice::IterMut<'a, Lanes>;

#[inline(always)]
fn quarters(row: &mut [Lanes]) -> Quarters<'_> {
    let (low, high) = row.split_at_mut(row.len() / 2);
    let (a, b) = low.split_at_mut(low.len() / 2);
    let (c, d) = high.split_at_mut(high.len() / 2);
    a.iter_mut().zip(b).zip(c).zip(d)
}

/// The polynomial by which products are reduced: `x^4main − 1`, and if there is a tail, times `x^4tail − c` with
/// `c^(main ÷ tail) = −1`. Both lengths are powers of two from 2 up, or the tail is 0.
#[derive(Clone, Copy)]
struct Shape {
    main: usize,
    tail: usize,
}

impl Shape {
    /// The smallest with room for so many coefficients: 1, 1¼ or 1½ times a power of two.
    fn for_limbs(limbs: usize) -> Shape {
        let needed = limbs.div_ceil(4).max(8);
        let main = needed.next_power_of_two() / 2;
        let tail = match needed {
            _ if needed > main + main / 2 => return Shape { main: 2 * main, tail: 0 },
            _ if needed > main + main / 4 => main / 2,
            _ => main / 4,
        };
        Shape { main, tail }
    }

    fn whole(self) -> usize {
        self.main + self.tail
    }

    /// How many roots the splitting reads, and the joining, which for the tail reads those of the nodes mirrored to its own.
    fn roots(self) -> usize {
        if self.tail > 0 { self.main } else { self.main / 2 }
    }

    /// The node of `x^4tail − c`.
    fn tail_node(self) -> usize {
        self.main.checked_div(self.tail).unwrap_or(0)
    }

    /// The remainders of `a`, split.
    fn split(self, ring: &Ring, a: &[Limb]) -> Vec<Lanes> {
        debug_assert!(self.whole() * 4 <= LONGEST);
        let mut row = vec![Lanes::all(0); self.whole()];
        let (main, tail) = row.split_at_mut(self.main);
        fold(ring, main, a, None);
        ring.split(main, 0);
        if self.tail > 0 {
            fold(ring, tail, a, Some(ring.root(self.tail_node() / 2)));
            ring.split(tail, self.tail_node());
        }
        row
    }

    /// `row ← row · other`, and back to coefficients. Numbers below 4p become numbers below 2p.
    fn finish(self, ring: &Ring, row: &mut [Lanes], other: Option<&[Lanes]>) {
        let (main, tail) = row.split_at_mut(self.main);
        ring.multiply(main, other.map(|other| &other[..self.main]), 0);
        ring.join(main, 0);
        if self.tail == 0 {
            return;
        }
        ring.multiply(tail, other.map(|other| &other[self.main..]), self.tail_node());
        ring.join(tail, self.tail_node());
        // With A and B, the remainders of the product in the main part and the tail: it is A + (x^4main − 1) · (A − B) ÷ 2,
        // because x^4main is −1 modulo the tail's polynomial.
        let (p, twice) = (ring.p, ring.twice);
        let [root, quotient] = ring.root(self.tail_node() / 2);
        let c = Times::with_quotient(root, quotient);
        let half = ring.times(ring.field.p.div_ceil(2));
        for (i, b) in tail.iter_mut().enumerate() {
            let starts = (0..self.tail_node()).rev().map(|part| main[part * self.tail + i]);
            let a = starts.reduce(|sum, part| c.apply(sum, p).add(part)).unwrap_or(twice);
            let above = half.apply(a.cut(twice).add(twice).sub(*b), p);
            *b = above;
            main[i] = main[i].add(twice).sub(above).cut(twice);
        }
    }
}

/// `row`, at first of zeros, becomes the remainder of `a` modulo `x^n − c`, `n` being its length and `c` being 1 if not given.
fn fold(ring: &Ring, row: &mut [Lanes], a: &[Limb], c: Option<[u32; 2]>) {
    let [root, quotient] = c.unwrap_or(ring.root(0));
    let c = Times::with_quotient(root, quotient);
    let reduce = |a: &Four| Lanes::load(a).cut(ring.twice.add(ring.twice)).cut(ring.twice);
    for (above, part) in a.chunks(4 * row.len()).rev().enumerate() {
        if above > 0 {
            for x in row.iter_mut() {
                *x = c.apply(*x, ring.p);
            }
        }
        let (fours, rest) = part.as_chunks::<4>();
        for (x, a) in row.iter_mut().zip(fours) {
            *x = x.add(reduce(a));
        }
        if let Some(x) = row.get_mut(fours.len()) {
            let mut last = [0; 4];
            last.iter_mut().zip(rest).for_each(|(last, &rest)| *last = rest);
            *x = x.add(reduce(&last));
        }
    }
}

/// The product of two rows, with zeros at the top; the same row twice makes a square.
pub(crate) fn mul(a: &[Limb], b: &[Limb]) -> Vec<Limb> {
    let limbs = a.len() + b.len();
    let (mut product, _) = multiply(a, b, Shape::for_limbs(limbs));
    product.truncate(limbs);
    product
}

/// The shortest length from `limbs` up at which a product may wrap around.
pub(crate) fn round(limbs: usize) -> usize {
    limbs.next_power_of_two().max(8)
}

/// What a product of up to so many limbs costs with two transforms, for a square or with a [`Split`] factor, or with three.
pub(crate) fn cost(limbs: usize, transforms: u64) -> u64 {
    let size = 4 * Shape::for_limbs(limbs).whole() as u64;
    1000 + size * (transforms * u64::from(size.next_power_of_two().ilog2()) + 18) / 2
}

/// What it costs to make a [`Split`] factor.
pub(crate) fn split_cost(limbs: usize) -> u64 {
    cost(limbs, 1)
}

/// What is left above the row comes back in at its lower end.
fn around((mut row, mut above): (Vec<Limb>, Wide)) -> Vec<Limb> {
    while above > 0 {
        for x in &mut row {
            let sum = Wide::from(*x) + Wide::from(low(above));
            above = (above >> BITS) + (sum >> BITS);
            *x = low(sum);
            if above == 0 {
                break;
            }
        }
    }
    row
}

/// A factor of several products, kept split: each product then takes two transforms instead of three.
pub(crate) struct Split {
    /// How long it is.
    limbs: usize,
    shape: Shape,
    /// As many limbs of the other factor as one product has room for.
    room: usize,
    fields: [(Ring, Vec<Lanes>); 3],
}

impl Split {
    /// For products of up to so many limbs, or, if `is_round`, modulo `2^(32·limbs) − 1` with at least as many limbs as `b` has.
    pub(crate) fn new(b: &[Limb], limbs: usize, is_round: bool) -> Split {
        debug_assert!(!is_round || b.len() <= limbs);
        let (shape, room) = if is_round {
            // Longer rows wrap around by themselves: up to 2^24 limbs their coefficients have at most twice as many products.
            (Shape { main: limbs / 4, tail: 0 }, usize::MAX)
        } else {
            let limbs = limbs.max(b.len() + 1);
            (Shape::for_limbs(limbs), limbs - b.len())
        };
        let fields = FIELDS.each_ref().map(|field| {
            let ring = Ring::new(field, shape.roots());
            let row = shape.split(&ring, b);
            (ring, row)
        });
        Split { limbs: b.len(), shape, room, fields }
    }

    /// The product with `a`, with zeros at the top, or what it is modulo `2^(32·limbs) − 1`. A row for which one product has no room
    /// is taken in pieces.
    pub(crate) fn times(&self, a: &[Limb]) -> Vec<Limb> {
        if a.len() > self.room {
            let mut out = vec![0; a.len() + self.limbs];
            for (i, piece) in a.chunks(self.room).enumerate() {
                add_to(&mut out[i * self.room..], &self.times(piece));
            }
            return out;
        }
        let [first, second, third] = self.fields.each_ref().map(|(ring, other)| {
            let mut row = self.shape.split(ring, a);
            self.shape.finish(ring, &mut row, Some(other));
            row
        });
        around(limbs_of(&first, &second, &third))
    }
}

/// The limbs of the product modulo `2^(32·n) − 1` for the shape's `n`, and what is left above them. One prime after the other, so
/// that at most four rows are needed at a time.
fn multiply(a: &[Limb], b: &[Limb], shape: Shape) -> (Vec<Limb>, Wide) {
    let [first, second, third] = FIELDS.each_ref().map(|field| {
        let ring = Ring::new(field, shape.roots());
        let mut row = shape.split(&ring, a);
        let other = (!core::ptr::eq(a, b)).then(|| shape.split(&ring, b));
        shape.finish(&ring, &mut row, other.as_deref());
        row
    });
    limbs_of(&first, &second, &third)
}

/// The numbers below the product of the primes that leave these remainders, added up as limbs, and what is left above the row.
fn limbs_of(first: &[Lanes], second: &[Lanes], third: &[Lanes]) -> (Vec<Limb>, Wide) {
    let [p1, p2, p3] = FIELDS.each_ref().map(|field| field.p);
    let over = |divisor: u32, p: u32| Times::new(power(divisor % p, p - 2, p), p);
    let (over_1_in_2, over_1_in_3, over_2_in_3) = (over(p1, p2), over(p1, p3), over(p2, p3));
    let [lanes_1, lanes_2, lanes_3] = [p1, p2, p3].map(Lanes::all);
    let (p1, p12) = (Wide::from(p1), Wide::from(p1) * Wide::from(p2));
    let (mut limbs, mut carry) = (Vec::with_capacity(4 * first.len()), 0);
    for ((x1, x2), x3) in first.iter().zip(second).zip(third) {
        // The number is d1 + p1·d2 + p1·p2·d3 with each digit below its prime.
        let d1 = x1.cut(lanes_1);
        let d2 = over_1_in_2.apply(x2.add(lanes_2).sub(d1), lanes_2).cut(lanes_2);
        let d3 = over_1_in_3.apply(x3.add(lanes_3).sub(d1), lanes_3);
        let d3 = over_2_in_3.apply(d3.add(lanes_3).sub(d2), lanes_3).cut(lanes_3);
        let (d1, d2, d3) = (d1.store(), d2.store(), d3.store());
        limbs.extend_from_slice(&from_fn::<_, 4, _>(|i| {
            let (d1, d2, d3) = (Wide::from(d1[i]), Wide::from(d2[i]), Wide::from(d3[i]));
            let sum = d1 + p1 * d2 + Wide::from(low(p12)) * d3 + carry;
            carry = Wide::from(high(sum)) + Wide::from(high(p12)) * d3;
            low(sum)
        }));
    }
    (limbs, carry)
}
