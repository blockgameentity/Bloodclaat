mod ule {
    pub unsafe trait Ule: Sized + Copy {
        fn width() -> usize;
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    #[repr(transparent)]
    pub struct RawBytes<const N: usize>(pub [u8; N]);

    unsafe impl<const N: usize> Ule for RawBytes<N> {
        fn width() -> usize {
            N
        }
    }

    impl<const N: usize> RawBytes<N> {
        pub const fn from_array(bytes: [u8; N]) -> Self {
            Self(bytes)
        }
    }
}

mod parts {
    use super::ule::{RawBytes, Ule};

    pub unsafe trait Integer: Ule {
        const MAX: u32;
        const SIZE: usize;
        fn value(self) -> usize;
    }

    unsafe impl Integer for RawBytes<2> {
        const MAX: u32 = u16::MAX as u32;
        const SIZE: usize = std::mem::size_of::<Self>();
        fn value(self) -> usize {
            u16::from_le_bytes(self.0) as usize
        }
    }

    unsafe impl Integer for RawBytes<4> {
        const MAX: u32 = u32::MAX;
        const SIZE: usize = std::mem::size_of::<Self>();
        fn value(self) -> usize {
            u32::from_le_bytes(self.0) as usize
        }
    }

    pub trait Format {
        type Index: Integer;
        fn make(bytes: &[u8]) -> Self::Index;
    }

    pub struct Short;
    impl Format for Short {
        type Index = RawBytes<2>;
        fn make(bytes: &[u8]) -> RawBytes<2> {
            RawBytes::from_array([bytes[0], bytes[1]])
        }
    }

    pub fn total<F: Format>(bytes: &[u8]) -> (usize, usize, u32) {
        let one = F::make(bytes);
        (one.value() * 10 + <F::Index as Integer>::SIZE, <F::Index as Ule>::width(), <F::Index as Integer>::MAX)
    }
}

fn main() {
    let (value, width, max) = parts::total::<parts::Short>(&[1, 1]);
    println!("{value} {width} {max}");
}
