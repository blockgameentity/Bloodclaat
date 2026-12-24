//! A local that is pointed at a part of itself is no other name of what it first held.
fn main() {
    let data = [1u8, 2, 3, 4, 5];
    let mut s: &[u8] = &data;
    let head = &s[..2];
    s = &s[2..];
    println!("{:?} {:?}", head, s);
}
