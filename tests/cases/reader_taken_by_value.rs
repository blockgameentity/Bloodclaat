// A reader over lent bytes taken by value and read through a struct that keeps it, as serde_json's
// `from_trait` takes `StrRead` for `from_str`.
struct SliceRead<'a> {
    slice: &'a [u8],
    index: usize,
}

struct StrRead<'a> {
    delegate: SliceRead<'a>,
}

trait Read {
    fn next(&mut self) -> Option<u8>;
}

impl<'a> Read for SliceRead<'a> {
    fn next(&mut self) -> Option<u8> {
        if self.index == self.slice.len() {
            return None;
        }
        let b = self.slice[self.index];
        self.index += 1;
        Some(b)
    }
}

impl<'a> Read for StrRead<'a> {
    fn next(&mut self) -> Option<u8> {
        self.delegate.next()
    }
}

impl<'a> StrRead<'a> {
    fn new(s: &'a str) -> Self {
        StrRead { delegate: SliceRead { slice: s.as_bytes(), index: 0 } }
    }
}

struct Deserializer<R> {
    read: R,
    scratch: Vec<u8>,
}

trait Parse: Sized {
    fn parse<R: Read>(de: &mut Deserializer<R>) -> Self;
}

impl Parse for u32 {
    fn parse<R: Read>(de: &mut Deserializer<R>) -> u32 {
        let mut sum = 0;
        while let Some(b) = de.read.next() {
            de.scratch.push(b);
            sum += b as u32;
        }
        sum
    }
}

fn from_trait<R: Read, T: Parse + Into<u64>>(read: R) -> u64 {
    let mut de = Deserializer { read, scratch: Vec::new() };
    let sum = T::parse(&mut de).into();
    sum + de.scratch.len() as u64
}

fn from_str(s: &str) -> u64 {
    from_trait::<_, u32>(StrRead::new(s))
}

fn main() {
    let text = String::from("abc");
    println!("{} {}", from_str(&text), from_str("z"));
}
