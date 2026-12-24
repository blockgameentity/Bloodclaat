//! A `&mut &[u8]` parameter that is pointed elsewhere moves the caller's view.
fn skip(input: &mut &[u8], n: usize) {
    *input = &input[n..];
}

fn twice(input: &mut &[u8]) {
    skip(input, 1);
    skip(&mut *input, 1);
}

fn read<'a>(input: &mut &'a [u8]) -> &'a [u8] {
    let head = &input[..2];
    *input = &input[2..];
    head
}

struct Cursor<'a> {
    rest: &'a [u8],
}

impl<'a> Cursor<'a> {
    fn first(&mut self) -> u8 {
        read(&mut self.rest)[0]
    }
}

fn make(n: u8) -> Vec<u8> {
    (0..40).map(|i| i + n).collect()
}

/// The caller names its bytes no more once the view is narrowed.
fn outlives() {
    let v = make(1);
    let mut s: &[u8] = &v;
    let head = read(&mut s);
    skip(&mut s, 3);
    let other = make(100);
    println!("{:?} {:?} {}", head, &s[..3], other[0]);
}

fn main() {
    outlives();
    let data = vec![1u8, 2, 3, 4, 5, 6, 7, 8, 9];
    let mut all: &[u8] = &data;
    skip(&mut all, 1);
    println!("{:?}", all);
    twice(&mut all);
    println!("{:?}", all);
    let head = read(&mut all);
    println!("{:?} {:?}", head, all);
    let mut c = Cursor { rest: all };
    let first = c.first();
    println!("{} {:?}", first, c.rest);
}
