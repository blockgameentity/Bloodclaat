//! A stand-in for `rkyv`, none of which is translated: the paths and the format of the two calls.
//! Where the real one has derives, `archive!` writes the type, its `Archived` twin and the impl.

pub use api::high::{checked::from_bytes, to_bytes};

pub mod rancor {
    #[derive(Debug)]
    pub struct Error;

    impl std::fmt::Display for Error {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("the archive is damaged")
        }
    }
}

pub mod util {
    pub mod alloc {
        pub mod aligned_vec {
            pub struct AlignedVec<const ALIGNMENT: usize = 16>(Vec<u8>);

            impl<const ALIGNMENT: usize> AlignedVec<ALIGNMENT> {
                pub fn with_capacity(capacity: usize) -> Self {
                    AlignedVec(Vec::with_capacity(capacity))
                }

                pub fn extend_from_slice(&mut self, bytes: &[u8]) {
                    self.0.extend_from_slice(bytes);
                }

                pub fn push(&mut self, byte: u8) {
                    self.0.push(byte);
                }

                pub fn len(&self) -> usize {
                    self.0.len()
                }

                pub fn as_slice(&self) -> &[u8] {
                    &self.0
                }
            }

            impl<const ALIGNMENT: usize> std::ops::Deref for AlignedVec<ALIGNMENT> {
                type Target = [u8];

                fn deref(&self) -> &[u8] {
                    &self.0
                }
            }
        }
    }

    pub use alloc::aligned_vec::AlignedVec;
}

/// A number or a tuple of numbers, as an archived list holds it.
pub trait Item: Copy {
    const SIZE: usize;
    const ALIGN: usize;
    fn put(self, into: &mut util::AlignedVec);
    fn get(of: &[u8]) -> Self;
}

pub fn pad(into: &mut util::AlignedVec, align: usize) {
    while into.len() % align != 0 {
        into.push(0);
    }
}

impl Item for u8 {
    const SIZE: usize = 1;
    const ALIGN: usize = 1;
    fn put(self, into: &mut util::AlignedVec) {
        into.push(self);
    }
    fn get(of: &[u8]) -> u8 {
        of[0]
    }
}

impl Item for u32 {
    const SIZE: usize = 4;
    const ALIGN: usize = 4;
    fn put(self, into: &mut util::AlignedVec) {
        into.extend_from_slice(&self.to_le_bytes());
    }
    fn get(of: &[u8]) -> u32 {
        u32::from_le_bytes([of[0], of[1], of[2], of[3]])
    }
}

impl Item for (u32, u8) {
    const SIZE: usize = 8;
    const ALIGN: usize = 4;
    fn put(self, into: &mut util::AlignedVec) {
        self.0.put(into);
        self.1.put(into);
        pad(into, 4);
    }
    fn get(of: &[u8]) -> (u32, u8) {
        (u32::get(of), of[4])
    }
}

/// Writes the items of a list and says where they start.
pub fn put_list<T: Item>(list: &[T], into: &mut util::AlignedVec) -> (usize, usize) {
    pad(into, T::ALIGN);
    let first = into.len();
    for &item in list {
        item.put(into);
    }
    (first, list.len())
}

/// The list whose eight bytes stand at `at`, which is to lie from `start` on and before `end`.
pub fn get_list<T: Item>(of: &[u8], at: usize, start: &mut usize, end: usize) -> Option<Vec<T>> {
    let offset = i32::from_le_bytes([of[at], of[at + 1], of[at + 2], of[at + 3]]);
    let len = u32::get(&of[at + 4..]) as usize;
    let first = at.checked_add_signed(offset as isize)?;
    if first < *start || first > end || len > (end - first) / T::SIZE || first % T::ALIGN != 0 {
        return None;
    }
    *start = first + len * T::SIZE;
    Some((0..len).map(|n| T::get(&of[first + n * T::SIZE..])).collect())
}

pub trait Archive: Sized {
    fn write(&self, into: &mut util::AlignedVec);
    fn read(of: &[u8]) -> Option<Self>;
}

pub mod api {
    pub mod high {
        use crate::util::AlignedVec;
        use crate::Archive;

        pub fn to_bytes<E: Default>(value: &impl Archive) -> Result<AlignedVec, E> {
            let mut into = AlignedVec::with_capacity(0);
            value.write(&mut into);
            Ok(into)
        }

        pub mod checked {
            use crate::Archive;

            pub fn from_bytes<T: Archive, E: Default>(bytes: &[u8]) -> Result<T, E> {
                T::read(bytes).ok_or_else(E::default)
            }
        }
    }
}

impl Default for rancor::Error {
    fn default() -> Self {
        rancor::Error
    }
}

#[macro_export]
macro_rules! archive {
    ($name:ident, $archived:ident { $($field:ident : $item:ty),* }) => {
        #[derive(Debug, PartialEq)]
        pub struct $name {
            $(pub $field: Vec<$item>,)*
        }

        pub struct $archived;

        impl $crate::Archive for $name {
            fn write(&self, into: &mut $crate::util::AlignedVec) {
                $(let $field = $crate::put_list(&self.$field, into);)*
                $crate::pad(into, 4);
                $(
                    let back = (into.len() - $field.0) as u32;
                    into.extend_from_slice(&0u32.wrapping_sub(back).to_le_bytes());
                    into.extend_from_slice(&($field.1 as u32).to_le_bytes());
                )*
            }

            fn read(of: &[u8]) -> Option<Self> {
                let size = 8 * [$(stringify!($field)),*].len();
                if of.len() < size || (of.len() - size) % 4 != 0 {
                    return None;
                }
                let root = of.len() - size;
                let mut start = 0;
                let mut at = root;
                $(
                    let $field = $crate::get_list(of, at, &mut start, root)?;
                    at += 8;
                )*
                let _ = at;
                Some($name { $($field),* })
            }
        }
    };
}
