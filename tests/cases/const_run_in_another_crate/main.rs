//! Constants made by calls of another crate's `const fn`s.
const FIRST: u8 = names::low(513);
const SECOND: u8 = names::twice_low(261);
const AGAIN: u8 = names::twice_low(262);
const THIRD: u8 = names::BASE + FIRST;
const PLAIN: u32 = names::plain(4);

fn of(second: bool) -> u8 {
    const INNER: u8 = names::low(1027);
    if second { SECOND + INNER } else { FIRST }
}

pub fn run() -> String {
    format!("{} {} {} {} {} {}", AGAIN, FIRST, of(true), of(false), THIRD, PLAIN)
}
