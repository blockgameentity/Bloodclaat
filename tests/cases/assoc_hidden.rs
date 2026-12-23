//! An associated type that shares its name with a type of the crate.
pub struct Buffer {
    used: u32,
}

mod sealed {
    pub trait Sealed {
        type Buffer;
        fn put(self, buf: Self::Buffer) -> u32;
    }
}

use sealed::Sealed;

impl Sealed for u8 {
    type Buffer = u32;
    fn put(self, buf: u32) -> u32 {
        buf + u32::from(self)
    }
}

trait Doubled: Sealed {
    fn twice(self, buf: Self::Buffer) -> u32;
}

impl Doubled for u8 {
    fn twice(self, buf: u32) -> u32 {
        buf * 2 + u32::from(self)
    }
}

fn once<T: Sealed<Buffer = u32>>(x: T) -> u32 {
    let buf = 100;
    x.put(buf)
}

pub fn run() -> String {
    let b = Buffer { used: 1 };
    format!("{} {} {}\n", once(7u8), 7u8.twice(50), b.used)
}
