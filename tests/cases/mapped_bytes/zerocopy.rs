//! A stand-in for `zerocopy`, none of which is translated: the reads and byte-order numbers the case
//! uses. Where the real one has derives, this has one marker to implement.

pub use byteorder::{LittleEndian, U16, U32, U64};

pub struct SizeError;

/// # Safety
/// The type is `repr(C)`, has alignment 1 and takes any bytes.
pub unsafe trait Plain: Copy {}

// SAFETY: a byte is one.
unsafe impl Plain for u8 {}
// SAFETY: the same.
unsafe impl Plain for i8 {}

pub trait FromBytes {
    fn read_from_prefix(bytes: &[u8]) -> Result<(Self, &[u8]), SizeError>
    where
        Self: Sized + Plain,
    {
        if bytes.len() < size_of::<Self>() {
            return Err(SizeError);
        }
        let (first, rest) = bytes.split_at(size_of::<Self>());
        // SAFETY: the size is right.
        Ok((unsafe { std::ptr::read_unaligned(first.as_ptr().cast::<Self>()) }, rest))
    }
    fn read_from_suffix(bytes: &[u8]) -> Result<(&[u8], Self), SizeError>
    where
        Self: Sized + Plain,
    {
        if bytes.len() < size_of::<Self>() {
            return Err(SizeError);
        }
        let (rest, last) = bytes.split_at(bytes.len() - size_of::<Self>());
        // SAFETY: the size is right.
        Ok((rest, unsafe { std::ptr::read_unaligned(last.as_ptr().cast::<Self>()) }))
    }
    fn ref_from_suffix(bytes: &[u8]) -> Result<(&[u8], &Self), SizeError>
    where
        Self: Plain,
    {
        if bytes.len() < size_of::<Self>() {
            return Err(SizeError);
        }
        let (rest, last) = bytes.split_at(bytes.len() - size_of::<Self>());
        // SAFETY: the size is right and the alignment 1.
        Ok((rest, unsafe { &*last.as_ptr().cast::<Self>() }))
    }
    fn read_from_bytes(bytes: &[u8]) -> Result<Self, SizeError>
    where
        Self: Sized;
    fn ref_from_bytes(bytes: &[u8]) -> Result<&Self, SizeError>;
    fn ref_from_prefix(bytes: &[u8]) -> Result<(&Self, &[u8]), SizeError>;
}

impl<T: Plain> FromBytes for T {
    fn read_from_bytes(bytes: &[u8]) -> Result<Self, SizeError> {
        T::ref_from_bytes(bytes).copied_value()
    }

    fn ref_from_bytes(bytes: &[u8]) -> Result<&Self, SizeError> {
        if bytes.len() != size_of::<T>() {
            return Err(SizeError);
        }
        // SAFETY: the size is right and the alignment 1.
        Ok(unsafe { &*bytes.as_ptr().cast::<T>() })
    }

    fn ref_from_prefix(bytes: &[u8]) -> Result<(&Self, &[u8]), SizeError> {
        if bytes.len() < size_of::<T>() {
            return Err(SizeError);
        }
        let (first, rest) = bytes.split_at(size_of::<T>());
        // SAFETY: as above.
        Ok((unsafe { &*first.as_ptr().cast::<T>() }, rest))
    }
}

trait Copied<T> {
    fn copied_value(self) -> Result<T, SizeError>;
}

impl<T: Copy> Copied<T> for Result<&T, SizeError> {
    fn copied_value(self) -> Result<T, SizeError> {
        match self {
            Ok(value) => Ok(*value),
            Err(error) => Err(error),
        }
    }
}

impl<T: Plain> FromBytes for [T] {
    fn read_from_bytes(_: &[u8]) -> Result<Self, SizeError>
    where
        Self: Sized,
    {
        Err(SizeError)
    }

    fn ref_from_bytes(bytes: &[u8]) -> Result<&Self, SizeError> {
        if bytes.len() % size_of::<T>() != 0 {
            return Err(SizeError);
        }
        let count = bytes.len() / size_of::<T>();
        // SAFETY: whole elements of alignment 1.
        Ok(unsafe { std::slice::from_raw_parts(bytes.as_ptr().cast::<T>(), count) })
    }

    fn ref_from_prefix(_: &[u8]) -> Result<(&Self, &[u8]), SizeError> {
        Err(SizeError)
    }
}

pub mod byteorder {
    #[derive(Clone, Copy)]
    pub enum LittleEndian {}

    macro_rules! number {
        ($name:ident, $of:ty) => {
            #[derive(Clone, Copy)]
            #[repr(transparent)]
            pub struct $name<O>([u8; size_of::<$of>()], std::marker::PhantomData<O>);

            impl $name<LittleEndian> {
                pub fn new(value: $of) -> Self {
                    $name(value.to_le_bytes(), std::marker::PhantomData)
                }

                pub fn get(self) -> $of {
                    <$of>::from_le_bytes(self.0)
                }
            }

            // SAFETY: bytes, and any of them.
            unsafe impl crate::Plain for $name<LittleEndian> {}
        };
    }

    number!(U16, u16);
    number!(U32, u32);
    number!(U64, u64);

    pub mod little_endian {
        pub type U16 = super::U16<super::LittleEndian>;
        pub type U32 = super::U32<super::LittleEndian>;
        pub type U64 = super::U64<super::LittleEndian>;
    }
}

/// # Safety
/// As the real trait, only its derive implements it.
pub unsafe trait Checked {
    const LAYOUT: usize;
    fn is_safe() -> bool;
}

/// What a derive writes: an impl in an unnamed constant, with an item inside its method.
#[macro_export]
macro_rules! checked {
    ($t:ty) => {
        const _: () = {
            // SAFETY: the derive's to say.
            unsafe impl $crate::Checked for $t {
                const LAYOUT: usize = size_of::<$t>();
                fn is_safe() -> bool {
                    fn assert_is_checked<T: $crate::Checked>() {}
                    assert_is_checked::<$t>();
                    true
                }
            }
        };
    };
}

pub trait IntoBytes {
    fn as_bytes(&self) -> &[u8];
    fn write_to(&self, into: &mut [u8]) -> Result<(), SizeError>;
    fn write_to_prefix(&self, into: &mut [u8]) -> Result<(), SizeError>;
    fn write_to_suffix(&self, into: &mut [u8]) -> Result<(), SizeError>;
}

impl<T: Plain> IntoBytes for T {
    fn as_bytes(&self) -> &[u8] {
        // SAFETY: the type has no padding.
        unsafe { std::slice::from_raw_parts((self as *const T).cast::<u8>(), size_of::<T>()) }
    }

    fn write_to(&self, into: &mut [u8]) -> Result<(), SizeError> {
        if into.len() != size_of::<T>() {
            return Err(SizeError);
        }
        into.copy_from_slice(self.as_bytes());
        Ok(())
    }

    fn write_to_prefix(&self, into: &mut [u8]) -> Result<(), SizeError> {
        if into.len() < size_of::<T>() {
            return Err(SizeError);
        }
        into[..size_of::<T>()].copy_from_slice(self.as_bytes());
        Ok(())
    }

    fn write_to_suffix(&self, into: &mut [u8]) -> Result<(), SizeError> {
        if into.len() < size_of::<T>() {
            return Err(SizeError);
        }
        let at = into.len() - size_of::<T>();
        into[at..].copy_from_slice(self.as_bytes());
        Ok(())
    }
}
