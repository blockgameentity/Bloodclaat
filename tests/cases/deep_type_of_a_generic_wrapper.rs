// A trait's methods name a type two steps down, and the impl binds the first step to a generic wrapper, whose own block hands
// on what its argument has: as sha2's `Sha256` with `Core = CtOutWrapper<Sha256VarCore, U32>` in digest's `CoreProxy`.
use std::marker::PhantomData;
trait Kind { type Pos: Default + Copy + Into<u32>; const EAGER: bool; }
#[derive(Clone, Copy)]
struct Eager;
impl Kind for Eager { type Pos = u8; const EAGER: bool = true; }
trait Block { type Buffer: Kind; fn mix(&mut self, b: u8); fn told(&self) -> u32; }
#[derive(Default)]
struct Sum { state: u32 }
impl Block for Sum { type Buffer = Eager; fn mix(&mut self, b: u8) { self.state = self.state * 31 + b as u32; } fn told(&self) -> u32 { self.state } }
#[derive(Default)]
struct Cut<T> { inner: T, bits: u32 }
impl<T: Block> Block for Cut<T> { type Buffer = T::Buffer; fn mix(&mut self, b: u8) { self.inner.mix(b) } fn told(&self) -> u32 { self.inner.told() & ((1 << self.bits) - 1) } }
struct Held<K: Kind> { pos: K::Pos, kind: PhantomData<K> }
trait Proxy { type Core: Block; fn compose(core: Self::Core, buffer: Held<<Self::Core as Block>::Buffer>) -> Self; fn decompose(self) -> (Self::Core, Held<<Self::Core as Block>::Buffer>); }
struct Hash { core: Cut<Sum>, buffer: Held<Eager> }
impl Proxy for Hash {
    type Core = Cut<Sum>;
    fn compose(core: Cut<Sum>, buffer: Held<Eager>) -> Self { Hash { core, buffer } }
    fn decompose(self) -> (Cut<Sum>, Held<Eager>) { (self.core, self.buffer) }
}

fn main() {
    let mut hash = Hash::compose(Cut { inner: Sum::default(), bits: 12 }, Held { pos: 3, kind: PhantomData });
    for b in b"abcd" { hash.core.mix(*b); }
    let (core, buffer) = hash.decompose();
    let at: u32 = buffer.pos.into();
    println!("{} {}", core.told(), at);
}
