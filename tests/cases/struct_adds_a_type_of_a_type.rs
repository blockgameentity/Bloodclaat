// A trait whose method takes a struct that needs an associated type of an associated type of `Self`, declared by a
// supertrait of its bound, as digest's cores take block-buffer's `BlockBuffer<Self::BlockSize, Self::BufferKind>`.
use std::fmt::Debug;

trait Sealed {
    type Pos: Default + Clone + Debug;
    fn at(pos: &Self::Pos) -> usize;
    fn set(pos: &mut Self::Pos, to: usize);
}

trait Kind: Sealed {}

#[derive(Clone, Debug)]
struct Eager;
#[derive(Clone, Debug)]
struct Lazy;

impl Sealed for Eager {
    type Pos = ();
    fn at(_: &()) -> usize {
        0
    }
    fn set(_: &mut (), _: usize) {}
}

impl Sealed for Lazy {
    type Pos = u8;
    fn at(pos: &u8) -> usize {
        *pos as usize
    }
    fn set(pos: &mut u8, to: usize) {
        *pos = to as u8;
    }
}

impl Kind for Eager {}
impl Kind for Lazy {}

struct Buffer<K: Kind> {
    bytes: Vec<u8>,
    pos: K::Pos,
}

impl<K: Kind> Buffer<K> {
    fn new() -> Self {
        Buffer { bytes: Vec::new(), pos: Default::default() }
    }
    fn push(&mut self, byte: u8) {
        self.bytes.push(byte);
        K::set(&mut self.pos, self.bytes.len());
    }
}

trait KindUser {
    type BufferKind: Kind;
}

trait Core: KindUser {
    fn finish(&mut self, buffer: &mut Buffer<Self::BufferKind>, out: &mut Vec<usize>);
}

struct Sum(usize);
struct Count(usize);

impl KindUser for Sum {
    type BufferKind = Eager;
}
impl KindUser for Count {
    type BufferKind = Lazy;
}

impl Core for Sum {
    fn finish(&mut self, buffer: &mut Buffer<Eager>, out: &mut Vec<usize>) {
        for b in &buffer.bytes {
            self.0 += *b as usize;
        }
        buffer.push(0x80);
        out.push(self.0 + Eager::at(&buffer.pos));
    }
}

impl Core for Count {
    fn finish(&mut self, buffer: &mut Buffer<Lazy>, out: &mut Vec<usize>) {
        self.0 += buffer.bytes.len();
        buffer.push(0x80);
        out.push(self.0 * 100 + Lazy::at(&buffer.pos));
    }
}

fn run<C: Core>(mut core: C, data: &[u8]) -> Vec<usize> {
    let mut buffer = Buffer::<C::BufferKind>::new();
    for b in data {
        buffer.push(*b);
    }
    let mut out = Vec::new();
    core.finish(&mut buffer, &mut out);
    core.finish(&mut buffer, &mut out);
    out
}

fn main() {
    println!("{:?} {:?}", run(Sum(1), &[1, 2, 3]), run(Count(0), &[9, 9]));
}
