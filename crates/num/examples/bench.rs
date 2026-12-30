//! Runs single operations on large numbers, natively and as WebAssembly: `tools/speed.py` times them and
//! `tests/large_against_gmp.py` works the answers out again.
use num::{Fuel, Int, Nat, consts};
use std::sync::Mutex;

/// The operands, made before the clock starts.
static READY: Mutex<Option<Work>> = Mutex::new(None);
/// What the page around the module writes into and reads from.
static TEXT: Mutex<String> = Mutex::new(String::new());

struct Work {
    name: String,
    a: Nat,
    b: Nat,
    digits: String,
}

impl Work {
    fn new(name: &str, a: Nat, b: Nat) -> Work {
        let digits =
            if ["parse", "pi"].contains(&name) { a.to_decimal(&mut Fuel::unlimited()).unwrap() } else { String::new() };
        Work { name: name.into(), a, b, digits }
    }

    /// The answer in hexadecimal, or in decimal where that is the operation.
    fn answer(&self, fuel: &mut Fuel, show: bool) -> String {
        let (a, b) = (&self.a, &self.b);
        let value = match self.name.as_str() {
            "mul" => a.mul(b, fuel).unwrap(),
            "square" => a.mul(a, fuel).unwrap(),
            "div" => {
                let (quotient, rest) = a.div_rem(b, fuel).unwrap().unwrap();
                if show {
                    return format!("{quotient:?} {rest:?}");
                }
                quotient
            }
            "root" => a.root(2, fuel).unwrap().unwrap().0,
            "gcd" => a.gcd(b, fuel).unwrap(),
            "parse" => Nat::parse(&self.digits, fuel).unwrap().unwrap(),
            "to_decimal" => return a.to_decimal(fuel).unwrap(),
            "pi" => return pi(self.digits.parse().unwrap(), fuel),
            other => panic!("no operation called {other}"),
        };
        if show { format!("{value:?}") } else { String::new() }
    }
}

/// π with so many digits after the 3, without the point.
fn pi(digits: u64, fuel: &mut Fuel) -> String {
    let bits = digits * 33_219_281 / 10_000_000 + 64;
    let power = Int::from_i64(10).pow(digits, fuel).unwrap();
    consts::pi(bits, fuel).unwrap().mul(&power, fuel).unwrap().shr(bits).to_decimal(fuel).unwrap()
}

/// `words` from the highest to the lowest, 64 bits each, joined by halves.
fn join(words: &[u64]) -> Nat {
    match words {
        [] => Nat::ZERO,
        [word] => Nat::from_u64(*word),
        _ => {
            let (high, low) = words.split_at(words.len() / 2);
            join(high).shl(64 * low.len() as u64, &mut Fuel::unlimited()).unwrap().add(&join(low))
        }
    }
}

fn hexadecimal(text: &str) -> Nat {
    let (first, others) = text.as_bytes().split_at(text.len() % 16);
    let word = |part: &[u8]| u64::from_str_radix(str::from_utf8(part).unwrap(), 16).unwrap();
    join(&(!first.is_empty()).then_some(first).into_iter().chain(others.chunks(16)).map(word).collect::<Vec<_>>())
}

/// A number of about so many decimal digits, without a pattern.
fn random(digits: u32, seed: u64) -> Nat {
    let bits = u64::from(digits) * 33_219_281 / 10_000_000 + 1;
    let words = (0..bits.div_ceil(64)).scan(seed, |state, _| {
        *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mixed = (*state ^ *state >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let mixed = (mixed ^ mixed >> 27).wrapping_mul(0x94d0_49bb_1331_11eb);
        Some(mixed ^ mixed >> 31 | 1 << 63)
    });
    join(&words.collect::<Vec<_>>()).shr(bits.div_ceil(64) * 64 - bits)
}

/// Makes operands of so many digits; a division gets a dividend twice as long.
fn prepare(name: &str, digits: u32) {
    let a = match name {
        "pi" => Nat::from_u64(digits.into()),
        "div" => random(2 * digits, 1),
        _ => random(digits, 1),
    };
    *READY.lock().unwrap() = Some(Work::new(name, a, random(digits, 2)));
}

/// Works `times` times and gives the units of fuel one time takes.
fn run(times: u32) -> u64 {
    let ready = READY.lock().unwrap();
    (0..times).fold(0, |_, _| {
        let mut fuel = Fuel::new(u64::MAX);
        std::hint::black_box(ready.as_ref().unwrap().answer(&mut fuel, false));
        u64::MAX - fuel.left()
    })
}

/// One line for each line of the form `mul 1f 2e`.
fn answers(lines: &str) -> String {
    let answer = |line: &str| {
        let mut words = line.split(' ');
        let name = words.next().unwrap();
        let mut number = || hexadecimal(words.next().unwrap_or(""));
        Work::new(name, number(), number()).answer(&mut Fuel::unlimited(), true) + "\n"
    };
    lines.lines().map(answer).collect()
}

/// Room for `bytes` of text; gives its address.
#[unsafe(no_mangle)]
extern "C" fn text(bytes: usize) -> *const u8 {
    let mut text = TEXT.lock().unwrap();
    *text = "\0".repeat(bytes);
    text.as_ptr()
}

#[unsafe(no_mangle)]
extern "C" fn text_length() -> usize {
    TEXT.lock().unwrap().len()
}

/// Answers the lines in the text; the answers take their place, at the address given.
#[unsafe(no_mangle)]
extern "C" fn answer_text() -> *const u8 {
    let mut text = TEXT.lock().unwrap();
    *text = answers(&text);
    text.as_ptr()
}

/// The text is the operation's name.
#[unsafe(no_mangle)]
extern "C" fn prepare_text(digits: u32) {
    prepare(&TEXT.lock().unwrap(), digits);
}

#[unsafe(no_mangle)]
extern "C" fn run_times(times: u32) -> f64 {
    run(times) as f64
}

/// `answer` answers the lines on standard input. `time mul 1000` gives nanoseconds and units of fuel.
fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["answer"] => print!("{}", answers(&std::io::read_to_string(std::io::stdin()).unwrap())),
        ["time", name, digits] => {
            prepare(name, digits.parse().unwrap());
            let time = |times| {
                #[expect(clippy::disallowed_methods, reason = "the least of many rounds counts, and this is no test")]
                let start = std::time::Instant::now();
                let fuel = run(times);
                (start.elapsed().as_nanos() as f64, fuel)
            };
            let first = time(1).0;
            let times = (5e6 / first).ceil().max(1.0) as u32;
            let rounds = (4e8 / (first * f64::from(times))).clamp(3.0, 40.0) as u32;
            let (best, fuel) = (0..rounds).map(|_| time(times)).min_by(|x, y| x.0.total_cmp(&y.0)).unwrap();
            println!("{} {fuel}", best / f64::from(times));
        }
        _ => {}
    }
}
