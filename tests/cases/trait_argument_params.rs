// Impls with a parameter only the trait's argument says, over ranges and tuples, as winnow's
// `ContainsToken<C1> for RangeInclusive<C2>`: called for a known token type.
use std::ops::RangeInclusive;

pub trait Token: Copy {
    fn code(self) -> u32;
}

impl Token for u8 {
    fn code(self) -> u32 {
        self as u32
    }
}

pub trait Contains<T> {
    fn has(&self, token: T) -> bool;
}

impl Contains<u8> for u8 {
    fn has(&self, token: u8) -> bool {
        *self == token
    }
}

impl<C1: Token, C2: Token> Contains<C1> for RangeInclusive<C2> {
    fn has(&self, token: C1) -> bool {
        let code = token.code();
        self.start().clone().code() <= code && code <= self.end().clone().code()
    }
}

impl<T: Clone, F1: Contains<T>, F2: Contains<T>> Contains<T> for (F1, F2) {
    fn has(&self, token: T) -> bool {
        self.0.has(token.clone()) || self.1.has(token)
    }
}

const LOW: (u8, RangeInclusive<u8>) = (9, b'a'..=b'f');

pub fn run() -> String {
    let digit = b'0'..=b'9';
    let mut out = String::new();
    for b in [b'5', b'c', b'z', 9] {
        out.push_str(&format!("{}{} ", digit.has(b) as u8, LOW.has(b) as u8));
    }
    out
}

fn main() {
    println!("{}", run());
}
