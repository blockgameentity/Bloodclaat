//@ gap: associated type D_Core_Block
//! A buffer whose size is the associated type of an associated type, said by the impl for another generic struct, as
//! hmac's `Buffer<HmacCore<D>>`: `<HmacCore<D> as BlockSizeUser>::BlockSize` is `<<D as EagerHash>::Core as BlockSizeUser>::BlockSize`.
use std::marker::PhantomData;

trait Size {
    const N: usize;
}

#[derive(Clone)]
struct Eight;

impl Size for Eight {
    const N: usize = 8;
}

trait SizeUser {
    type Block: Size;
}

trait Eager: Clone {
    type Core: SizeUser + Clone + Default + Take;
}

trait Take {
    fn take(&mut self, data: &[u8]);
    fn sum(&self) -> u32;
}

#[derive(Clone, Default)]
struct SumCore {
    sum: u32,
}

impl SizeUser for SumCore {
    type Block = Eight;
}

impl Take for SumCore {
    fn take(&mut self, data: &[u8]) {
        for d in data {
            self.sum = self.sum * 3 + *d as u32;
        }
    }
    fn sum(&self) -> u32 {
        self.sum
    }
}

#[derive(Clone)]
struct Sum;

impl Eager for Sum {
    type Core = SumCore;
}

struct Buffer<B: Size> {
    held: Vec<u8>,
    size: PhantomData<B>,
}

trait Finish: SizeUser {
    fn finish(&mut self, buffer: &mut Buffer<Self::Block>) -> u32
    where
        Self: Sized;
}

struct MacCore<D: Eager> {
    inner: D::Core,
    outer: D::Core,
}

impl<D: Eager> SizeUser for MacCore<D> {
    type Block = <<D as Eager>::Core as SizeUser>::Block;
}

impl<D: Eager> Finish for MacCore<D> {
    fn finish(&mut self, buffer: &mut Buffer<Self::Block>) -> u32 {
        self.inner.take(&buffer.held);
        buffer.held.clear();
        self.outer.take(&self.inner.sum().to_le_bytes());
        self.outer.sum() + <Self::Block as Size>::N as u32
    }
}

type BufferOf<S> = Buffer<<S as SizeUser>::Block>;

struct Mac<D: Eager> {
    core: MacCore<D>,
    buffer: BufferOf<MacCore<D>>,
}

impl<D: Eager> Mac<D> {
    fn new(key: u8) -> Self {
        let mut inner = D::Core::default();
        inner.take(&[key]);
        Mac { core: MacCore { inner, outer: D::Core::default() }, buffer: Buffer { held: vec![], size: PhantomData } }
    }
    fn update(&mut self, data: &[u8]) {
        self.buffer.held.extend_from_slice(data);
    }
}

trait Output {
    fn output(self) -> u32;
}

impl<D: Eager> Output for Mac<D> {
    fn output(mut self) -> u32 {
        let Self { core, buffer } = &mut self;
        core.finish(buffer)
    }
}

fn main() {
    let mut mac = Mac::<Sum>::new(7);
    mac.update(b"some");
    mac.update(b" data");
    println!("{}", mac.output());
}
