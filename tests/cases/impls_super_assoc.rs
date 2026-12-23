//! A supertrait given an associated type of its subtrait, as `Stream: Offset<Self::Checkpoint>`.
trait Offset<Start> {
    fn offset_from(&self, start: &Start) -> usize;
}

trait Stream: Offset<<Self as Stream>::Checkpoint> {
    type Checkpoint;
    type Slice;
    fn checkpoint(&self) -> Self::Checkpoint;
    fn take(&mut self, n: usize) -> Self::Slice;

    fn skip(&mut self, n: usize) -> usize {
        let start = self.checkpoint();
        self.take(n);
        self.offset_from(&start)
    }
}

/// A type of the trait's own name for it.
#[derive(Clone, Copy)]
struct Checkpoint(usize);

struct Bytes {
    at: usize,
}

impl Offset<Checkpoint> for Bytes {
    fn offset_from(&self, start: &Checkpoint) -> usize {
        self.at - start.0
    }
}

impl Stream for Bytes {
    type Checkpoint = Checkpoint;
    type Slice = usize;
    fn checkpoint(&self) -> Checkpoint {
        Checkpoint(self.at)
    }
    fn take(&mut self, n: usize) -> usize {
        self.at += n;
        n
    }
}

fn taken<Input: Stream>(input: &mut Input) -> (Input::Slice, usize) {
    let start = input.checkpoint();
    let slice = input.take(3);
    (slice, input.offset_from(&start))
}

fn main() {
    let mut b = Bytes { at: 0 };
    let (slice, moved) = taken(&mut b);
    println!("{slice} {moved} {}", b.skip(4));
}
