// `NonZero::new` handed on by name, where the caller's own closure parameter is generic.
use std::num::NonZero;

#[derive(Debug)]
struct Parsed<'a, T>(&'a str, T);

impl<'a, T> Parsed<'a, T> {
    fn flat_map<U>(self, f: impl FnOnce(T) -> Option<U>) -> Option<Parsed<'a, U>> {
        Some(Parsed(self.0, f(self.1)?))
    }
}

fn two(input: &str) -> Option<Parsed<'_, u8>> {
    let n = input.get(..2)?.parse().ok()?;
    Some(Parsed(&input[2..], n))
}

fn main() {
    let day: Option<Parsed<'_, NonZero<u8>>> = two("12rest").and_then(|parsed| parsed.flat_map(NonZero::new));
    let none: Option<Parsed<'_, NonZero<u8>>> = two("00rest").and_then(|parsed| parsed.flat_map(NonZero::new));
    println!("{day:?} {none:?}");
    let year = Parsed("x", 2026u16).flat_map(NonZero::new).map(|p| p.1.get());
    println!("{year:?}");
}
