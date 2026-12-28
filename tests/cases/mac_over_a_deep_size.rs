// A struct keeps a buffer whose size is said by its core, whose own block takes it from the core of its parameter, as hmac's
// `Hmac<D>` has `Buffer<HmacCore<D>>`, and hands both to a method of a trait.
use std::marker::PhantomData;
trait Num { const N: usize; }
#[derive(Clone, Default)]
struct U4;
impl Num for U4 { const N: usize = 4; }
#[derive(Clone, Default)]
struct U8;
impl Num for U8 { const N: usize = 8; }
#[derive(Clone)]
struct Buf<S: Num> { held: Vec<u8>, size: PhantomData<S> }
impl<S: Num> Default for Buf<S> { fn default() -> Self { Buf { held: Vec::new(), size: PhantomData } } }
impl<S: Num> Buf<S> { fn room(&self) -> usize { S::N - self.held.len() % S::N } }
trait SizeUser { type Size: Num; }
trait Finish: SizeUser { fn step(&mut self, b: u8); fn finish(&mut self, buffer: &mut Buf<Self::Size>, out: &mut Vec<u8>); }
#[derive(Clone, Default)]
struct Sum { state: u8 }
impl SizeUser for Sum { type Size = U4; }
impl Finish for Sum {
    fn step(&mut self, b: u8) { self.state = self.state.wrapping_mul(31).wrapping_add(b); }
    fn finish(&mut self, buffer: &mut Buf<U4>, out: &mut Vec<u8>) { for i in 0..buffer.room() { self.step(i as u8); } for b in buffer.held.drain(..) { self.step(b); } out.push(self.state); }
}
#[derive(Clone, Default)]
struct Xor { state: u8 }
impl SizeUser for Xor { type Size = U8; }
impl Finish for Xor {
    fn step(&mut self, b: u8) { self.state ^= b; }
    fn finish(&mut self, buffer: &mut Buf<U8>, out: &mut Vec<u8>) { out.push(self.state); out.push(buffer.room() as u8); buffer.held.clear(); }
}
trait Eager { type Core: Finish + Default + Clone; }
struct Sha;
impl Eager for Sha { type Core = Sum; }
struct Md;
impl Eager for Md { type Core = Xor; }
struct MacCore<D: Eager> { digest: D::Core, outer: D::Core }
impl<D: Eager> SizeUser for MacCore<D> { type Size = <<D as Eager>::Core as SizeUser>::Size; }
impl<D: Eager> Finish for MacCore<D> {
    fn step(&mut self, b: u8) { self.digest.step(b) }
    fn finish(&mut self, buffer: &mut Buf<Self::Size>, out: &mut Vec<u8>) {
        let mut inner = Vec::new();
        self.digest.finish(buffer, &mut inner);
        for b in inner { self.outer.step(b); }
        self.outer.finish(buffer, out);
    }
}
struct Mac<D: Eager> { core: MacCore<D>, buffer: Buf<<MacCore<D> as SizeUser>::Size> }
trait Fixed { fn feed(&mut self, data: &[u8]); fn done(self, out: &mut Vec<u8>); }
impl<D: Eager> Mac<D> {
    fn new(key: u8) -> Self {
        let mut core = MacCore::<D> { digest: Default::default(), outer: Default::default() };
        core.digest.step(key ^ 0x36);
        core.outer.step(key ^ 0x5c);
        Mac { core, buffer: Default::default() }
    }
}
impl<D: Eager> Fixed for Mac<D> {
    fn feed(&mut self, data: &[u8]) { let Self { core, buffer } = self; for b in data { core.step(*b); buffer.held.push(*b); } }
    fn done(mut self, out: &mut Vec<u8>) { let Self { core, buffer } = &mut self; core.finish(buffer, out); }
}

fn main() {
    let mut out = Vec::new();
    let mut one = Mac::<Sha>::new(7);
    one.feed(b"some data");
    one.done(&mut out);
    let mut two = Mac::<Md>::new(9);
    two.feed(b"other");
    two.done(&mut out);
    println!("{:?}", out);
}
