//@ gap: a Debug that needs effects, called through a bound
// A derived `Debug` that leads to one written by hand which calls the C library, asked for by a function that only
// knows `T: Debug`: Blood keeps the method of a trait pure.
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

fn show<T: fmt::Debug>(t: T) -> String {
    format!("<{t:?}>")
}

fn show_all<T: fmt::Debug>(all: &[T]) {
    for t in all {
        println!("{}", show(t));
    }
}

fn main() {
    println!("{}", show(Decoded::Halves(vec![Half(0x4100)])));
    println!("{}", show(Some(Decoded::Bytes(vec![1, 2]))));
    show_all(&[Decoded::Halves(vec![]), Decoded::Bytes(vec![3])]);
    println!("{:?}", Pair { left: Half(0x3C00), right: Half(0x4000) });
    println!("{}", show(Pair { left: 1, right: 2 }));
}
