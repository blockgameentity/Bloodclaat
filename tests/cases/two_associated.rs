//! A struct over two associated types of one parameter, answered by a trait's method that takes no
//! `Self`, as `zmij`'s `DecDigits` is by `to_digits`.

use std::fmt::Debug;

trait Float: Copy {
    type Sig: Copy + Debug;
    type Digits: Copy + Debug;
    const BITS: u32;
    fn sig(self) -> Self::Sig;
    fn digits(value: u64) -> Dec<Self>;
    fn packed(value: u64) -> Both<Self>;
}

struct Dec<F: Float> {
    digits: F::Digits,
    len: u32,
}

struct Both<F: Float> {
    dec: Dec<F>,
    sig: F::Sig,
}

impl Float for f32 {
    type Sig = u32;
    type Digits = u64;
    const BITS: u32 = 32;
    fn sig(self) -> u32 {
        self.to_bits()
    }
    fn digits(value: u64) -> Dec<f32> {
        Dec { digits: value + 1, len: 1 }
    }
    fn packed(value: u64) -> Both<f32> {
        Both { dec: Self::digits(value), sig: 7 }
    }
}

impl Float for f64 {
    type Sig = u64;
    type Digits = (u32, u32);
    const BITS: u32 = 64;
    fn sig(self) -> u64 {
        self.to_bits()
    }
    fn digits(value: u64) -> Dec<f64> {
        Dec { digits: (value as u32, 2), len: 2 }
    }
    fn packed(value: u64) -> Both<f64> {
        Both { dec: Self::digits(value), sig: 9 }
    }
}

trait Value: Float {
    fn sig_value(self) -> u64;
}

impl Value for f32 {
    fn sig_value(self) -> u64 {
        3
    }
}

impl Value for f64 {
    fn sig_value(self) -> u64 {
        4
    }
}

pub fn run() {
    println!("{}", show_value(1.5f32));
    println!("{}", show_value(2.5f64));
}

fn show_value<F: Value>(x: F) -> String {
    let one = F::digits(x.sig_value());
    let both = F::packed(1);
    format!("{} {:?} {:?} {} {:?} {:?}", F::BITS, x.sig(), one.digits, one.len, both.dec.digits, both.sig)
}

fn main() {
    run();
}
