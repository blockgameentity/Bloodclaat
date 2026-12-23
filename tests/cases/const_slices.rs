use std::fmt::Write;

pub const NAMES: &[&str] = &["a", "b"];
pub const BYTES: &[u8] = b"hi";
pub const NUMBERS: &[u32] = &[7, 8, 9];
const PAIR: [&str; 2] = ["p", "q"];
pub const SAME: &[&str] = &PAIR;

struct Flags;

impl Flags {
    const NAMES: &'static [&'static str] = {
        mod names {
            pub const A: &str = "x";
        }
        &[names::A, "y"]
    };
}

pub fn run() -> String {
    let mut out = String::new();
    for name in NAMES.iter().chain(SAME) {
        out.push_str(name);
    }
    writeln!(out, " {} {} {}", NAMES.len(), BYTES[1], NUMBERS.iter().sum::<u32>()).unwrap();
    writeln!(out, "{} {}", Flags::NAMES[0], Flags::NAMES[1]).unwrap();
    out
}
