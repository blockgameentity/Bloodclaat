// A `&mut self` method of a trait on a struct that holds a slice, as serde_json's readers: every write
// through it has to arrive where the caller reads it next.

trait Read {
    fn next(&mut self) -> Option<u8>;
    fn position(&self) -> usize;
    fn skip_two(&mut self) -> usize {
        self.next();
        self.next();
        self.position()
    }
}

struct Bytes<'a> {
    slice: &'a [u8],
    index: usize,
}

impl<'a> Read for Bytes<'a> {
    fn next(&mut self) -> Option<u8> {
        if self.index == self.slice.len() {
            return None;
        }
        self.index += 1;
        Some(self.slice[self.index - 1])
    }

    fn position(&self) -> usize {
        self.index
    }
}

struct Outer<'a> {
    read: Bytes<'a>,
    seen: u32,
}

fn take(outer: &mut Outer) {
    if let Some(b) = outer.read.next() {
        outer.seen += b as u32;
    }
}

fn inner(read: &mut Bytes) -> Option<u8> {
    read.next()
}

fn through(read: &mut Bytes) -> Option<u8> {
    inner(read)
}

fn any<R: Read>(read: &mut R) -> Option<u8> {
    read.next()
}

fn main() {
    let data = vec![3u8, 5, 7, 11, 13, 17, 19, 23, 29, 31];
    let mut local = Bytes { slice: &data, index: 0 };
    println!("{:?} {}", local.next(), local.index);
    println!("{:?} {}", through(&mut local), local.index);
    println!("{:?} {}", any(&mut local), local.position());
    println!("{} {}", local.skip_two(), local.index);
    let mut outer = Outer { read: Bytes { slice: &data, index: 0 }, seen: 0 };
    take(&mut outer);
    println!("{:?} {} {}", outer.read.next(), outer.read.index, outer.seen);
    take(&mut outer);
    println!("{} {}", outer.read.position(), outer.seen);
    let nested = &mut outer;
    println!("{:?} {}", nested.read.next(), nested.read.index);
}
