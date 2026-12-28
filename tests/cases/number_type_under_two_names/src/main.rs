//! A declaration names a number of `typenum` by its alias, `U32`, and a body by what that stands for, `UInt<UInt<..>, B0>`:
//! a type with a copy per argument has one copy for both, as digest's `CtOutWrapper<Sha256VarCore, U32>`.

use generic_array::typenum::{U4, U32, Unsigned};
use generic_array::{ArrayLength, GenericArray};
use std::marker::PhantomData;

trait SizeUser { type Size: Unsigned; }
trait Variable: SizeUser { fn start(n: usize) -> Self; fn feed(&mut self, b: u8); fn all(&self) -> [u8; 32]; }
trait Sized2 { type Size: Unsigned; }

#[derive(Clone)]
struct Var { state: [u8; 32] }
struct Block;
impl Sized2 for Block { type Size = U4; }
impl SizeUser for Var { type Size = <Block as Sized2>::Size; }
impl Variable for Var {
    fn start(n: usize) -> Self { Var { state: [n as u8; 32] } }
    fn feed(&mut self, b: u8) { for (i, s) in self.state.iter_mut().enumerate() { *s = s.wrapping_mul(31).wrapping_add(b ^ i as u8); } }
    fn all(&self) -> [u8; 32] { self.state }
}

#[derive(Clone)]
struct Tail<S: Unsigned> { seen: usize, size: PhantomData<S> }
impl<S: Unsigned> Tail<S> { fn room(&self) -> usize { S::USIZE - self.seen % S::USIZE } }

/// A core cut to `Out` bytes.
#[derive(Clone)]
struct Cut<T: Variable, Out: ArrayLength<u8>> { inner: T, out: PhantomData<Out> }
impl<T: Variable, Out: ArrayLength<u8>> SizeUser for Cut<T, Out> { type Size = <T as SizeUser>::Size; }
impl<T: Variable, Out: ArrayLength<u8>> Default for Cut<T, Out> { fn default() -> Self { Cut { inner: T::start(7), out: PhantomData } } }
impl<T: Variable, Out: ArrayLength<u8>> Cut<T, Out> {
    fn feed(&mut self, data: &[u8], tail: &mut Tail<<Self as SizeUser>::Size>) { for b in data { self.inner.feed(*b); tail.seen += 1; } }
    fn answer(&self) -> GenericArray<u8, Out> { GenericArray::clone_from_slice(&self.inner.all()[..Out::USIZE]) }
}

trait Proxy { type Core: SizeUser + Default; fn compose(core: Self::Core, tail: Tail<<Self::Core as SizeUser>::Size>) -> Self; fn split(self) -> (Self::Core, usize); }
struct Long { core: Cut<Var, U32>, tail: Tail<<Cut<Var, U32> as SizeUser>::Size> }
struct Short { core: Cut<Var, U4>, tail: Tail<<Cut<Var, U4> as SizeUser>::Size> }
impl Proxy for Long {
    type Core = Cut<Var, U32>;
    fn compose(core: Cut<Var, U32>, tail: Tail<<Cut<Var, U32> as SizeUser>::Size>) -> Self { Long { core, tail } }
    fn split(self) -> (Self::Core, usize) { let room = self.tail.room(); (self.core, room) }
}
impl Proxy for Short {
    type Core = Cut<Var, U4>;
    fn compose(core: Cut<Var, U4>, tail: Tail<<Cut<Var, U4> as SizeUser>::Size>) -> Self { Short { core, tail } }
    fn split(self) -> (Self::Core, usize) { let room = self.tail.room(); (self.core, room) }
}
impl Default for Long { fn default() -> Self { Self::compose(Default::default(), Tail { seen: 0, size: PhantomData }) } }
impl Default for Short { fn default() -> Self { Self::compose(Default::default(), Tail { seen: 1, size: PhantomData }) } }

fn main() {
    let mut long = Long::default();
    long.core.feed(b"some data", &mut long.tail);
    let (core, room) = long.split();
    println!("{:?} {room}", core.answer().as_slice());
    let mut short = Short::default();
    short.core.feed(b"other", &mut short.tail);
    let (core, room) = short.split();
    println!("{:?} {room}", core.clone().answer().as_slice());
}
