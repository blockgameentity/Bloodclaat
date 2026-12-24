//! A slice of bytes held in a field is made a part of itself.
struct Input<'a> {
    rest: &'a [u8],
}

impl<'a> Input<'a> {
    fn advance(&mut self, n: usize) {
        self.rest = &self.rest[n..];
    }

    fn byte(&mut self) -> Option<u8> {
        if self.rest.is_empty() {
            return None;
        }
        let first = self.rest[0];
        self.rest = &self.rest[1..];
        Some(first)
    }
}

fn over(owned: &Vec<u8>) -> usize {
    let mut i = Input { rest: owned };
    i.advance(1);
    let a = i.byte();
    println!("{:?} {:?} {:?}", a, i.byte(), i.rest);
    i.rest.len()
}

fn main() {
    let data = [1u8, 2, 3, 4, 5];
    let mut i = Input { rest: &data };
    i.advance(1);
    println!("{}", i.rest[0]);
    let mut fixed = Input { rest: b"a long enough text of bytes" };
    fixed.advance(2);
    println!("{:?}", &fixed.rest[..4]);
    let mut owned = vec![7u8, 8, 9, 10, 11];
    println!("{}", over(&owned));
    owned.push(12);
    println!("{}", over(&owned));
    words("a bb ccc");
    words(&String::from("short text"));
}

struct Words<'a> {
    text: &'a str,
}

impl<'a> Words<'a> {
    fn word(&mut self) -> Option<&'a str> {
        if self.text.is_empty() {
            return None;
        }
        let end = self.text.find(' ').unwrap_or(self.text.len());
        let word = &self.text[..end];
        self.text = &self.text[end..];
        if !self.text.is_empty() {
            self.text = &self.text[1..];
        }
        Some(word)
    }
}

fn words(line: &str) {
    let mut w = Words { text: line };
    while let Some(word) = w.word() {
        println!("{}|{}", word, w.text);
    }
}
