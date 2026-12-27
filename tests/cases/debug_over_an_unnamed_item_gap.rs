//@ gap: Block.fmt_debug: call to core::convert::AsRef::as_ref
// A derived Debug over a struct with a field of an associated type of a parameter's own struct.
use std::fmt::Debug;
trait Core {
    type Item: Copy + Debug;
    type Results: AsRef<[Self::Item]> + Default + Clone + Debug;
    fn fill(&mut self, r: &mut Self::Results);
}
#[derive(Clone, Default, Debug)]
struct Array(Vec<u32>);
impl AsRef<[u32]> for Array {
    fn as_ref(&self) -> &[u32] {
        &self.0
    }
}
#[derive(Clone, Debug)]
struct Counter(u32);
impl Core for Counter {
    type Item = u32;
    type Results = Array;
    fn fill(&mut self, r: &mut Array) {
        self.0 += 1;
        r.0 = vec![self.0; 2];
    }
}
#[derive(Clone)]
struct Block<R: Core> {
    results: R::Results,
    index: usize,
    core: R,
}
impl<R: Core + Debug> Debug for Block<R> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("Block")
            .field("core", &self.core)
            .field("len", &self.results.as_ref().len())
            .field("index", &self.index)
            .finish()
    }
}
#[derive(Clone, Debug)]
struct Again<R, S> {
    inner: R,
    seed: S,
}
impl<R: Core, S: Clone> Core for Again<R, S> {
    type Item = R::Item;
    type Results = R::Results;
    fn fill(&mut self, r: &mut R::Results) {
        self.inner.fill(r)
    }
}
#[derive(Debug)]
struct Reseeding<R, S>(Block<Again<R, S>>)
where
    R: Core,
    S: Clone;
fn main() {
    let mut b = Block {
        results: Array::default(),
        index: 0,
        core: Again {
            inner: Counter(1),
            seed: 5u8,
        },
    };
    let Block { results, core, .. } = &mut b;
    core.fill(results);
    let r = Reseeding(b);
    println!("{:?}", r.0.results);
    if std::env::args().count() > 5 {
        println!("{:?}", r);
    }
}
