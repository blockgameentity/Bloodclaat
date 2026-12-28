// The last value of a block with something to close: where it is made of constants and numbers and texts of its own it stands last,
// after what is closed. Where it calls, counts, stops or reads what a `drop` changes it is worked out first, as in Rust.
// Of those in `plain` only `least` is: it reads the size of what is closed.
//@ file-lacks: plain.blood let result:
//@ file-has: plain.blood return .Err("nothing")
//@ file-has: plain.blood let result = if n > door.size { n } else { LEAST }
//@ file-has: first.blood let result
use std::cell::Cell;

pub struct Door<'a> {
    pub name: &'static str,
    pub closed: &'a Cell<u32>,
    pub size: u32,
}

impl Drop for Door<'_> {
    fn drop(&mut self) {
        self.closed.set(self.closed.get() + 1);
        println!("close {} as {}", self.name, self.closed.get());
    }
}

pub fn open<'a>(name: &'static str, closed: &'a Cell<u32>) -> Door<'a> {
    println!("open {name}");
    Door { name, closed, size: name.len() as u32 }
}

mod plain;
mod first;

fn main() {
    let closed = Cell::new(0);
    println!("{:?} {:?}", plain::answered(&closed, "ok so"), plain::answered(&closed, "no"));
    for n in [0, 1, 2, 9] {
        println!("{:?} {}", plain::early(&closed, n), plain::told(&closed, n));
    }
    println!("{}", plain::least(&closed, 9) + plain::least(&closed, 1));
    println!("{:?} {}", plain::refused(&closed, 8).unwrap(), plain::refused(&closed, 1).unwrap_err());
    println!("{}", first::counted(&closed));
    println!("{}", first::part(&closed));
    println!("{:?} {:?}", first::called(&closed, 3), first::called(&closed, 0));
    println!("{}", first::shared(&Cell::new(5)));
    println!("{:?}", first::stopped(&closed, 7));
    println!("{}", closed.get());
}
