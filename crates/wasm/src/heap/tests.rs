use super::*;
use std::vec::Vec;

/// A stretch inside one large vector.
struct Stretch {
    room: Vec<u64>,
    used: usize,
    /// How much is added at a time.
    piece: usize,
}

impl Memory for Stretch {
    fn start(&self) -> *mut u8 {
        self.room.as_ptr().cast_mut().cast()
    }

    fn grow(&mut self, bytes: usize) -> Option<usize> {
        let more = bytes.next_multiple_of(self.piece);
        (self.used + more <= self.room.len() * 8).then(|| {
            self.used += more;
            more
        })
    }
}

fn heap(length: usize, piece: usize) -> Heap<Stretch> {
    Heap::new(Stretch { room: std::vec![0; length / 8], used: 0, piece })
}

struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as usize % limit
    }

    /// Short ones are as likely as long ones.
    fn size(&mut self, digits: usize) -> usize {
        let limit = 1 << self.below(digits);
        self.below(limit) + 1
    }
}

/// Bytes that a test has, all with one value.
struct Taken {
    at: *mut u8,
    size: usize,
    value: u8,
}

impl Taken {
    fn bytes(&mut self) -> &mut [u8] {
        // SAFETY: the heap has given these bytes to this test, and nobody else has them. That is what is tested.
        unsafe { core::slice::from_raw_parts_mut(self.at, self.size) }
    }

    fn check(&mut self) {
        let value = self.value;
        assert!(self.bytes().iter().all(|byte| *byte == value), "somebody else wrote into {:?}", self.at);
    }
}

/// Walks over all blocks: each begins where the last one ends, no two free ones are side by side, and all free ones are in their lists. Those that
/// wait count as in use.
fn walk(heap: &Heap<Stretch>) -> (usize, usize) {
    let (mut blocks, mut free, mut before) = (0, 0, true);
    let mut block = HEADER;
    let end = heap.end.unwrap();
    while block != end {
        let is_free = heap.read(block) & IN_USE == 0;
        assert_eq!(heap.read(block) & BEFORE_IN_USE != 0, before);
        assert!(before || !is_free, "two free blocks side by side");
        assert!(heap.size(block) >= SMALLEST);
        if is_free {
            assert_eq!(heap.read(block + heap.size(block) - 4), heap.size(block));
            free += 1;
        }
        blocks += 1;
        before = !is_free;
        block += heap.size(block);
        assert!(block <= end);
    }
    let mut listed = 0;
    for (index, first) in heap.lists.iter().enumerate() {
        assert_eq!(*first != NONE, heap.filled >> index & 1 == 1);
        let mut block = *first;
        while block != NONE {
            assert_eq!(list(heap.size(block)), index);
            listed += 1;
            block = heap.read(block + 4);
        }
    }
    assert_eq!(listed, free);
    for (index, first) in heap.waiting.iter().enumerate() {
        let mut block = *first;
        while block != NONE {
            assert!(heap.read(block) & IN_USE != 0 && heap.size(block) as usize == index * STEP);
            block = heap.read(block + 4);
        }
    }
    (blocks, free)
}

#[test]
fn blocks_never_overlap_and_all_come_back_in_one_piece() {
    for seed in 1..=20 {
        let mut random = Random(0x9e37_79b9_7f4a_7c15 + seed);
        let mut heap = heap(1 << 24, [24, 4096, 1 << 16][seed as usize % 3]);
        let mut taken: Vec<Taken> = Vec::new();
        for step in 0..20_000 {
            let value = step as u8;
            match random.below(5) {
                0 | 1 => {
                    let (size, align) = (random.size(14), 1 << random.below(8));
                    let at = heap.allocate(size, align);
                    assert!(!at.is_null() && (at as usize).is_multiple_of(align.max(8)));
                    let mut new = Taken { at, size, value };
                    new.bytes().fill(value);
                    taken.push(new);
                }
                2 if !taken.is_empty() => {
                    let index = random.below(taken.len());
                    let size = random.size(14);
                    let resized = &mut taken[index];
                    resized.check();
                    if heap.resize(resized.at, size) {
                        resized.size = resized.size.min(size);
                        resized.check();
                        (resized.size, resized.value) = (size, value);
                        resized.bytes().fill(value);
                    } else {
                        assert!(size > resized.size, "there is always room for less");
                        resized.check();
                    }
                }
                _ if !taken.is_empty() => {
                    let mut old = taken.swap_remove(random.below(taken.len()));
                    old.check();
                    heap.give_back(old.at);
                }
                _ => {}
            }
            if step % 500 == 0 && heap.end.is_some() {
                walk(&heap);
            }
        }
        for mut old in taken {
            old.check();
            heap.give_back(old.at);
        }
        walk(&heap);
        heap.free_waiting();
        assert_eq!(walk(&heap), (1, 1));
    }
}

#[test]
fn the_same_work_again_needs_no_more_memory() {
    let mut heap = heap(1 << 26, 1 << 16);
    let mut used = Vec::new();
    for _ in 0..50 {
        let mut random = Random(77);
        let mut taken = Vec::new();
        for _ in 0..5000 {
            if taken.len() > 100 {
                let index = random.below(taken.len());
                heap.give_back(taken.swap_remove(index));
            }
            taken.push(heap.allocate(random.size(18), 8));
        }
        taken.into_iter().for_each(|at| heap.give_back(at));
        // As between two entries.
        heap.free_waiting();
        used.push(heap.memory.used);
    }
    // With more room blocks wait longer, so it can take a few rounds until one of them needs nothing new. All others are like that one.
    assert!(used[5..].iter().all(|all| *all == used[5] && all - used[0] < used[0] / 8), "{used:?}");
}

#[test]
fn many_short_blocks_make_room_for_a_long_one() {
    let mut heap = heap(1 << 16, 1 << 16);
    let mut short = Vec::new();
    while let at = heap.allocate(1 + short.len() % 300, 8)
        && !at.is_null()
    {
        short.push(at);
    }
    assert!(short.len() > 300);
    short.into_iter().for_each(|at| heap.give_back(at));
    assert!(!heap.allocate(65_000, 8).is_null());
}

#[test]
fn a_block_that_was_given_back_is_used_again() {
    let mut heap = heap(1 << 20, 24);
    for size in [1, 12, 13, 100, 1000, 1001, 5555] {
        let first = heap.allocate(size, 8);
        let wall = heap.allocate(1, 1);
        heap.give_back(first);
        assert_eq!(heap.allocate(size, 8), first, "{size} bytes");
        heap.give_back(wall);
    }
}

#[test]
fn no_room_is_said_and_changes_nothing() {
    let mut heap = heap(1 << 16, 1 << 12);
    let first = heap.allocate(1000, 8);
    for size in [1 << 16, 1 << 30, 1 << 31, 1 << 40, usize::MAX - 3, usize::MAX] {
        assert!(heap.allocate(size, 8).is_null());
        assert!(!heap.resize(first, size));
        assert!(!heap.reserve(size));
    }
    assert!(heap.allocate(8, 1 << 30).is_null() && heap.allocate(8, 1 << 62).is_null());
    assert!(heap.reserve(50_000));
    let used = heap.memory.used;
    assert!(!heap.allocate(50_000, 8).is_null());
    assert_eq!(heap.memory.used, used, "what is reserved is there");
    assert!(heap.allocate(50_000, 8).is_null());
    heap.give_back(first);
    walk(&heap);
}
