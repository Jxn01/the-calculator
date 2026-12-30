//! What a WebAssembly instance needs of its own: memory, and an end for what cannot happen.
use crate::OneThread;
use crate::heap::{Heap, Memory};
use core::alloc::{GlobalAlloc, Layout};
use core::arch::wasm32::{memory_grow, memory_size, unreachable};
use core::cell::RefCell;

const PAGE: usize = 1 << 16;

/// Everything behind the pages that the instance begins with.
struct Pages {
    start: usize,
    end: usize,
}

impl Memory for Pages {
    fn start(&self) -> *mut u8 {
        self.start as *mut u8
    }

    fn grow(&mut self, bytes: usize) -> Option<usize> {
        let needed = bytes.div_ceil(PAGE);
        // Growing often takes longer than growing once by more.
        let more = needed.max(memory_size::<0>() / 8).min(MOST_AT_ONCE);
        for pages in [more.max(needed), needed] {
            let before = memory_grow::<0>(pages);
            if before == usize::MAX {
                continue;
            }
            let start = before * PAGE;
            if self.start == 0 {
                (self.start, self.end) = (start, start);
            }
            // Pages that somebody else has added would lie in between.
            if start != self.end {
                return None;
            }
            // The very last page could end where addresses begin again.
            self.end = start.checked_add(pages * PAGE)?;
            return Some(pages * PAGE);
        }
        None
    }
}

/// In pages, where no more than this is needed.
const MOST_AT_ONCE: usize = 256;

/// More bytes than the engine takes between two looks at what is in use while its numbers are short: tables, forms, texts.
const LEAST_BETWEEN: usize = 16 << 20;
/// More than it takes between two looks however long they are.
const MOST_BETWEEN: usize = 320 << 20;

struct Allocator {
    heap: RefCell<Heap<Pages>>,
    /// All bytes that are allocated, as they were asked for.
    in_use: core::cell::Cell<usize>,
}

#[global_allocator]
static ALLOCATOR: OneThread<Allocator> = OneThread(Allocator {
    heap: RefCell::new(Heap::new(Pages { start: 0, end: 0 })),
    in_use: core::cell::Cell::new(0),
});

impl Allocator {
    fn count(&self, more: usize, less: usize) {
        self.in_use.set(self.in_use.get().wrapping_add(more).wrapping_sub(less));
    }
}

// Every place that makes or drops a row would get a copy of these where the code is compiled for speed, so they stay calls.
// SAFETY: the heap gives out blocks that do not overlap, as long and as aligned as was asked, or null.
unsafe impl GlobalAlloc for OneThread<Allocator> {
    #[inline(never)]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let bytes = self.0.heap.borrow_mut().allocate(layout.size(), layout.align());
        if !bytes.is_null() {
            self.0.count(layout.size(), 0);
        }
        bytes
    }

    #[inline(never)]
    unsafe fn dealloc(&self, bytes: *mut u8, layout: Layout) {
        self.0.count(0, layout.size());
        self.0.heap.borrow_mut().give_back(bytes);
    }

    #[inline(never)]
    unsafe fn realloc(&self, bytes: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        if self.0.heap.borrow_mut().resize(bytes, size) {
            self.0.count(size, layout.size());
            return bytes;
        }
        // SAFETY: the size was never 0, and the caller vouches for the rest.
        unsafe {
            let new = self.alloc(Layout::from_size_align_unchecked(size, layout.align()));
            if !new.is_null() {
                new.copy_from_nonoverlapping(bytes, layout.size().min(size));
                self.dealloc(bytes, layout);
            }
            new
        }
    }
}

/// How many bytes are in use; more than there can be, if there is not enough room to go on.
///
/// The engine asks for this from time to time, and before it writes a number of `more` bytes. In between it takes some memory without asking: for a
/// long product up to five times its length, and at most 272 MB. If that failed, nothing could be answered any more. So the room is made here,
/// where the engine can still say no.
pub fn held(more: u64) -> u64 {
    let in_use = ALLOCATOR.0.in_use.get();
    let room = in_use.saturating_add(more as usize).saturating_mul(4).saturating_add(LEAST_BETWEEN).min(MOST_BETWEEN);
    if ALLOCATOR.0.heap.borrow_mut().reserve(room) { in_use as u64 } else { u64::MAX }
}

/// Joins everything that is not in use, so that the next entry finds the memory as the last one did.
pub fn tidy() {
    ALLOCATOR.0.heap.borrow_mut().free_waiting();
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    unreachable()
}
