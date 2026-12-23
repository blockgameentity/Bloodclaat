//! A bound on a trait whose supertrait takes its parameter.
pub trait Sink<T> {
    fn put(&mut self, t: T);
}

pub trait Store<T>: Sink<T> {
    fn count(&self) -> usize;
}

pub struct Bytes(pub Vec<u8>);
impl Sink<u8> for Bytes {
    fn put(&mut self, t: u8) {
        self.0.push(t);
    }
}
impl Store<u8> for Bytes {
    fn count(&self) -> usize {
        self.0.len()
    }
}

fn fill<S: Store<u8>>(s: &mut S) -> usize {
    s.put(3);
    s.put(4);
    s.count()
}

pub fn run() -> String {
    let mut b = Bytes(Vec::new());
    format!("{}", fill(&mut b))
}
