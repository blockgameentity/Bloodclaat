use std::ops::Range;
use std::borrow::Cow;

#[derive(Default)]
struct S {
    r: Range<usize>,
}

fn main() {
    let r: Range<usize> = Default::default();
    let s = S::default();
    println!("{} {}", r.len(), s.r.end);
    let cow: Option<Cow<str>> = None;
    println!("[{}]", cow.unwrap_or_default());
}
