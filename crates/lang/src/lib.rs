//! Reads and writes mathematics the way people write it.
//!
//! [`read`] turns an entry into an [`Expr`], [`write()`] turns it back into one clean notation, and [`write_link`] into the notation for links.
//! What [`write()`] returns reads back as the same expression in the language it was written in; what [`write_link`] returns does so in every
//! language.
//!
//! # What is read
//!
//! From the tightest binding to the loosest:
//!
//! | | |
//! |---|---|
//! | after an operand | `!` `%` `°`, raised digits as in `x²` and `x⁻¹` |
//! | powers, from right to left | `^` `**` |
//! | before an operand | `−`, and the root signs `√` `∛` `∜`, which also have the names `sqrt` and `cbrt` |
//! | products, from left to right | `×` `*` `·`, `÷` `/` `:`, `mod`, and two operands side by side |
//! | sums, from left to right | `+` `−` |
//! | once, for the whole entry | `=` `≠` `<` `≤` `>` `≥`, or `<>` `<=` `>=` |
//!
//! - **Brackets** are `( )`, `[ ]` and `{ }`, each closed by its own kind, and `| |` for the absolute value. A `+` may stand before the first operand
//!   of an entry or a bracket.
//! - **A row of `!`,** with or without spaces between them, is one sign: `5!!` is the double factorial, an [`Expr::Fact`] of an [`Expr::Row`], and
//!   not `(5!)!`.
//! - **More signs for products:** an `x` before a digit is "times" after anything complete but a letter, `3x4`, `(1+2)x3`, unless the entry also has
//!   an `x` that is a quantity; a `%` between two operands is "mod" with spaces on both sides or on neither, `10%3`, but not directly before a
//!   bracket; `of` is "times" after a percent, `20% of 50`; and `mod(7; 3)` is `7 mod 3`.
//! - **A percentage as a whole term after `+` or `−`** is one of the sum before it within the same brackets, an [`Expr::Share`], and can have a
//!   sign of its own: `100 + −10%` is 100 + (−10)%. Alone in brackets, whatever their kind, it is a number there too, `(10%)` is 0.1 and `(−10%)`
//!   is −0.1, and is written in brackets.
//! - **Functions** take a bracket, or without one everything up to the next written operator, or function name after it has begun: `2sin x cos x`
//!   is a product, and `sin cos 1` is the sine of a cosine. After `sin`, `cos`, `tan`, `cot`, `sec` and `csc` an angle that ends in `π` takes a
//!   division by one number or letter with it: `sin π/6`, `sin π/n`. A power may follow the name, `sin² x`; after the nine circular and hyperbolic
//!   functions `⁻¹` means the inverse function.
//! - **Their names,** with or without capitals: `sin`, `cos`, `tan` or `tg`, `cot`, `ctg` or `cotg`, `sec`, `csc` or `cosec`; `asin`, `acos` and
//!   `atan`, or with `arc` instead of the `a`, and `arctg`; `sinh` or `sh`, `cosh` or `ch`, `tanh` or `th`; `asinh`, `acosh` and `atanh`, or with
//!   `ar` or `arc` instead of the `a`, and `arsh`, `arch`, `arth`; `exp`, `ln`, `log` or `lg`, `abs`; `sqrt`, `gyök` or `négyzetgyök`, `cbrt` or
//!   `köbgyök`, and `root` or `gyök` with two arguments.
//! - **Stuck to the name of a function** may be one letter, `sinx`, or `π`, or `pi`, if the name has three letters or is `ln`, `lg` or `tg`; an `e`
//!   only to `ln`. A bracket after it, as in `sinc(1)`, makes it another function, and so does one after a number, `atan2(1; 2)`.
//! - **The base of a logarithm** may be stuck to `log`: `log2(8)`, `log₂8`, `log_2(8)`. With nothing after it, the number in `log2` is the argument.
//! - **Arguments** are separated by `;`, or by a comma. When a comma is the decimal mark instead, and when it groups digits, depends on the language
//!   and the function; the rule stands at the top of `number.rs`.
//! - **Digits** may be grouped in threes by spaces, commas or dots. Otherwise two numbers side by side are nonsense. A whole number written in
//!   digits alone may end in its decimal mark, also where the entry ends: `5.` is 5 in both languages, and `5,` in Hungarian. In English `5,` is
//!   unfinished, as it may become `5,000`.
//! - **Powers of ten** are one value: `6e23`, `2e-3`, all stuck together and with the keyboard's `-`. In `2e−3` and `2 e - 3` the `e` is the constant.
//!   With U+2061 in it, which cannot be seen, `2e-3` may be either, and is nonsense.
//! - **Letters** are known words, in English or Hungarian, with or without accents and capitals; otherwise one or two letters are quantities, each on
//!   its own. `e` is the constant.
//! - **Words and signs not acted on yet** (`prove`, `∫`, `d/dx`, `floor`, …: see [`Word`]) are recognised, and swallow the rest of the entry.
//! - **Other characters for the same signs:** `•` `∙` `⋅` `∗` `✕` are `×`, `⁄` `∕` `∶` are `÷`, the hyphens and dashes `-` `‐` `‑` `‒` `–` `—` `―`
//!   are `−`, `º` and `˚` are `°`, and a full-width character is its plain one, as in `（１＋２）`. A no-break space and a space of any other width are
//!   a space. So are a tab, a line break and U+2061, the invisible sign between a function and its argument, but they group no digits.
//! - **Invisible times,** U+2062, leaves two operands side by side, but does not make one number or name of them: between 6 and 3 it gives 18, and
//!   after `sin`, between 2 and π, `sin 2π`. A sign behind it, as in −3, is no operand. Where one is missing, it is nonsense.
//! - **The space without width,** U+200B, is as if it were not there at either end of an entry and next to a space, a `+`, `−`, `×`, `÷` or `^`, a
//!   comparison, a bracket or a `|`. Anywhere else the entry is nonsense, as nobody sees it and it may stand for a gap, a "times" or a "plus".
//! - **Characters that only say how a text is set** are as if they were not there: the soft hyphen, U+200C to U+200F, U+202A to U+202D, U+2060, U+2066
//!   to U+2069 and U+FEFF. Nonsense are U+202E, after which 12 is drawn as 21, the invisible separator, U+2063, and U+2064, the plus between a whole
//!   number and a fraction.
//!
//! What could be meant in two ways, such as `sin π/6y`, `5x2+3x+1` or `20%(50)`, is nonsense and not a guess.
#![no_std]
extern crate alloc;

mod ast;
mod number;
mod parse;
mod print;
mod token;
mod words;

/// How deep brackets, powers, functions and signs may nest, as typed and as written.
pub const MAX_DEPTH: u32 = 200;

pub use ast::{Const, Decimal, Expr, Func, Locale, Op, Rel, Word};
pub use parse::read;
pub use print::{write, write_link};

/// What became of an entry.
#[derive(Debug, PartialEq)]
pub enum Read {
    Done(Expr),
    /// The start of something valid.
    Unfinished,
    /// Complete, but not mathematics.
    Nonsense,
    /// Nested further than anyone writes.
    TooDeep,
}
