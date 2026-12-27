// A trait of the program for a generic holder, asked of one that holds a boxed dyn, as hyper's Upgraded with its Rewind<Box<dyn Io + Send>>.
pub trait Take { fn take(&mut self, out: &mut Vec<u8>) -> usize; }
pub trait Give { fn give(&mut self, from: &[u8]) -> usize; }
pub trait Io: Take + Give { fn kind(&self) -> u64; }
impl<T: Take + ?Sized> Take for Box<T> { fn take(&mut self, out: &mut Vec<u8>) -> usize { (**self).take(out) } }
impl<T: Give + ?Sized> Give for Box<T> { fn give(&mut self, from: &[u8]) -> usize { (**self).give(from) } }

pub struct Pipe { held: Vec<u8> }
impl Take for Pipe { fn take(&mut self, out: &mut Vec<u8>) -> usize { if self.held.len() > 90 { eprintln!("long"); } let n = self.held.len(); out.append(&mut self.held); n } }
impl Give for Pipe { fn give(&mut self, from: &[u8]) -> usize { self.held.extend_from_slice(from); from.len() } }
impl Io for Pipe { fn kind(&self) -> u64 { 7 } }

pub struct Rewind<T> { pre: Option<Vec<u8>>, inner: T }
impl<T> Rewind<T> { pub fn new(inner: T, pre: Vec<u8>) -> Self { Rewind { pre: Some(pre), inner } } }
impl<T: Take> Take for Rewind<T> {
    fn take(&mut self, out: &mut Vec<u8>) -> usize {
        if let Some(p) = self.pre.take() { out.extend_from_slice(&p); return p.len(); }
        self.inner.take(out)
    }
}
impl<T: Give> Give for Rewind<T> { fn give(&mut self, from: &[u8]) -> usize { self.inner.give(from) } }

pub struct Upgraded { io: Rewind<Box<dyn Io + Send>> }
impl Take for Upgraded { fn take(&mut self, out: &mut Vec<u8>) -> usize { self.io.take(out) } }
impl Give for Upgraded { fn give(&mut self, from: &[u8]) -> usize { self.io.give(from) } }

pub fn run() -> String {
    let mut up = Upgraded { io: Rewind::new(Box::new(Pipe { held: vec![1] }), vec![9, 8]) };
    let mut out = Vec::new();
    let a = (up.take(&mut out), up.give(&[4, 5]), up.take(&mut out), up.take(&mut out));
    format!("{a:?} {out:?} {}", up.io.inner.kind())
}
