// A part, deep in an Option that a struct holds, lent to change, as the socket under a codec.
struct Framed<T> {
    inner: T,
    read: usize,
}

struct Codec<T, B> {
    inner: Framed<Framed<T>>,
    buf: B,
}

struct Preface<T, B> {
    codec: Option<Codec<T, B>>,
    pos: usize,
}

impl<T, B> Codec<T, B> {
    fn get_mut(&mut self) -> &mut T {
        self.inner.get_mut().get_mut()
    }
}

impl<T> Framed<T> {
    fn get_mut(&mut self) -> &mut T {
        &mut self.inner
    }
}

impl<T, B> Preface<T, B> {
    fn inner_mut(&mut self) -> &mut T {
        self.codec.as_mut().unwrap().get_mut()
    }
}

impl<B> Preface<Vec<u8>, B> {
    fn step(&mut self) -> usize {
        self.inner_mut().push(7);
        self.pos += self.inner_mut().len();
        self.pos
    }
}

fn main() {
    let framed = Framed { inner: Framed { inner: vec![1u8], read: 0 }, read: 0 };
    let mut p = Preface { codec: Some(Codec { inner: framed, buf: "b" }), pos: 0 };
    println!("{} {}", p.step(), p.step());
    p.inner_mut().clear();
    let c = p.codec.unwrap();
    println!("{:?} {} {} {}", c.inner.inner.inner, c.inner.read, c.inner.inner.read, c.buf);
}
