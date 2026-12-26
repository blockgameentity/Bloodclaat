//! What is not stepped as Rust steps it says so: these would ask an iterator of the program's for
//! everything before the first `next`.
//@ gap: an iterator of the program whose steps can be seen, listed before it is asked
//@ gap: rev of this iterator
//@ gap: iterator method scan

struct Up(u32);
impl Iterator for Up {
    type Item = u32;
    fn next(&mut self) -> Option<u32> { println!("up {}", self.0); if self.0 > 4 { return None; } self.0 += 1; Some(self.0) }
}
impl DoubleEndedIterator for Up {
    fn next_back(&mut self) -> Option<u32> { println!("back"); None }
}
fn main() {
    let mut chained = Up(0).chain(Up(2));
    println!("{:?}", chained.next());
    let mut flat = Up(0).flat_map(|x| vec![x, x + 100]);
    println!("{:?}", flat.next());
    let mut back = Up(0).rev();
    println!("{:?}", back.next());
    let mut sums = Up(0).scan(0, |s, x| { *s += x; Some(*s) });
    println!("{:?}", sums.next());
}
