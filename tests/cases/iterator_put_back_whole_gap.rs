//@ gap: a `&mut` over lent bytes replaced by what a call makes of it
//! `let (s, res) = self.next_const(); *self = s; res`: an iterator over lent bytes steps by a function that takes it by
//! value, as icu_locale_core's `SubtagIterator`.
#[derive(Copy, Clone, Debug)]
struct Subtags<'a> {
    remaining: &'a [u8],
    current: Option<&'a [u8]>,
}

const fn before_separator(bytes: &[u8]) -> &[u8] {
    let mut end = 0;
    while end < bytes.len() && bytes[end] != b'-' {
        end += 1;
    }
    unsafe { bytes.split_at_unchecked(end).0 }
}

impl<'a> Subtags<'a> {
    const fn new(rest: &'a [u8]) -> Self {
        Self { remaining: rest, current: Some(before_separator(rest)) }
    }

    const fn next_const(mut self) -> (Self, Option<&'a [u8]>) {
        let Some(result) = self.current else {
            return (self, None);
        };
        self.current = if result.len() < self.remaining.len() {
            self.remaining = unsafe { self.remaining.split_at_unchecked(result.len() + 1).1 };
            Some(before_separator(self.remaining))
        } else {
            None
        };
        (self, Some(result))
    }

    const fn peek(&self) -> Option<&'a [u8]> {
        self.current
    }
}

impl<'a> Iterator for Subtags<'a> {
    type Item = &'a [u8];

    fn next(&mut self) -> Option<Self::Item> {
        let (s, res) = self.next_const();
        *self = s;
        res
    }
}

fn main() {
    let text = b"de-at-u--ca".to_vec();
    let mut tags = Subtags::new(&text);
    println!("{:?} {:?}", tags.peek(), tags.next());
    println!("{:?}", tags.peek());
    for t in tags {
        println!("{}", String::from_utf8_lossy(t));
    }
    let mut none = Subtags::new(b"");
    println!("{:?} {:?}", none.next(), none.next());
}
