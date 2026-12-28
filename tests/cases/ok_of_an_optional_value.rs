// `?` on the `ok()` of a `Result` that holds an `Option`: what comes out is the `Option` itself, as
// tracing-subscriber takes the interest its filters left in a thread-local's cell.
use std::cell::RefCell;

thread_local! { static LEFT: RefCell<Option<u32>> = const { RefCell::new(None) } }

fn taken() -> Option<u32> {
    LEFT.try_with(|left| left.try_borrow_mut().ok()?.take()).ok()?
}

fn parsed(text: &str) -> Result<Option<i32>, std::num::ParseIntError> {
    if text.is_empty() { Ok(None) } else { text.parse().map(Some) }
}

fn answered(text: &str) -> Option<i32> {
    parsed(text).ok()?
}

fn bound(text: &str) -> Option<bool> {
    let held = parsed(text).ok()?;
    Some(held.is_some())
}

fn twice(text: &str) -> Option<i32> {
    Some(parsed(text).ok()?? + 1)
}

fn main() {
    println!("{:?}", taken());
    LEFT.with(|left| *left.borrow_mut() = Some(7));
    println!("{:?} {:?}", taken(), taken());
    for text in ["", "12", "x"] {
        println!("{:?} {:?} {:?}", answered(text), bound(text), twice(text));
    }
}
