//! A trait over its argument, for types that take it by reference, by value and both, called through generic functions.
trait Step<A> { fn step(&mut self, a: A) -> u32; }
struct Sum(u32); struct Len;
impl<'a> Step<&'a Vec<u32>> for Sum { fn step(&mut self, a: &'a Vec<u32>) -> u32 { self.0 += a.iter().sum::<u32>(); self.0 } }
impl<'a> Step<&'a str> for Len { fn step(&mut self, a: &'a str) -> u32 { a.len() as u32 } }
impl Step<u32> for Len { fn step(&mut self, a: u32) -> u32 { a + 1 } }
fn twice<A: Copy, S: Step<A>>(s: &mut S, a: A) -> u32 { s.step(a); s.step(a) }
fn over<'a, S: Step<&'a Vec<u32>>>(mut s: S, v: &'a Vec<u32>) -> u32 { s.step(v) + s.step(v) }
fn main() {
    let v = vec![1, 2, 3]; let mut s = Sum(0);
    println!("{} {}", twice(&mut s, &v), over(Sum(1), &v));
    println!("{} {}", Len.step("four"), Len.step(4));
}
