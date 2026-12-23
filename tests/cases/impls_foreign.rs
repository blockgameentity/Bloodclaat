//! Operator and comparison impls whose implementing type is a primitive or a reference, written by
//! hand and by macro.
use std::ops::{Add, AddAssign, Sub};

struct Le(u16);

macro_rules! both {
    ($trait:ident, $fn:ident) => {
        impl $trait<u16> for Le {
            type Output = u16;
            fn $fn(self, o: u16) -> u16 {
                self.0.$fn(o)
            }
        }
        impl $trait<Le> for u16 {
            type Output = u16;
            fn $fn(self, o: Le) -> u16 {
                self.$fn(o.0)
            }
        }
        impl<'a> $trait<&'a Le> for &'a u16 {
            type Output = u16;
            fn $fn(self, o: &'a Le) -> u16 {
                self.$fn(o.0)
            }
        }
    };
}

both!(Add, add);
both!(Sub, sub);

impl AddAssign<Le> for u16 {
    fn add_assign(&mut self, o: Le) {
        *self += o.0;
    }
}

impl PartialEq<Le> for u16 {
    fn eq(&self, o: &Le) -> bool {
        *self == o.0 + 1
    }
}

pub fn run() -> String {
    let mut x = 10u16;
    x += Le(5);
    let a = x + Le(1);
    let b = &x + &Le(2);
    let c = 100u16 - Le(1);
    format!("{x} {a} {b} {c} {} {} {}\n", Le(3) + 4, x == Le(14), x != Le(15))
}
