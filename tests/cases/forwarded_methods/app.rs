//! See `de.rs`.
use de::{Source, Visit};

struct Twice;

impl Visit for Twice {
    type Value = u32;
    fn visit(self, found: u32) -> u32 {
        found * 2
    }
}

fn one<S: Source>(source: S) -> u32 {
    source.unit(Twice).ok().unwrap_or(0)
}

fn two<S: Source>(source: S) -> u32 {
    source.name("n", Twice).ok().unwrap_or(0)
}

fn main() {
    let mut at = 1;
    let unit = one(json::Key { at: &mut at });
    let name = two(json::Key { at: &mut at });
    println!("{unit} {name} {at}");
}
