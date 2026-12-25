// A trait given to every type that has the parts it is made of, as `digest`'s `Digest`: its
// methods with type parameters of their own are copied for each type they are asked of.
trait Absorb {
    fn absorb(&mut self, data: &[u8]);
    fn done(self) -> u64;
}

#[derive(Default)]
struct Sum(u64);

impl Absorb for Sum {
    fn absorb(&mut self, data: &[u8]) {
        for &b in data {
            self.0 += b as u64;
        }
    }
    fn done(self) -> u64 {
        self.0
    }
}

#[derive(Default)]
struct Product(u64);

impl Absorb for Product {
    fn absorb(&mut self, data: &[u8]) {
        for &b in data {
            self.0 = self.0.wrapping_mul(31).wrapping_add(b as u64);
        }
    }
    fn done(self) -> u64 {
        self.0
    }
}

trait Digest: Sized {
    fn create() -> Self;
    fn feed(&mut self, data: impl AsRef<[u8]>);
    fn finish(self) -> u64;
    fn digest(data: impl AsRef<[u8]>) -> u64;
}

impl<D: Absorb + Default> Digest for D {
    fn create() -> Self {
        D::default()
    }
    fn feed(&mut self, data: impl AsRef<[u8]>) {
        self.absorb(data.as_ref());
    }
    fn finish(self) -> u64 {
        self.done()
    }
    fn digest(data: impl AsRef<[u8]>) -> u64 {
        let mut d = D::default();
        d.absorb(data.as_ref());
        d.done()
    }
}

pub fn run() -> String {
    let mut s = Sum::create();
    s.feed(b"ab");
    s.feed("cd");
    let mut p = <Product as Digest>::create();
    p.feed(vec![1u8, 2, 3]);
    format!("{} {} {} {}", s.finish(), p.finish(), Sum::digest("abc"), Product::digest(b"abc"))
}
