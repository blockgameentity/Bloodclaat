// A `Debug` written by hand that calls the C library, in a list, an enum and a generic struct whose types are known.
use std::fmt;

#[derive(Clone, Copy, PartialEq)]
struct Half(u16);

impl Half {
    fn to_f32(self) -> f32 {
        let e = ((self.0 >> 10) & 31) as i32 - 15;
        let m = (self.0 & 1023) as f32 / 1024.0 + 1.0;
        m * (e as f32).exp2()
    }
}

impl fmt::Debug for Half {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.to_f32(), f)
    }
}

#[derive(Debug, Clone)]
enum Decoded {
    Bytes(Vec<u8>),
    Halves(Vec<Half>),
}

#[derive(Debug, Clone)]
struct Pair<T> {
    left: T,
    right: T,
}

fn main() {
    let pair = Pair { left: Half(0x3C00), right: Half(0x4000) };
    println!("{pair:?} {:?}", Pair { left: 1, right: 2 });
    println!("{:?}", vec![Pair { left: Decoded::Halves(vec![Half(0x4100)]), right: Decoded::Bytes(vec![1]) }]);
    println!("{:?}", Some(pair.right));
}
