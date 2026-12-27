// The operators that a macro writes for two types of one generic struct: which is called is said
// by the type argument alone.
use std::ops::{Add, BitXor, Shr};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lanes<T>(pub T, pub T);


macro_rules! operators {
    ($lanes:ty, $word:ident) => {
        impl Add for $lanes {
            type Output = Self;
            fn add(self, rhs: Self) -> Self::Output { Lanes(self.0.wrapping_add(rhs.0), self.1.wrapping_add(rhs.1)) }
        }
        impl BitXor for $lanes {
            type Output = Self;
            fn bitxor(self, rhs: Self) -> Self::Output { Lanes(self.0 ^ rhs.0, self.1 ^ rhs.1) }
        }
        impl Shr<$lanes> for $lanes {
            type Output = Self;
            fn shr(self, rhs: Self) -> Self::Output { Lanes(self.0 >> rhs.0, self.1 >> rhs.1) }
        }
        impl Mixed for $lanes {
            fn mixed(self, by: Self) -> Self { (self + by) ^ (self >> Lanes(1 as $word, 3 as $word)) }
        }
    };
}

pub trait Mixed: Copy {
    fn mixed(self, by: Self) -> Self;
}

operators!(Lanes<u32>, u32);
operators!(Lanes<u64>, u64);

pub fn run() -> String {
    let narrow = Lanes(u32::MAX, 40u32);
    let wide = Lanes(u32::MAX as u64, 1u64 << 40);
    let narrow_by = Lanes(2u32, 5u32);
    let wide_by = Lanes(2u64, 5u64);
    format!("{:?} {:?} {:?} {:?}", narrow ^ narrow_by, wide ^ wide_by, narrow.mixed(narrow_by), wide.mixed(wide_by))
}
