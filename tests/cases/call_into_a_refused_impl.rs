// A call, on a known type, of a trait's method whose `impl` for that type is refused is a gap of
// the function that calls, by the trait and the type: Blood would only reject it. Here the second
// `impl` of a trait for a slice. A call the written one answers stays.
//@ gap: rust_main: use of impl From_ for a slice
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

fn main() {
    let all: Vec<u8> = vec![1, 2, 3, 4];
    let part: &[u8] = &all[1..];
    println!("{}", part.from_(&Mark(10)));
}
