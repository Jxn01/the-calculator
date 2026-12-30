//! Memory for the engine: blocks of any size in one stretch that can grow at its end.
//!
//! ```text
//! used:  | header |  what the caller gets ...          |
//! free:  | header | next | previous |   ...     | size |
//! ```
//!
//! A header is four bytes: the size of the whole block, a multiple of 8, with a bit for "in use" and one for "the block before is in use".
//! A free block never has a free neighbour, because blocks are joined when they are freed. So everything that was given back can be had again in
//! one piece, and nothing grows by being used again and again.
//!
//! Free blocks are in lists by size, four for each doubling. Taking a block from the first list in which all are large enough, and joining it with
//! its neighbours later, takes a few steps however many blocks there are.
//!
//! Even these few are most of the work where numbers are short and live for one step of a calculation. So a short block that is given back
//! waits for the next one who wants just its size. It is freed when no free block is left that is large enough for somebody, or when asked for.

/// Where the stretch is, and how it grows.
pub trait Memory {
    /// The address of the first byte, a multiple of 8.
    fn start(&self) -> *mut u8;
    /// Adds at least so many bytes right at the end, and says how many: a multiple of 8. None if there are no more to be had.
    fn grow(&mut self, bytes: usize) -> Option<usize>;
}

/// Blocks are named by the distance of their header from the start of the stretch.
type Block = u32;

const NONE: Block = u32::MAX;
const IN_USE: u32 = 1;
const BEFORE_IN_USE: u32 = 2;
const FLAGS: u32 = 7;
const HEADER: u32 = 4;
/// A free block needs room for four numbers.
const SMALLEST: u32 = 16;
/// Every block is a multiple of this long, and what the caller gets starts at one.
const STEP: usize = 8;
/// Larger ones are refused; they would not fit into memory anyway.
const LARGEST: usize = 1 << 31;
const LISTS: usize = 112;
/// So many blocks of a list are looked at where not all are large enough.
const LOOKS: u32 = 8;
/// Blocks up to this size wait before they are freed.
const SHORT: u32 = 256;

pub struct Heap<M> {
    memory: M,
    lists: [Block; LISTS],
    /// A bit for every list that has blocks.
    filled: u128,
    /// The first of the blocks of each size that wait. They are linked like free ones, but still marked as in use.
    waiting: [Block; SHORT as usize / STEP + 1],
    /// The header behind the last block, always marked as in use. None before the first allocation.
    end: Option<Block>,
}

impl<M: Memory> Heap<M> {
    pub const fn new(memory: M) -> Heap<M> {
        Heap { memory, lists: [NONE; LISTS], filled: 0, waiting: [NONE; SHORT as usize / STEP + 1], end: None }
    }

    /// The number at this distance from the start.
    fn at(&self, place: u32) -> *mut u32 {
        // All places are inside the stretch: they are headers, or parts of free blocks, which are at least four numbers long.
        self.memory.start().wrapping_add(place as usize).cast()
    }

    fn read(&self, place: u32) -> u32 {
        // SAFETY: the place is inside the stretch, a multiple of 4, and not part of anything the caller has.
        unsafe { self.at(place).read() }
    }

    fn write(&mut self, place: u32, value: u32) {
        // SAFETY: as in `read`.
        unsafe { self.at(place).write(value) }
    }

    fn size(&self, block: Block) -> u32 {
        self.read(block) & !FLAGS
    }

    /// The caller's bytes for a block, and back.
    fn bytes(&self, block: Block) -> *mut u8 {
        self.at(block + HEADER).cast()
    }

    fn block(&self, bytes: *mut u8) -> Block {
        (bytes as usize - self.memory.start() as usize) as u32 - HEADER
    }

    /// `align` is a power of two. Null if there is no more memory.
    pub fn allocate(&mut self, size: usize, align: usize) -> *mut u8 {
        // To begin at a larger multiple, a free block has to fit in before it.
        let spare = if align > STEP { align + SMALLEST as usize } else { 0 };
        let Some(wanted) = block_size(size).filter(|_| align <= LARGEST) else { return core::ptr::null_mut() };
        if wanted <= SHORT && spare == 0 {
            let index = wanted as usize / STEP;
            let block = self.waiting[index];
            if block != NONE {
                self.waiting[index] = self.read(block + 4);
                return self.bytes(block);
            }
        }
        let Some(enough) = block_size(size.saturating_add(spare)) else { return core::ptr::null_mut() };
        let Some(mut block) = self.find(enough) else { return core::ptr::null_mut() };
        self.unlink(block);
        let mut total = self.size(block);
        let address = self.bytes(block) as usize;
        if !address.is_multiple_of(align) {
            let skipped = ((address + SMALLEST as usize).next_multiple_of(align) - address) as u32;
            self.free(block, skipped);
            block += skipped;
            total -= skipped;
            self.write(block, total);
        }
        self.occupy(block, total, wanted);
        self.bytes(block)
    }

    /// Marks a block as in use and gives back what is not needed of it. Whether the block before is in use stands in its header.
    fn occupy(&mut self, block: Block, total: u32, wanted: u32) {
        let before = self.read(block) & BEFORE_IN_USE;
        let rest = total - wanted;
        if rest < SMALLEST {
            self.write(block, total | IN_USE | before);
            let next = self.read(block + total);
            self.write(block + total, next | BEFORE_IN_USE);
        } else {
            self.write(block, wanted | IN_USE | before);
            self.write(block + wanted, rest | BEFORE_IN_USE);
            self.release(block + wanted);
        }
    }

