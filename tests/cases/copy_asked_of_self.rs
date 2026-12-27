use std::mem::MaybeUninit;

// `trait Raw where Self: Copy` asks what `trait Raw: Copy` asks, as zerovec's `ULE`: a type parameter
// bound by it is copied.
trait Raw
where
    Self: Sized,
    Self: Copy + 'static,
{
    fn weight(self) -> u32;
}

trait Kept: Copy {
    type Raw: Raw;
    fn to_raw(self) -> Self::Raw;
    fn from_raw(raw: Self::Raw) -> Self;
}

#[derive(Clone, Copy)]
struct Bytes([u8; 2]);

impl Raw for Bytes {
    fn weight(self) -> u32 {
        self.0[0] as u32 + self.0[1] as u32
    }
}

impl Kept for u16 {
    type Raw = Bytes;
    fn to_raw(self) -> Bytes {
        Bytes(self.to_le_bytes())
    }
    fn from_raw(raw: Bytes) -> u16 {
        u16::from_le_bytes(raw.0)
    }
}

struct Maybe<U>(bool, MaybeUninit<U>);

impl<U: Copy> Copy for Maybe<U> {}
impl<U: Copy> Clone for Maybe<U> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<U: Copy> Maybe<U> {
    fn get(self) -> Option<U> {
        if self.0 { unsafe { Some(self.1.assume_init()) } } else { None }
    }
    fn new(from: Option<U>) -> Self {
        if let Some(inner) = from { Self(true, MaybeUninit::new(inner)) } else { Self(false, MaybeUninit::uninit()) }
    }
}

fn both<T: Kept>(of: Option<T>) -> (Maybe<T::Raw>, Option<T>) {
    let raw = Maybe::new(of.map(T::to_raw));
    (raw, raw.get().map(T::from_raw))
}

fn main() {
    let (raw, back) = both(Some(513u16));
    println!("{:?} {:?} {:?}", raw.get().map(|r| r.weight()), raw.get().map(|r| r.weight()), back);
    let (raw, back) = both(None::<u16>);
    println!("{} {:?}", raw.get().is_none(), back);
}
