//@ gap: boxed_Chunk: function_kept_behind_a_dyn_gap::MapErr as dyn
//@ gap: impl Body: closure type parameter
// A wrapper that keeps a function given by its path, twice around a body, boxed as a `dyn` of its trait.
trait Body {
    type Error;
    fn hint(&self) -> u32;
    fn poll(&mut self) -> Result<u32, Self::Error>;
}
#[derive(Debug)]
struct Small(u8);
#[derive(Debug)]
struct Big(String);
impl From<Small> for Big {
    fn from(s: Small) -> Big {
        Big(format!("big {}", s.0))
    }
}
struct Chunk {
    left: u32,
}
impl Body for Chunk {
    type Error = Small;
    fn hint(&self) -> u32 {
        self.left
    }
    fn poll(&mut self) -> Result<u32, Small> {
        if self.left == 0 {
            return Err(Small(7));
        }
        self.left -= 1;
        Ok(self.left)
    }
}
struct MapErr<B, F> {
    inner: B,
    f: F,
}
impl<B: Body, F: FnMut(B::Error) -> E, E> Body for MapErr<B, F> {
    type Error = E;
    fn hint(&self) -> u32 {
        self.inner.hint()
    }
    fn poll(&mut self) -> Result<u32, E> {
        match self.inner.poll() {
            Ok(n) => Ok(n),
            Err(e) => Err((self.f)(e)),
        }
    }
}
type Boxed = Box<dyn Body<Error = Big>>;
fn boxed<B>(b: B) -> Boxed
where
    B: Body + 'static,
    B::Error: Into<Big>,
{
    Box::new(MapErr {
        inner: b,
        f: Into::into,
    })
}
fn main() {
    let mut c = Chunk { left: 1 };
    println!("{} {:?} {:?}", c.hint(), c.poll(), c.poll());
    if std::env::args().count() > 5 {
        let mut b = boxed(Chunk { left: 1 });
        println!("{} {:?}", b.hint(), b.poll());
    }
}
