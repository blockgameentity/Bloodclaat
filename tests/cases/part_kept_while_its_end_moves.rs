//! A part of a list bound to a name stays the part it was, whatever happens to the numbers that
//! told where it ends.
struct Read {
    list: Vec<u8>,
    index: usize,
}

impl Read {
    fn word(&mut self) -> usize {
        let start = self.index;
        while self.index < self.list.len() && self.list[self.index] != b' ' {
            self.index += 1;
        }
        let found = &self.list[start..self.index];
        self.index += 1;
        found.len()
    }

    fn rest(&mut self) -> u32 {
        let rest = &self.list[self.index..];
        self.index = 0;
        rest.iter().map(|b| *b as u32).sum()
    }

    fn head(&mut self) -> usize {
        let head = &self.list[..=self.index];
        self.index = 4;
        head.len()
    }
}

fn raised(list: &mut [u32]) -> usize {
    let mut end = 1;
    let part = &mut list[..end + 1];
    end += 2;
    for x in part.iter_mut() {
        *x += 10;
    }
    end
}

struct Kept<'a> {
    part: &'a [u8],
    text: &'a str,
}

fn first_and_len(part: &[u8]) -> (Option<u8>, usize) {
    (part.first().copied(), part.len())
}

/// Both ends move after the parts are made: bound, passed on and kept in a struct.
fn both_ends(list: &[u8], text: &str) -> String {
    let (mut from, mut to) = (1, 3);
    let bound = &list[from..to];
    let words = &text[from..to];
    let kept = Kept { part: &list[from..to], text: &text[from..to] };
    let from_bound = Kept { part: bound, text: words };
    let passed = first_and_len(&list[from..to]);
    from += 1;
    to += 2;
    let after = first_and_len(bound);
    let next = &list[from..to];
    from = 0;
    to = 1;
    format!(
        "{bound:?} {words} {:?} {} {:?} {} {passed:?} {after:?} {next:?} {from} {to}",
        kept.part, kept.text, from_bound.part, from_bound.text
    )
}

fn each_time(list: &[u8]) -> Vec<usize> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < list.len() {
        let rest = &list[at..];
        at += 4;
        out.push(rest.len());
    }
    out
}

pub fn run() -> String {
    let mut read = Read { list: b"one three x".to_vec(), index: 0 };
    let words = [read.word(), read.word()];
    let rest = read.rest();
    let head = read.head();
    let mut list = [1, 2, 3, 4];
    let end = raised(&mut list);
    let both = both_ends(b"abcdefgh", "abcdefgh");
    let each = each_time(b"abcdefghi");
    format!("{words:?} {rest} {head} {} {list:?} {end}\n{both}\n{each:?}", read.index)
}
