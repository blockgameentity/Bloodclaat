// An iterator of the program's own lent to a function that takes `&mut impl Iterator`, from a method, a function and
// a local: each call goes on where the one before it stopped.
struct Low { n: u32 }
impl Iterator for Low { type Item = u32; fn next(&mut self) -> Option<u32> { self.n += 1; if self.n < 6 { Some(self.n) } else { None } } }
struct Deep<'a> { of: Low, s: &'a str }
impl<'a> Iterator for Deep<'a> { type Item = (&'a str, u32); fn next(&mut self) -> Option<(&'a str, u32)> { let n = self.of.next()?; Some((self.s, n)) } }
fn first(l: &mut impl Iterator<Item = u32>) -> Option<u32> { loop { let n = l.next()?; if n % 2 == 0 { return Some(n); } } }
fn deep<'i>(l: &mut impl Iterator<Item = (&'i str, u32)>) -> Option<&'i str> { let (s, n) = l.next()?; if n > 1 { Some(s) } else { None } }
impl Low { fn a(&mut self) -> Option<u32> { first(self) } fn b(&mut self) -> Option<u32> { first(&mut *self) } }
impl<'a> Deep<'a> { fn a(&mut self) -> Option<&'a str> { deep(self) } }
fn c(l: &mut Low) -> Option<u32> { first(l) }
fn main() {
    let mut l = Low { n: 0 };
    println!("{:?}", first(&mut l));
    println!("{:?}", l.a());
    println!("{:?} {:?}", l.b(), c(&mut l));
    let mut d = Deep { of: Low { n: 0 }, s: "x" };
    println!("{:?} {:?}", d.a(), deep(&mut d));
}
