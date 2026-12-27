//@ gap: a struct that holds a `&mut` kept where it is not handed back
// A struct with a `&mut` to one field and a view of another, whose method is called where it is made: image-webp's
// `self.fast().read_bool(..)`. Blood would lend the method what a call answers, so each such call is a gap too.
struct Fast<'a> {
    chunks: &'a [u8],
    at: usize,
    saved: &'a mut usize,
}

impl Fast<'_> {
    fn read(mut self) -> Option<u8> {
        let found = self.chunks.get(self.at).copied();
        self.at += 1;
        self.commit(found)
    }
    fn commit(self, found: Option<u8>) -> Option<u8> {
        if self.at <= self.chunks.len() {
            *self.saved = self.at;
        }
        found
    }
}

struct Decoder {
    chunks: Vec<u8>,
    at: usize,
}

impl Decoder {
    fn fast(&mut self) -> Fast<'_> {
        Fast { chunks: &self.chunks, at: self.at, saved: &mut self.at }
    }
    fn read(&mut self) -> u8 {
        if let Some(b) = self.fast().read() {
            return b;
        }
        255
    }
}

pub fn run() -> String {
    let mut d = Decoder { chunks: vec![4, 5], at: 0 };
    format!("{} {} {} {}\n", d.read(), d.read(), d.read(), d.at)
}
