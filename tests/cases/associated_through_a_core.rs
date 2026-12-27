// A struct over a core whose own associated type is that of the core it holds: rand's ReseedingRng, a
// BlockRng<ReseedingCore<R, S>> with `type Results = <R as BlockRngCore>::Results`.
pub trait Core {
    type Item;
    type Results: AsRef<[u32]> + AsMut<[u32]> + Default;
    fn generate(&mut self, results: &mut Self::Results);
}
pub trait Source {
    fn next(&mut self) -> u64;
}

#[derive(Clone, Debug)]
pub struct Four([u32; 4]);
impl Default for Four { fn default() -> Self { Four([0; 4]) } }
impl AsRef<[u32]> for Four { fn as_ref(&self) -> &[u32] { &self.0 } }
impl AsMut<[u32]> for Four { fn as_mut(&mut self) -> &mut [u32] { &mut self.0 } }

#[derive(Clone, Debug)]
pub struct Plain { state: u32 }
impl Core for Plain {
    type Item = u32;
    type Results = Four;
    fn generate(&mut self, results: &mut Four) {
        for x in results.as_mut() { self.state = self.state.wrapping_mul(1664525).wrapping_add(1013904223); *x = self.state; }
    }
}
#[derive(Clone, Debug)]
pub struct Counter(u64);
impl Source for Counter { fn next(&mut self) -> u64 { self.0 += 1; self.0 } }

#[derive(Clone, Debug)]
pub struct Block<R: Core> { results: R::Results, index: usize, pub core: R }
impl<R: Core> Block<R> {
    pub fn new(core: R) -> Block<R> {
        let results = R::Results::default();
        Block { core, index: results.as_ref().len(), results }
    }
}
impl<R: Core<Item = u32>> Block<R> where <R as Core>::Results: AsRef<[u32]> + AsMut<[u32]> {
    pub fn next(&mut self) -> u32 {
        if self.index >= self.results.as_ref().len() { self.core.generate(&mut self.results); self.index = 0; }
        self.index += 1;
        self.results.as_ref()[self.index - 1]
    }
}

#[derive(Clone, Debug)]
struct Again<R, S> { inner: R, from: S, left: i64 }
impl<R: Core, S: Source> Core for Again<R, S> {
    type Item = <R as Core>::Item;
    type Results = <R as Core>::Results;
    fn generate(&mut self, results: &mut Self::Results) {
        if self.left <= 0 { self.left = self.from.next() as i64; }
        self.left -= 1;
        self.inner.generate(results);
    }
}
pub struct Reseeding<R, S>(Block<Again<R, S>>) where R: Core, S: Source;
impl<R: Core, S: Source> Reseeding<R, S> {
    pub fn new(inner: R, from: S) -> Self { Reseeding(Block::new(Again { inner, from, left: 0 })) }
}
impl<R: Core<Item = u32>, S: Source> Reseeding<R, S> where <R as Core>::Results: AsRef<[u32]> + AsMut<[u32]> {
    pub fn next(&mut self) -> u32 { self.0.next() }
}

pub fn run() -> String {
    let mut a = Reseeding::new(Plain { state: 7 }, Counter(1));
    let mut out = String::new();
    for _ in 0..10 { out += &format!("{} ", a.next()); }
    let mut b = Block::new(Plain { state: 7 });
    format!("{out}{} {}", b.next(), (a.0).core.left)
}
