// A line read piece by piece: the last piece is the whole field, beside an empty slice for what is left.
struct Line<'i> {
    remaining: &'i [u8],
}

impl<'i> Line<'i> {
    fn take(&mut self, nbytes: usize) -> &'i [u8] {
        let (bytes, rest) = if nbytes < self.remaining.len() { self.remaining.split_at(nbytes) } else { (self.remaining, [].as_ref()) };
        self.remaining = rest;
        bytes
    }
}

fn main() {
    let text = b"abcdefg".to_vec();
    for n in [0usize, 1, 2, 3, 6, 7, 8] {
        let mut line = Line { remaining: &text };
        let first = line.take(n);
        let left = line.remaining.len();
        let second = line.take(3);
        let third = line.take(9);
        let end = line.remaining;
        let none = line.take(1);
        println!("{n}: {first:?} {left} {second:?} {third:?} {end:?} {none:?}");
    }
}
