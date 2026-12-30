//! One entry per line in, one reply per line out, the same as the page gets.
//!
//! ```text
//! calc-cli [en|hu] [digits] [budget]
//! ```
//!
//! Without these it is English, 50 digits and the largest budget of the page.
use calc::{Calculator, Locale};
use num::Fuel;
use std::alloc::{GlobalAlloc, Layout, System};
use std::io::{BufRead, Write};
use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

const DIGITS: u32 = 50;
const BUDGET: u64 = 20_000_000_000;

/// The system's allocator, and a count of the bytes in use, so that what is too much for the page is too much here.
struct Counting;

static IN_USE: AtomicU64 = AtomicU64::new(0);

#[global_allocator]
static ALLOCATOR: Counting = Counting;

// SAFETY: every call goes to the system's allocator as it is.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        IN_USE.fetch_add(layout.size() as u64, Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        IN_USE.fetch_add(layout.size() as u64, Relaxed);
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        IN_USE.fetch_sub(layout.size() as u64, Relaxed);
        unsafe { System.dealloc(block, layout) }
    }

    unsafe fn realloc(&self, block: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        IN_USE.fetch_add(size as u64, Relaxed);
        IN_USE.fetch_sub(layout.size() as u64, Relaxed);
        unsafe { System.realloc(block, layout, size) }
    }
}

fn main() -> ExitCode {
    let mut arguments = std::env::args().skip(1).peekable();
    let locale = match arguments.next_if(|word| word == "en" || word == "hu").as_deref() {
        Some("hu") => Locale::Hu,
        _ => Locale::En,
    };
    let digits = arguments.next().map_or(Ok(DIGITS), |word| word.parse());
    let budget = arguments.next().map_or(Ok(BUDGET), |word| word.parse());
    let (Ok(digits), Ok(budget), None) = (digits, budget, arguments.next()) else {
        eprintln!("calc-cli [en|hu] [digits] [budget]");
        return ExitCode::FAILURE;
    };
    let mut calculator = Calculator::default();
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().split(b'\n') {
        let Ok(line) = line else { return ExitCode::FAILURE };
        let entry = String::from_utf8_lossy(&line);
        let mut fuel = Fuel::with_held(budget, |_| IN_USE.load(Relaxed));
        let reply = calculator.eval(entry.trim_end_matches('\r'), locale, digits, &mut fuel);
        // Whoever reads this may have stopped.
        if writeln!(out, "{}", reply.json()).is_err() {
            return ExitCode::SUCCESS;
        }
    }
    ExitCode::SUCCESS
}
