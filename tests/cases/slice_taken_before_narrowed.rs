//! A part of a slice taken before the place that held the slice is narrowed stays what it was.
struct Input<'a> {
    rest: &'a [u8],
}

impl<'a> Input<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], usize> {
        if self.rest.len() < n {
            Err(n)
        } else {
            let head = &self.rest[..n];
            self.rest = &self.rest[n..];
            Ok(head)
        }
    }
}

fn main() {
    let data = [1u8, 2, 3, 4, 5];
    let mut i = Input { rest: &data };
    println!("{:?}", i.take(2));
    println!("{:?} {:?}", i.take(2), i.take(9));
    let mut s: &[u8] = &data;
    let head = &s[..2];
    s = &s[2..];
    println!("{:?} {:?}", head, s);
}
