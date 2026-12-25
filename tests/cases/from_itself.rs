//! `Self::from` of a `Self` is the value itself, though the type also has `From<Self> for u16`, as the
//! masks of x11rb, whose `|=` says `*self = *self | Self::from(other)`.

#[derive(Clone, Copy)]
struct Mask(u16);

impl From<Mask> for u16 {
    fn from(mask: Mask) -> Self {
        mask.0
    }
}

impl From<u16> for Mask {
    fn from(bits: u16) -> Self {
        Mask(bits)
    }
}

macro_rules! bitor {
    ($t:ty, $u:ty) => {
        impl std::ops::BitOr for $t {
            type Output = $t;
            fn bitor(self, other: Self) -> Self::Output {
                Self::from(<$u>::from(self) | <$u>::from(other))
            }
        }
        impl std::ops::BitOr<$u> for $t {
            type Output = $t;
            fn bitor(self, other: $u) -> Self::Output {
                self | Self::from(other)
            }
        }
        impl std::ops::BitOrAssign for $t {
            fn bitor_assign(&mut self, other: $t) {
                *self = *self | Self::from(other)
            }
        }
        impl std::ops::BitOrAssign<$t> for $u {
            fn bitor_assign(&mut self, other: $t) {
                *self |= Self::from(other)
            }
        }
        impl std::ops::BitOrAssign<$u> for $t {
            fn bitor_assign(&mut self, other: $u) {
                self.0 |= other
            }
        }
    };
}
bitor!(Mask, u16);

fn main() {
    let mut mask = Mask(1);
    mask |= Mask(2);
    mask |= 4u16;
    let mut bits = 8u16;
    bits |= mask;
    let both = Mask::from(mask) | Mask(16);
    println!("{} {} {}", mask.0, bits, both.0);
}
