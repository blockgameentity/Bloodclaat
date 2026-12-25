// A `&mut` of a reader over lent bytes, moved in a struct into a generic function and written back,
// as serde_json's `SeqAccess` of its `Deserializer`: the view is put back last, while the copy that
// carried it is still read for the other fields.
struct SliceRead<'a> {
    slice: &'a [u8],
    index: usize,
}

struct Deserializer<R> {
    read: R,
    scratch: Vec<u8>,
    depth: u8,
}

struct Seq<'a, R: 'a> {
    de: &'a mut Deserializer<R>,
}

impl<'a, R: 'a> Seq<'a, R> {
    fn new(de: &'a mut Deserializer<R>) -> Self {
        Seq { de }
    }
}

trait Take {
    fn take(&mut self) -> u8;
}

impl<'a, 'b> Take for Seq<'a, SliceRead<'b>> {
    fn take(&mut self) -> u8 {
        let b = self.de.read.slice[self.de.read.index];
        self.de.read.index += 1;
        self.de.scratch.push(b);
        self.de.depth -= 1;
        b
    }
}

fn drain<T: Take>(mut from: T) -> u8 {
    from.take() + from.take()
}

impl<'b> Deserializer<SliceRead<'b>> {
    fn next(&mut self) -> u8 {
        drain(Seq::new(self))
    }
}

fn run(bytes: &[u8]) -> u32 {
    let mut de = Deserializer { read: SliceRead { slice: bytes, index: 0 }, scratch: Vec::new(), depth: 9 };
    let a = de.next();
    let b = de.next();
    println!("{a} {b} {} {} {:?}", de.read.index, de.depth, de.scratch);
    de.read.slice.len() as u32
}

fn main() {
    let bytes = vec![3u8, 5, 7, 9];
    println!("{}", run(&bytes));
}
