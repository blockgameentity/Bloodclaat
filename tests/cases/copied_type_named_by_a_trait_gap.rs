//@ gap: its trait names a type that has no translation there
// A trait whose method answers a type that is written per type argument, over its associated type: the trait can name none
// of the copies, and no more can an impl of it.
use std::rc::{Rc, Weak};

struct Seen<P> {
    of: Weak<P>,
    times: u32,
}

trait Image {
    type Pixel;
    fn width(&self) -> usize;
    fn seen(&self) -> Option<Seen<Self::Pixel>> {
        None
    }
}

struct Buffer {
    first: Rc<u8>,
}

impl Image for Buffer {
    type Pixel = u8;
    fn width(&self) -> usize {
        1
    }
    fn seen(&self) -> Option<Seen<u8>> {
        Some(Seen { of: Rc::downgrade(&self.first), times: 3 })
    }
}

struct Empty;

impl Image for Empty {
    type Pixel = u16;
    fn width(&self) -> usize {
        0
    }
}

fn main() {
    let b = Buffer { first: Rc::new(7) };
    let s = b.seen().unwrap();
    println!("{} {} {:?}", b.width(), s.times, s.of.upgrade());
    println!("{} {}", Empty.width(), Empty.seen().is_none());
}
