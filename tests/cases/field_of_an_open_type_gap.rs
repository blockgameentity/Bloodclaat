//@ gap: a field whose type is not translated
// A struct that keeps a buffer sized by the associated type of an associated type, as hmac's `Hmac<D>`.
use std::marker::PhantomData;

trait Size {
    const N: usize;
}
struct Big;
impl Size for Big {
    const N: usize = 4;
}

trait SizeUser {
    type BlockSize: Size;
}
trait Core: SizeUser {
    fn feed(&mut self, block: &[u8]);
    fn end(&mut self, buffer: &mut Buffer<Self::BlockSize>) -> u64;
}
trait Proxy {
    type Core: Core + Default;
}

struct Buffer<S: Size> {
    held: Vec<u8>,
    of: PhantomData<S>,
}
impl<S: Size> Buffer<S> {
    fn new() -> Self { Buffer { held: Vec::new(), of: PhantomData } }
    fn push(&mut self, data: &[u8], mut full: impl FnMut(&[u8])) {
        for x in data {
            self.held.push(*x);
            if self.held.len() == S::N { full(&self.held); self.held.clear(); }
        }
    }
}

#[derive(Default)]
struct SumCore { sum: u64 }
impl SizeUser for SumCore { type BlockSize = Big; }
impl Core for SumCore {
    fn feed(&mut self, block: &[u8]) { for x in block { self.sum = self.sum * 3 + *x as u64; } }
    fn end(&mut self, buffer: &mut Buffer<Big>) -> u64 {
        let rest = std::mem::take(&mut buffer.held);
        self.feed(&rest);
        self.sum
    }
}
struct Sum;
impl Proxy for Sum { type Core = SumCore; }

#[derive(Default)]
struct KeyedCore<D: Proxy> { inner: D::Core, fed: u32 }
impl<D: Proxy> SizeUser for KeyedCore<D> { type BlockSize = <D::Core as SizeUser>::BlockSize; }
impl<D: Proxy> Core for KeyedCore<D> {
    fn feed(&mut self, block: &[u8]) { self.fed += 1; self.inner.feed(block); }
    fn end(&mut self, buffer: &mut Buffer<Self::BlockSize>) -> u64 { self.inner.end(buffer) + self.fed as u64 }
}

struct Keyed<D: Proxy> {
    core: KeyedCore<D>,
    buffer: Buffer<<KeyedCore<D> as SizeUser>::BlockSize>,
}
fn held_by<S: Size>(buffer: &Buffer<S>) -> usize { buffer.held.len() }
trait Finish { fn finish(self) -> u64; }
impl<D: Proxy> Keyed<D> {
    fn new() -> Self { Keyed { core: KeyedCore { inner: Default::default(), fed: 0 }, buffer: Buffer::new() } }
}
impl<D: Proxy> Finish for Keyed<D> {
    fn finish(self) -> u64 { held_by(&self.buffer) as u64 + self.core.fed as u64 }
}

fn main() {
    let k: Keyed<Sum> = Keyed::new();
    println!("{}", k.finish());
}
