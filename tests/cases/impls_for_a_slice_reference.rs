// An `impl` of a trait for `&[T]`, the only one for a slice, is one for `[T]`, and so is the one
// of several whose argument is the slice itself. A generic caller finds both. The other of
// the several stays a gap: Blood has one impl of a trait for a slice.
//@ gap-beside: second implementation of From_
trait Size {
    fn size(&self) -> usize;
}

impl<T> Size for &[T] {
    fn size(&self) -> usize {
        self.len()
    }
}

trait From_<Start = Self> {
    fn from_(&self, start: &Start) -> usize;
}

struct Mark(usize);

impl<T> From_ for &[T] {
    fn from_(&self, start: &Self) -> usize {
        start.len() - self.len()
    }
}

impl<'a, T> From_<Mark> for &'a [T] {
    fn from_(&self, start: &Mark) -> usize {
        self.len() + start.0
    }
}

fn size_of_it<S: Size>(s: S) -> usize {
    s.size()
}

fn main() {
    let all: Vec<u8> = vec![1, 2, 3, 4];
    let whole: &[u8] = &all[..];
    let part: &[u8] = &all[1..];
    println!("{} {} {}", part.size(), size_of_it(part), part.from_(&whole));
}
