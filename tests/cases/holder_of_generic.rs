// A constructor of a struct that keeps a `&mut` of a generic struct, as serde_json's
// `SeqAccess::new(&mut Deserializer<R>)`.

trait Read {
    fn next(&mut self) -> Option<u64>;
}

struct Numbers {
    left: Vec<u64>,
}

impl Read for Numbers {
    fn next(&mut self) -> Option<u64> {
        self.left.pop()
    }
}

struct Deserializer<R> {
    read: R,
    scratch: Vec<u8>,
    taken: u64,
}

struct SeqAccess<'a, R> {
    de: &'a mut Deserializer<R>,
    first: bool,
}

impl<'a, R: Read> SeqAccess<'a, R> {
    fn new(de: &'a mut Deserializer<R>) -> SeqAccess<'a, R> {
        SeqAccess { de, first: true }
    }

    fn element(&mut self) -> Option<u64> {
        let n = self.de.read.next()?;
        self.de.taken += 1;
        self.de.scratch.push(n as u8);
        self.first = false;
        Some(n)
    }
}

fn drain<R: Read>(de: &mut Deserializer<R>) -> u64 {
    let mut access = SeqAccess::new(de);
    let mut sum = 0;
    while let Some(n) = access.element() {
        sum = sum * 10 + n;
    }
    println!("{}", access.first);
    sum
}

fn main() {
    let mut de = Deserializer { read: Numbers { left: vec![3, 1, 4] }, scratch: Vec::new(), taken: 0 };
    println!("{}", drain(&mut de));
    println!("{} {:?}", de.taken, de.scratch);
}
