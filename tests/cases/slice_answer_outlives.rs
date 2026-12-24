//! What a method takes of a slice it then narrows lasts as long as the bytes do.
struct Input<'a> {
    rest: &'a [u8],
}

impl<'a> Input<'a> {
    fn take(&mut self, n: usize) -> &'a [u8] {
        let head = &self.rest[..n];
        self.rest = &self.rest[n..];
        head
    }
}

fn make(n: u8) -> Vec<u8> {
    (0..40).map(|i| i + n).collect()
}

fn main() {
    let data = make(1);
    let mut i = Input { rest: &data };
    let head = i.take(3);
    let other = make(100);
    println!("{:?} {}", head, other[0]);
}
