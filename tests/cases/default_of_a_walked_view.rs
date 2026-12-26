//! A struct with a derived `Default` that walks the slice it lends, as anstream's `StrippedStr`: its methods
//! move the view on. One that is only made and read, from a text too, has a list of its own.

#[derive(Default, Clone, Debug, PartialEq)]
struct Words<'s> {
    bytes: &'s [u8],
    seen: usize,
}

impl<'s> Words<'s> {
    fn new(data: &'s str) -> Self {
        Self { bytes: data.as_bytes(), seen: 0 }
    }
    fn extend(&mut self, bytes: &'s [u8]) {
        self.bytes = bytes;
    }
    fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }
}

impl<'s> Iterator for Words<'s> {
    type Item = &'s str;
    fn next(&mut self) -> Option<&'s str> {
        next_word(&mut self.bytes, &mut self.seen)
    }
}

fn next_word<'s>(bytes: &mut &'s [u8], seen: &mut usize) -> Option<&'s str> {
    let start = bytes.iter().copied().position(|b| b != b' ');
    let (_, next) = bytes.split_at(start.unwrap_or(bytes.len()));
    *bytes = next;
    let end = bytes.iter().copied().position(|b| b == b' ');
    let (word, next) = bytes.split_at(end.unwrap_or(bytes.len()));
    *bytes = next;
    if word.is_empty() {
        return None;
    }
    *seen += 1;
    std::str::from_utf8(word).ok()
}

#[derive(Default, Clone, Debug)]
struct Text<'s> {
    bytes: &'s [u8],
}

impl<'s> Text<'s> {
    fn new(data: &'s str) -> Self {
        Self { bytes: data.as_bytes() }
    }
    fn sum(&self) -> u32 {
        self.bytes.iter().map(|b| u32::from(*b)).sum()
    }
}

fn main() {
    let line = String::from("  one two  three ");
    let mut words = Words::new(&line);
    while let Some(w) = words.next() {
        println!("{w} {}", words.seen);
    }
    println!("{} {:?}", words.is_empty(), words);
    let more = b"four".to_vec();
    words.extend(&more);
    println!("{:?} {}", words.next(), words.seen);
    println!("{}", Text::new(&line).sum() + Text::new("a").clone().sum());
    println!("{}", Text::default().sum());
}
