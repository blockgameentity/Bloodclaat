// An array made in a `match` and matched as a slice, as time's parse_period does: byte strings and
// slice patterns with a length of their own.
fn period(first: u8, second: u8) -> Option<bool> {
    match [first, second].as_slice() {
        b"AM" => Some(true),
        b"PM" => Some(false),
        _ => None,
    }
}

fn shape(a: u32, b: u32) -> &'static str {
    match &[a, b, a + b][..] {
        [0, ..] => "zero first",
        [_, x, y] if x == y => "same",
        [_, _] => "two",
        _ => "other",
    }
}

fn main() {
    println!("{:?} {:?} {:?}", period(b'A', b'M'), period(b'P', b'M'), period(b'A', b'a'));
    println!("{} {} {}", shape(0, 1), shape(1, 2), shape(3, 0));
}
