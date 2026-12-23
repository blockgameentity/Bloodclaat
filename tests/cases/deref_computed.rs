//! A `Deref` that computes what it lends is a method, called wherever Rust calls it.
use std::ops::Deref;

struct Buf {
    data: Vec<u8>,
    len: usize,
}

impl Deref for Buf {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        println!("deref buf");
        &self.data[..self.len]
    }
}

struct Either {
    first: bool,
    a: String,
    b: String,
}

impl Deref for Either {
    type Target = str;
    fn deref(&self) -> &str {
        if self.first {
            &self.a
        } else {
            &self.b
        }
    }
}

fn sum(x: &[u8]) -> u32 {
    let mut n = 0;
    for v in x {
        n += *v as u32;
    }
    n
}

pub fn run() -> String {
    let buf = Buf { data: vec![1, 2, 3, 4], len: 3 };
    let e = Either { first: false, a: String::from("one"), b: String::from("three") };
    format!("{} {} {} {} {}\n", buf.len(), sum(&buf), buf[1], e.len(), &*e)
}
