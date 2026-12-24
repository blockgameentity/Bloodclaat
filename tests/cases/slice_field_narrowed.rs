//@ gap: a slice in a field or behind a reference made a part of itself
struct Input<'a> {
    rest: &'a [u8],
}

impl<'a> Input<'a> {
    fn advance(&mut self, n: usize) {
        self.rest = &self.rest[n..];
    }
}

fn skip(input: &mut &[u8], n: usize) {
    *input = &input[n..];
}

fn main() {
    let data = [1u8, 2, 3, 4];
    let mut i = Input { rest: &data };
    i.advance(1);
    let mut all: &[u8] = &data;
    skip(&mut all, 2);
    println!("{} {}", i.rest[0], all[0]);
}
