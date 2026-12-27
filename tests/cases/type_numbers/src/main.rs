// A number of typenum's written as a type, in a marker, an associated type and a tuple.
use std::marker::PhantomData;
use typenum::{U28, U32, Unsigned};

struct Tagged<N> {
    size: PhantomData<N>,
    value: u32,
}

trait Sized_ {
    type Len;
    fn len(&self) -> u32;
}

struct Short;

impl Sized_ for Short {
    type Len = U28;
    fn len(&self) -> u32 {
        U28::USIZE as u32
    }
}

fn long(value: u32) -> Tagged<U32> {
    Tagged { size: PhantomData, value }
}

fn read(t: &Tagged<U32>) -> u32 {
    t.value + U32::to_usize() as u32
}

/// A trait that says nothing, by its blanket.
trait Size: Unsigned {}
impl<T: Unsigned> Size for T {}

struct Wiped<N: Size, T: Clone> {
    kept: Vec<T>,
    size: PhantomData<N>,
}

impl<N: Size, T: Clone> Drop for Wiped<N, T> {
    fn drop(&mut self) {
        println!("wiped {}", self.kept.len());
        self.kept.clear();
    }
}

fn wiped(n: u8) -> Wiped<U32, u8> {
    Wiped { kept: vec![n; n as usize], size: PhantomData }
}

fn main() {
    let w = wiped(3);
    println!("{}", w.kept.len());
    drop(w);
    let t = long(1);
    let both: (PhantomData<U28>, u32) = (PhantomData, Short.len());
    println!("{} {}", read(&t), both.1);
}
