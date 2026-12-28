//@ gap: as_bytes: address of a list's elements
//! Methods that are not translated and stay in their impl: the bytes that one answers are lent, and a `Default` answers a
//! struct with lent bytes, as in blake2 and zerovec. Neither may say whose they are, which only a function of its own does.

use std::marker::PhantomData;

trait AsBytes {
    fn as_bytes(&self) -> &[u8];
}

#[derive(Clone, Copy)]
struct Pair(u16, u16);

impl<T: Copy> AsBytes for [T] {
    fn as_bytes(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.as_ptr() as *const u8, std::mem::size_of_val(self)) }
    }
}

impl AsBytes for str {
    fn as_bytes(&self) -> &[u8] {
        str::as_bytes(self)
    }
}

struct Parts<'a, T, F> {
    count: u32,
    bytes: &'a [u8],
    marker: PhantomData<(&'a T, F)>,
}

impl<T, F> Default for Parts<'_, T, F> {
    fn default() -> Self {
        println!("made");
        Parts { count: 0, bytes: &[], marker: PhantomData }
    }
}

fn length<T: AsBytes + ?Sized>(x: &T) -> usize {
    x.as_bytes().len()
}

fn main() {
    println!("{}", length("four"));
    let parts: Parts<u8, u16> = Parts::default();
    println!("{} {:?}", parts.count, parts.bytes);
    if std::env::args().count() > 5 {
        println!("{}", length(&[Pair(1, 2), Pair(3, 4)][..]));
    }
}
