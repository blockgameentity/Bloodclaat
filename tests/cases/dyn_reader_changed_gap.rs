//! A `&mut self` method of a value behind `dyn` that keeps a lent slice: reported, with the field.
//@ gap: a `&mut self` method, Reader::read, on a dyn whose value lends `Lines.left`

trait Reader {
    fn read(&mut self) -> Option<u8>;
    fn left(&self) -> usize;
}

struct Lines<'a> {
    left: &'a [u8],
    seen: usize,
}

impl Reader for Lines<'_> {
    fn read(&mut self) -> Option<u8> {
        let (first, rest) = self.left.split_first()?;
        self.left = rest;
        self.seen += 1;
        Some(*first)
    }
    fn left(&self) -> usize {
        self.left.len() + self.seen
    }
}

struct Count(u8);

impl Reader for Count {
    fn read(&mut self) -> Option<u8> {
        self.0 += 1;
        Some(self.0)
    }
    fn left(&self) -> usize {
        self.0 as usize
    }
}

fn reader<'a>(input: &'a [u8]) -> Box<dyn Reader + 'a> {
    if input.is_empty() { Box::new(Count(0)) } else { Box::new(Lines { left: input, seen: 0 }) }
}

pub fn run() -> String {
    let mut out = String::new();
    for input in ["", "ab"] {
        let mut from = reader(input.as_bytes());
        out.push_str(&format!("{:?} {}\n", from.read(), from.left()));
    }
    out
}
