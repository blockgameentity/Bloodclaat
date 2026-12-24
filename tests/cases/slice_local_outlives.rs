//! A part taken of a local before the local is narrowed keeps the bytes it shows alive.
fn make(n: u8) -> Vec<u8> {
    (0..40).map(|i| i + n).collect()
}

fn main() {
    let data = make(1);
    let mut s: &[u8] = &data;
    let head = &s[..3];
    s = &s[3..];
    println!("{}", s[0]);
    let other = make(100);
    println!("{:?} {}", head, other[0]);
}
