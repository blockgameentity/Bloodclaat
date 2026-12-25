//! `std::array::from_fn` of 64 values that have no default, as the names an archive encoder keeps
//! for each depth, and a `Cow` answering its own text.

use std::borrow::Cow;

struct Names {
    previous: [Vec<u8>; 64],
}

trait Text {
    fn text(&self) -> Result<&str, ()>;
}

impl Text for Cow<'_, str> {
    fn text(&self) -> Result<&str, ()> {
        Ok(self)
    }
}

fn main() {
    let mut names = Names { previous: std::array::from_fn(|_| Vec::new()) };
    names.previous[63].push(b'a');
    println!("{:?} {:?} {}", names.previous[0], names.previous[63], names.previous.len());
    let cow: Cow<str> = Cow::Owned("owned".to_string());
    println!("{:?}", cow.text());
}
