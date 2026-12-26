// A type alias over what two traits bind for its parameter, as digest's `Buffer<S>`, used of `Self`, of a
// parameter and of a type by name.
use std::marker::PhantomData;

pub trait BlockSizeUser {
    type BlockSize: Size;
}

pub trait BufferKindUser: BlockSizeUser {
    type BufferKind: Kind;
}

pub trait Size {
    const USIZE: usize;
}

pub trait Kind {
    fn full(pos: usize, size: usize) -> bool;
}

pub struct Four;
pub struct Eight;
pub struct Eager;
pub struct Lazy;

impl Size for Four {
    const USIZE: usize = 4;
}
impl Size for Eight {
    const USIZE: usize = 8;
}
impl Kind for Eager {
    fn full(pos: usize, size: usize) -> bool {
        pos >= size
    }
}
impl Kind for Lazy {
    fn full(pos: usize, size: usize) -> bool {
        pos > size
    }
}

#[derive(Clone)]
pub struct BlockBuffer<S: Size, K: Kind> {
    data: Vec<u8>,
    size: PhantomData<S>,
    kind: PhantomData<K>,
}

impl<S: Size, K: Kind> BlockBuffer<S, K> {
    pub fn new() -> Self {
        BlockBuffer { data: Vec::new(), size: PhantomData, kind: PhantomData }
    }

    pub fn push(&mut self, input: &[u8], mut done: impl FnMut(&[u8])) {
        for b in input {
            if K::full(self.data.len(), S::USIZE) {
                done(&self.data);
                self.data.clear();
            }
            self.data.push(*b);
        }
    }

    pub fn pos(&self) -> usize {
        self.data.len()
    }
}

pub type Buffer<S> = BlockBuffer<<S as BlockSizeUser>::BlockSize, <S as BufferKindUser>::BufferKind>;

pub trait UpdateCore: BlockSizeUser {
    fn block(&mut self, block: &[u8]);
}

pub trait FixedOutputCore: UpdateCore + BufferKindUser {
    fn finalize_core(&mut self, buffer: &mut Buffer<Self>, out: &mut Vec<u8>)
    where
        Self: Sized;
}

#[derive(Clone, Default)]
pub struct Sum(u8);

#[derive(Clone, Default)]
pub struct Xor(u8);

impl BlockSizeUser for Sum {
    type BlockSize = Four;
}
impl BufferKindUser for Sum {
    type BufferKind = Eager;
}
impl UpdateCore for Sum {
    fn block(&mut self, block: &[u8]) {
        for b in block {
            self.0 = self.0.wrapping_mul(3).wrapping_add(*b);
        }
    }
}
impl FixedOutputCore for Sum {
    fn finalize_core(&mut self, buffer: &mut Buffer<Self>, out: &mut Vec<u8>) {
        out.push(buffer.pos() as u8);
        out.push(self.0);
    }
}

impl BlockSizeUser for Xor {
    type BlockSize = Eight;
}
impl BufferKindUser for Xor {
    type BufferKind = Lazy;
}
impl UpdateCore for Xor {
    fn block(&mut self, block: &[u8]) {
        for b in block {
            self.0 ^= *b;
        }
    }
}
impl FixedOutputCore for Xor {
    fn finalize_core(&mut self, buffer: &mut Buffer<Self>, out: &mut Vec<u8>) {
        out.push(self.0);
        out.push(buffer.pos() as u8);
    }
}

pub struct Wrapper<T: BufferKindUser> {
    core: T,
    buffer: Buffer<T>,
}

impl<T: FixedOutputCore + Default> Wrapper<T> {
    fn new() -> Self {
        Wrapper { core: T::default(), buffer: Buffer::<T>::new() }
    }

    fn update(&mut self, input: &[u8]) {
        let Self { core, buffer } = self;
        buffer.push(input, |block| core.block(block));
    }

    fn finish(mut self) -> Vec<u8> {
        let mut out = Vec::new();
        let Self { core, buffer } = &mut self;
        core.finalize_core(buffer, &mut out);
        out
    }
}

fn left(buffer: &Buffer<Sum>) -> usize {
    4 - buffer.pos()
}

pub fn run() -> String {
    let mut a = Wrapper::<Sum>::new();
    a.update(b"hello world");
    let rest = left(&a.buffer);
    let mut b = Wrapper::<Xor>::new();
    b.update(b"hello world");
    b.update(b"12345");
    format!("{rest} {:?} {:?}\n", a.finish(), b.finish())
}