    /// For bytes from [`Heap::allocate`].
    pub fn give_back(&mut self, bytes: *mut u8) {
        let block = self.block(bytes);
        let size = self.size(block);
        if size > SHORT {
            return self.release(block);
        }
        let index = size as usize / STEP;
        self.write(block + 4, self.waiting[index]);
        self.waiting[index] = block;
    }

    /// Makes a block larger or smaller where it is. False if there is no room for that; nothing has changed then.
    pub fn resize(&mut self, bytes: *mut u8, size: usize) -> bool {
        let Some(wanted) = block_size(size) else { return false };
        let block = self.block(bytes);
        let mut total = self.size(block);
        if total < wanted {
            let next = block + total;
            let is_free = self.read(next) & IN_USE == 0;
            if !is_free || total + self.size(next) < wanted {
                return false;
            }
            self.unlink(next);
            total += self.size(next);
        }
        self.occupy(block, total, wanted);
        true
    }

    /// Makes sure that there is a free block of so many bytes. False if there is no more memory.
    pub fn reserve(&mut self, size: usize) -> bool {
        block_size(size).is_some_and(|size| self.find(size).is_some())
    }

    /// Frees all blocks that wait. False if there are none.
    pub fn free_waiting(&mut self) -> bool {
        let mut any = false;
        for index in 0..self.waiting.len() {
            while self.waiting[index] != NONE {
                let block = self.waiting[index];
                self.waiting[index] = self.read(block + 4);
                self.release(block);
                any = true;
            }
        }
        any
    }

    /// Joins the block with free neighbours and puts it into its list.
    fn release(&mut self, mut block: Block) {
        let mut size = self.size(block);
        let next = block + size;
        if self.read(next) & IN_USE == 0 {
            self.unlink(next);
            size += self.size(next);
        }
        if self.read(block) & BEFORE_IN_USE == 0 {
            let before = self.read(block - 4);
            block -= before;
            self.unlink(block);
            size += before;
        }
        self.free(block, size);
    }

    /// Writes a free block, whose neighbours are both in use, and puts it into its list.
    fn free(&mut self, block: Block, size: u32) {
        let index = list(size);
        let first = self.lists[index];
        self.write(block, size | BEFORE_IN_USE);
        self.write(block + 4, first);
        self.write(block + 8, NONE);
        self.write(block + size - 4, size);
        if first != NONE {
            self.write(first + 8, block);
        }
        self.lists[index] = block;
        self.filled |= 1 << index;
        let next = self.read(block + size);
        self.write(block + size, next & !BEFORE_IN_USE);
    }

    /// Takes a free block out of its list.
    fn unlink(&mut self, block: Block) {
        let (next, before) = (self.read(block + 4), self.read(block + 8));
        if next != NONE {
            self.write(next + 8, before);
        }
        if before != NONE {
            self.write(before + 4, next);
            return;
        }
        let index = list(self.size(block));
        self.lists[index] = next;
        if next == NONE {
            self.filled &= !(1 << index);
        }
    }

    /// A free block of at least this size, still in its list.
    fn find(&mut self, size: u32) -> Option<Block> {
        // In the list for this size some blocks may be too small, and one that is just right is best.
        let mut block = self.lists[list(size)];
        for _ in 0..LOOKS {
            if block == NONE {
                break;
            }
            if self.size(block) >= size {
                return Some(block);
            }
            block = self.read(block + 4);
        }
        let larger = self.filled & (u128::MAX << (list(size) + 1));
        if larger != 0 {
            return Some(self.lists[larger.trailing_zeros() as usize]);
        }
        if self.free_waiting() { self.find(size) } else { self.grow(size) }
    }

    /// Makes the stretch longer until a free block of this size is at its end.
    fn grow(&mut self, size: u32) -> Option<Block> {
        let end = match self.end {
            Some(end) => end,
            None => {
                // The first header stands four bytes before a multiple of 8.
                let first = self.memory.grow(SMALLEST as usize + STEP)?;
                let end = u32::try_from(first).ok()? - HEADER;
                self.write(HEADER, (end - HEADER) | IN_USE | BEFORE_IN_USE);
                self.write(end, IN_USE | BEFORE_IN_USE);
                self.end = Some(end);
                self.release(HEADER);
                end
            }
        };
        let last = if self.read(end) & BEFORE_IN_USE == 0 { self.read(end - 4) } else { 0 };
        if last < size {
            let more = u32::try_from(self.memory.grow((size - last) as usize)?).ok()?;
            let after = end.checked_add(more)?;
            // The new room is a block that begins where the end was.
            let before = self.read(end) & BEFORE_IN_USE;
            self.write(end, more | IN_USE | before);
            self.write(after, IN_USE | BEFORE_IN_USE);
            self.end = Some(after);
            self.release(end);
        }
        let end = self.end?;
        Some(end - self.read(end - 4))
    }
}

/// The size of a block with room for so many bytes. None if that is more than there can be.
fn block_size(bytes: usize) -> Option<u32> {
    let size = bytes.checked_add(HEADER as usize)?.checked_next_multiple_of(STEP)?;
    if size > LARGEST { None } else { Some((size as u32).max(SMALLEST)) }
}

/// The list for blocks of this size: the place of its highest binary digit, and the two digits behind that.
fn list(size: u32) -> usize {
    let highest = size.ilog2();
    (((highest - 4) << 2) | ((size >> (highest - 2)) & 3)) as usize
}

#[cfg(test)]
mod tests;
