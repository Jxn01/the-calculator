//! The thin layer the page calls: text in, one JSON reply out.
//!
//! The page asks for room with [`alloc`], writes the entry there as UTF-8, and calls [`eval`]. The reply is where that points, [`out_len`] bytes
//! long, until the next call. Everything lives in one instance that belongs to one thread.
#![cfg_attr(target_arch = "wasm32", no_std)]

extern crate alloc as memory;
#[cfg(any(test, target_arch = "wasm32"))]
mod heap;
#[cfg(target_arch = "wasm32")]
mod machine;
#[cfg(not(target_arch = "wasm32"))]
mod machine {
    /// Only the page needs to count.
    pub fn held(_: u64) -> u64 {
        0
    }

    pub fn tidy() {}
}

use calc::{Calculator, Locale};
use core::cell::RefCell;
use memory::string::String;
use memory::vec::Vec;
use num::Fuel;

#[derive(Default)]
struct Engine {
    calculator: Calculator,
    entry: Vec<u8>,
    reply: String,
}

/// A value that no second thread can reach, because an instance has only one.
struct OneThread<T>(T);

// SAFETY: the page never shares an instance or its memory between threads.
unsafe impl<T> Sync for OneThread<T> {}

static ENGINE: OneThread<RefCell<Option<Engine>>> = OneThread(RefCell::new(None));

fn with<T>(work: impl FnOnce(&mut Engine) -> T) -> T {
    work(ENGINE.0.borrow_mut().get_or_insert_default())
}

/// Room for an entry of so many bytes.
#[unsafe(no_mangle)]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    with(|engine| {
        engine.entry.clear();
        engine.entry.resize(len, 0);
        engine.entry.as_mut_ptr()
    })
}

/// Answers the entry in the room from [`alloc`], of which it takes the first `len` bytes. The locale is 0 for English and 1 for Hungarian.
#[unsafe(no_mangle)]
pub extern "C" fn eval(_entry: *const u8, len: usize, locale: u32, digits: u32, budget: f64) -> *const u8 {
    with(|Engine { calculator, entry, reply }| {
        let entry = String::from_utf8_lossy(entry.get(..len).unwrap_or(entry));
        let locale = if locale == 1 { Locale::Hu } else { Locale::En };
        // The last reply makes room first.
        *reply = String::new();
        machine::tidy();
        *reply = calculator.eval(&entry, locale, digits, &mut Fuel::with_held(budget as u64, machine::held)).json();
        reply.as_ptr()
    })
}

/// The length of the last reply in bytes.
#[unsafe(no_mangle)]
pub extern "C" fn out_len() -> usize {
    with(|engine| engine.reply.len())
}

/// Lets go of the last number, which is otherwise kept so that more of its digits come cheaply.
#[unsafe(no_mangle)]
pub extern "C" fn reset() {
    with(|engine| engine.calculator.reset());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_goes_in_and_a_reply_comes_out() {
        let ask = |entry: &[u8], locale| {
            let at = alloc(entry.len());
            // SAFETY: this is the room that was asked for.
            unsafe { at.copy_from_nonoverlapping(entry.as_ptr(), entry.len()) };
            let reply = eval(at, entry.len(), locale, 5, 1e6);
            // SAFETY: the reply stays there until the next call.
            let reply = unsafe { core::slice::from_raw_parts(reply, out_len()) };
            std::string::String::from_utf8(reply.to_vec()).unwrap()
        };
        assert!(ask("2 ÷ 3".as_bytes(), 0).contains(r#""frac":"66666""#));
        assert!(ask("0,5 + 1".as_bytes(), 1).contains(r#""entry":"0,5 + 1""#));
        reset();
        assert!(ask(b"\xff\xfe1", 0).contains(r#""kind":"pardon""#));
        assert!(ask(b"", 0).contains(r#""kind":"unfinished""#));
    }
}
