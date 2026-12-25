// A struct that keeps a `&mut` of a reader over lent bytes, as serde_json's `MapKey` of its
// `Deserializer`: what it changed comes back to the owner, and the bytes are not copied.
struct SliceRead<'a> {
    slice: &'a [u8],
    index: usize,
}

struct Deserializer<R> {
    read: R,
    scratch: Vec<u8>,
}

struct Key<'a, R: 'a> {
    de: &'a mut Deserializer<R>,
}

impl<'a, 'b> Key<'a, SliceRead<'b>> {
    fn take(&mut self) -> u8 {
        let b = self.de.read.slice[self.de.read.index];
        self.de.read.index += 1;
        self.de.scratch.push(b);
        b
    }
}

fn next(de: &mut Deserializer<SliceRead>) -> u8 {
    let mut key = Key { de: &mut *de };
    key.take()
}

fn run(bytes: &[u8]) -> u32 {
    let mut de = Deserializer { read: SliceRead { slice: bytes, index: 0 }, scratch: Vec::new() };
    let a = next(&mut de);
    let b = next(&mut de);
    println!("{a} {b} {} {:?}", de.read.index, de.scratch);
    de.read.slice.len() as u32
}

fn main() {
    let bytes = vec![3u8, 5, 7];
    println!("{}", run(&bytes));
}
