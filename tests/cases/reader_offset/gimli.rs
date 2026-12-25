//! gimli's `ReaderOffset`, as far as its impls for `u64` and `usize` are written apart: every value
//! of 64 bits gets the same answer from both.

pub mod read {
    pub trait ReaderOffset: Copy {
        fn from_u8(offset: u8) -> Self;
        fn from_u64(offset: u64) -> Option<Self>;
        fn into_u64(self) -> u64;
    }

    impl ReaderOffset for u64 {
        fn from_u8(offset: u8) -> Self {
            u64::from(offset)
        }

        fn from_u64(offset: u64) -> Option<Self> {
            Some(offset)
        }

        fn into_u64(self) -> u64 {
            self
        }
    }

    impl ReaderOffset for usize {
        fn from_u8(offset: u8) -> Self {
            offset as usize
        }

        fn from_u64(offset: u64) -> Option<Self> {
            let narrow = offset as usize;
            if narrow as u64 == offset {
                Some(narrow)
            } else {
                None
            }
        }

        fn into_u64(self) -> u64 {
            self as u64
        }
    }

    pub fn moved<T: ReaderOffset>(offset: u64, by: u8) -> u64 {
        match T::from_u64(offset) {
            Some(found) => found.into_u64().wrapping_add(T::from_u8(by).into_u64()),
            None => 0,
        }
    }
}
