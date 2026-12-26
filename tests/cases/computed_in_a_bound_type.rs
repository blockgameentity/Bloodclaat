// The type an impl binds has a const argument that is computed, as zerovec's numbers without alignment
// have: rustdoc writes it as `{ _ }`, and the bodies of the block have the number.
use std::mem::size_of;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RawBytes<const N: usize>(pub [u8; N]);

pub trait AsRaw: Copy {
    type Raw: Copy;
    fn to_raw(self) -> Self::Raw;
    fn from_raw(raw: Self::Raw) -> Self;
}

macro_rules! raw_number {
    ($type:ty) => {
        impl AsRaw for $type {
            type Raw = RawBytes<{ size_of::<$type>() }>;
            fn to_raw(self) -> Self::Raw {
                RawBytes(self.to_le_bytes())
            }
            fn from_raw(raw: Self::Raw) -> Self {
                <$type>::from_le_bytes(raw.0)
            }
        }
    };
}

macro_rules! raw_from {
    ($type:ty, $from:ident, $as_it:ident) => {
        impl From<$type> for RawBytes<{ size_of::<$type>() }> {
            fn from(value: $type) -> Self {
                Self(value.to_le_bytes())
            }
        }
        impl RawBytes<{ size_of::<$type>() }> {
            pub const fn $from(v: $type) -> Self {
                RawBytes(v.to_le_bytes())
            }
            pub fn $as_it(&self) -> $type {
                <$type>::from_le_bytes(self.0)
            }
        }
    };
}

raw_from!(u16, from_unsigned, as_unsigned);
raw_from!(i16, from_signed, as_signed);
raw_from!(u32, from_wide, as_wide);

raw_number!(u16);
raw_number!(u32);
raw_number!(i64);

impl AsRaw for u8 {
    type Raw = u8;
    fn to_raw(self) -> u8 {
        self
    }
    fn from_raw(raw: u8) -> u8 {
        raw
    }
}

pub struct RawList<T: AsRaw> {
    items: Vec<T::Raw>,
}

impl<T: AsRaw> RawList<T> {
    pub fn new(of: &[T]) -> Self {
        RawList { items: of.iter().map(|x| x.to_raw()).collect() }
    }
    pub fn get(&self, i: usize) -> Option<T> {
        self.items.get(i).map(|r| T::from_raw(*r))
    }
}

pub fn run() -> String {
    let a = RawList::<u16>::new(&[1, 515, 65535]);
    let b = RawList::<u32>::new(&[7, 1 << 30]);
    let c = RawList::<i64>::new(&[-2]);
    let d = RawList::<u8>::new(&[9]);
    let raw = 515u16.to_raw();
    let e = RawBytes::from(-2i16);
    let f = RawBytes::<2>::from_unsigned(258);
    let g: RawBytes<4> = 7u32.into();
    let more = format!("{} {} {} {:?}", e.as_unsigned(), f.as_signed(), g.as_wide(), RawBytes::from_signed(-1));
    format!("{more} {:?} {:?} {:?} {:?} {:?} {:?}", a.get(1), b.get(1), c.get(0), d.get(0), raw, a.get(3))
}
