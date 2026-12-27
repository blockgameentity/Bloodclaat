// `Chain<T, U>` is a `Buf` where both parts are, and one of them is a `&[u8]`, as in hyper's `EncodedBuf`: the impl for
// a reference that moves its own start has no translation, so neither has the call that asks for it.
//@ gap: impl Buf for a slice
trait Buf {
    fn remaining(&self) -> usize;
    fn first(&self) -> u8;
    fn advance(&mut self, n: usize);
}

impl Buf for &[u8] {
    fn remaining(&self) -> usize {
        self.len()
    }
    fn first(&self) -> u8 {
        self[0]
    }
    fn advance(&mut self, n: usize) {
        *self = &self[n..];
    }
}

struct Size(u8, usize);

impl Buf for Size {
    fn remaining(&self) -> usize {
        self.1
    }
    fn first(&self) -> u8 {
        self.0
    }
    fn advance(&mut self, n: usize) {
        self.1 -= n;
    }
}

struct Chain<T, U> {
    a: T,
    b: U,
}

impl<T: Buf, U: Buf> Buf for Chain<T, U> {
    fn remaining(&self) -> usize {
        self.a.remaining() + self.b.remaining()
    }
    fn first(&self) -> u8 {
        if self.a.remaining() > 0 { self.a.first() } else { self.b.first() }
    }
    fn advance(&mut self, n: usize) {
        let own = n.min(self.a.remaining());
        self.a.advance(own);
        self.b.advance(n - own);
    }
}

enum Kind<B> {
    Exact(B),
    Chunked(Chain<Chain<Size, B>, &'static [u8]>),
}

struct Encoded<B> {
    kind: Kind<B>,
}

impl<B: Buf> Buf for Encoded<B> {
    fn remaining(&self) -> usize {
        match self.kind {
            Kind::Exact(ref b) => b.remaining(),
            Kind::Chunked(ref b) => b.remaining(),
        }
    }
    fn first(&self) -> u8 {
        match self.kind {
            Kind::Exact(ref b) => b.first(),
            Kind::Chunked(ref b) => b.first(),
        }
    }
    fn advance(&mut self, n: usize) {
        match self.kind {
            Kind::Exact(ref mut b) => b.advance(n),
            Kind::Chunked(ref mut b) => b.advance(n),
        }
    }
}

fn main() {
    let mut e = Encoded { kind: Kind::Chunked(Chain { a: Chain { a: Size(1, 2), b: Size(9, 3) }, b: b"\r\n" }) };
    println!("{} {}", e.remaining(), e.first());
    e.advance(5);
    println!("{} {}", e.remaining(), e.first());
    let plain = Encoded { kind: Kind::Exact(Size(4, 6)) };
    println!("{} {}", plain.remaining(), plain.first());
}
