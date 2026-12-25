//! A constant of a type that owns a list, put in place of a value that is taken out: the constant
//! is given anew each time.
use std::mem;

struct Big {
    negative: bool,
    digits: Vec<u32>,
}

impl Big {
    const ZERO: Big = Big { negative: false, digits: Vec::new() };

    fn add(&mut self, n: u32) {
        let mut taken = mem::replace(self, Self::ZERO);
        taken.digits.push(n);
        *self = taken;
    }

    fn drain(&mut self) -> Big {
        mem::replace(self, Big::ZERO)
    }
}

fn main() {
    let mut big = Big { negative: true, digits: vec![1] };
    big.add(2);
    big.add(3);
    let old = big.drain();
    big.add(4);
    println!("{} {:?} {} {:?}", old.negative, old.digits, big.negative, big.digits);
}
