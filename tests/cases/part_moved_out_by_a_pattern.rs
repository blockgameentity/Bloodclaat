//! `let Big { data, .. } = self` of an owned value whose other fields are read afterwards, as num-bigint multiplies.
use std::ops::{Mul, MulAssign};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sign {
    Minus,
    Plus,
}

#[derive(Clone, Debug)]
pub struct Digits {
    digits: Vec<u32>,
}

#[derive(Clone, Debug)]
pub struct Big {
    sign: Sign,
    data: Digits,
}

impl Mul for Sign {
    type Output = Sign;
    fn mul(self, other: Sign) -> Sign {
        if self == other {
            Sign::Plus
        } else {
            Sign::Minus
        }
    }
}

macro_rules! digits {
    ($($other:ty, $own:ty;)*) => {$(
        impl Mul<$other> for $own {
            type Output = Digits;
            fn mul(self, other: $other) -> Digits {
                Digits { digits: self.digits.iter().zip(&other.digits).map(|(a, b)| a * b).collect() }
            }
        }
    )*};
}
digits! { Digits, Digits; Digits, &Digits; &Digits, Digits; &Digits, &Digits; }

impl MulAssign<Digits> for Digits {
    fn mul_assign(&mut self, other: Digits) {
        *self = &*self * other;
    }
}

impl MulAssign<&Digits> for Digits {
    fn mul_assign(&mut self, other: &Digits) {
        *self = &*self * other;
    }
}

macro_rules! big {
    ($($other:ty, $own:ty;)*) => {$(
        impl Mul<$other> for $own {
            type Output = Big;
            fn mul(self, other: $other) -> Big {
                let Big { data: x, .. } = self;
                let Big { data: y, .. } = other;
                Big { sign: self.sign * other.sign, data: x * y }
            }
        }
    )*};
}
big! { Big, Big; Big, &Big; &Big, Big; &Big, &Big; }

macro_rules! big_assign {
    ($($other:ty;)*) => {$(
        impl MulAssign<$other> for Big {
            fn mul_assign(&mut self, other: $other) {
                let Big { data: y, .. } = other;
                self.data *= y;
                self.sign = self.sign * other.sign;
            }
        }
    )*};
}
big_assign! { Big; &Big; }

fn main() {
    let a = Big {
        sign: Sign::Minus,
        data: Digits { digits: vec![2, 3] },
    };
    let b = Big {
        sign: Sign::Plus,
        data: Digits {
            digits: vec![5, 7, 9],
        },
    };
    println!("{:?} {:?}", &a * &b, a.clone() * b.clone());
    println!("{:?} {:?}", &a * b.clone(), a.clone() * &b);
    let mut c = a.clone();
    c *= b.clone();
    c *= &a;
    println!("{c:?}");
    let Big { mut data, sign } = c;
    data.digits.push(1);
    println!("{data:?} {sign:?}");
}
