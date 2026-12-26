//! A method that has no translation, in an impl the program does not call: its stub takes and answers what the trait says.
//@ gap-beside: Scan
//@ gap-beside: scan
pub trait Find<T> { fn find(&self, token: T) -> bool; }
impl Find<u8> for [u8; 2] { fn find(&self, token: u8) -> bool { self[..].contains(&token) } }
impl Find<u8> for [u8; 3] {
    fn find(&self, token: u8) -> bool { self.iter().scan(0u8, |s, x| { *s ^= *x; Some(*s) }).any(|x| x == token) }
}
pub trait Lend<B> { fn lend(&self) -> &B; }
impl Lend<u8> for [u8; 2] { fn lend(&self) -> &u8 { &self[0] } }
impl Lend<u8> for [u8; 3] {
    fn lend(&self) -> &u8 { if self.iter().scan(0u8, |s, x| { *s ^= *x; Some(*s) }).any(|x| x == 1) { &self[0] } else { &self[1] } }
}
fn main() {
    println!("{} {}", [1u8, 2].find(2), [4u8, 5].lend());
}
