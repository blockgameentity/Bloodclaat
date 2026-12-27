//! `impl` blocks for a type given an alias, a type of a length made of its array by value and by reference, and a
//! block whose parameter has one trait twice, which is written for each type alone.
use std::fmt::Debug;
use std::marker::PhantomData;

mod sys {
    #[repr(C)]
    pub struct key_st {
        pub id: i32,
        pub bits: i32,
    }
    pub type KEY = key_st;
}
use sys::KEY;

struct Lent<'a, T> {
    ptr: *const T,
    of: PhantomData<&'a T>,
}

impl Lent<'_, KEY> {
    fn id(&self) -> i32 {
        unsafe { (*self.ptr).id }
    }
    fn bytes(&self) -> i32 {
        (unsafe { (*self.ptr).bits } + 7) / 8 + self.id()
    }
}

struct Fixed<const L: usize>([u8; L]);

impl<const L: usize> From<&[u8; L]> for Fixed<L> {
    fn from(bytes: &[u8; L]) -> Self {
        Fixed(bytes.to_owned())
    }
}

impl<const L: usize> From<[u8; L]> for Fixed<L> {
    fn from(bytes: [u8; L]) -> Self {
        Fixed(bytes)
    }
}

struct Nonce(Fixed<12>);

impl Nonce {
    fn of(value: [u8; 12]) -> Self {
        Self(Fixed::<12>::from(value))
    }
    fn lent(value: &[u8; 12]) -> Self {
        Self(Fixed::from(value))
    }
}

trait Below<N> {
    fn below(&self, n: &N) -> bool;
}
impl Below<u8> for u16 {
    fn below(&self, n: &u8) -> bool {
        *self < *n as u16
    }
}
impl Below<u32> for u16 {
    fn below(&self, n: &u32) -> bool {
        (*self as u32) < *n
    }
}

trait Kind {
    type Pos: Default + Copy + Debug;
}
struct Eager;
impl Kind for Eager {
    type Pos = u8;
}

trait KindUser {
    type Kind: Kind;
}

struct Buf<K: Kind> {
    pos: K::Pos,
    data: Vec<u64>,
}

trait Finish: KindUser {
    fn finish(&mut self, buf: &mut Buf<Self::Kind>, out: &mut Vec<u64>);
}

trait Core: KindUser {
    fn sum(&self) -> u64;
}
struct Adds(u64);
impl KindUser for Adds {
    type Kind = Eager;
}
impl Core for Adds {
    fn sum(&self) -> u64 {
        self.0
    }
}

struct Out<T, S> {
    inner: T,
    size: S,
}

impl<T: Core, S: Below<u8> + Below<u32> + Debug> KindUser for Out<T, S> {
    type Kind = T::Kind;
}

impl<T: Core, S: Below<u8> + Below<u32> + Debug> Finish for Out<T, S> {
    fn finish(&mut self, buf: &mut Buf<Self::Kind>, out: &mut Vec<u64>) {
        out.append(&mut buf.data);
        buf.pos = Default::default();
        let small = self.size.below(&9u8) as u64 + 2 * self.size.below(&70000u32) as u64;
        out.push(self.inner.sum() + small);
    }
}

struct Hash {
    core: Out<Adds, u16>,
    buf: Buf<Eager>,
}

impl Hash {
    fn end(&mut self) -> Vec<u64> {
        let mut out = vec![];
        Finish::finish(&mut self.core, &mut self.buf, &mut out);
        out.push(self.buf.pos as u64);
        out
    }
}

fn main() {
    let key = KEY { id: 6, bits: 255 };
    let ptr = Box::into_raw(Box::new(key));
    let lent: Lent<KEY> = Lent { ptr, of: PhantomData };
    println!("{}", lent.bytes());
    unsafe { drop(Box::from_raw(ptr)) };
    println!("{} {}", Nonce::of([3; 12]).0 .0[11], Nonce::lent(&[4; 12]).0 .0.len());
    let mut hash = Hash { core: Out { inner: Adds(40), size: 300 }, buf: Buf { pos: 7, data: vec![5] } };
    println!("{:?}", hash.end());
}
