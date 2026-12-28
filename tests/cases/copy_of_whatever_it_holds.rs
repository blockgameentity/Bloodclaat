// A struct with lent parts whose `Copy` asks nothing of its type parameters, used again after each call by value, as zerovec's
// `VarZeroVecComponents`.
use std::marker::PhantomData;
trait Width { const BYTES: usize; }
#[derive(Debug)]
struct Two;
impl Width for Two { const BYTES: usize = 2; }
struct Parts<'a, T: ?Sized, W> { len: u32, indices: &'a [u8], things: &'a [u8], marker: PhantomData<(&'a T, W)> }
impl<'a, T: ?Sized, W> Copy for Parts<'a, T, W> {}
impl<'a, T: ?Sized, W> Clone for Parts<'a, T, W> { fn clone(&self) -> Self { *self } }
impl<'a, T: ?Sized, W: Width> Parts<'a, T, W> {
    fn new(len: u32, indices: &'a [u8], things: &'a [u8]) -> Self { Parts { len, indices, things, marker: PhantomData } }
    fn len(self) -> usize { self.len as usize }
    fn index(self, at: usize) -> usize { self.indices[at * W::BYTES] as usize }
    fn check(self) -> Result<usize, String> {
        if self.len() == 0 { return if self.things.len() > 0 { Err(String::from("things of none")) } else { Ok(0) } }
        let mut start = 0;
        for i in 0..self.len() {
            let end = if i + 1 < self.len() { self.index(i) } else { self.things.len() };
            if start > end || end > self.things.len() { return Err(format!("{i}: {start}..{end}")); }
            start = end;
        }
        Ok(start)
    }
}

fn main() {
    let good: Parts<'_, str, Two> = Parts::new(2, &[3, 0], b"abcde");
    println!("{:?} {:?} {}", good.check(), good.check(), good.len());
    let bad = Parts::<'_, String, Two>::new(2, &[9, 0], b"abcde");
    let again = bad;
    println!("{:?} {}", bad.check(), again.len());
    println!("{:?} {:?}", Parts::<'_, u8, Two>::new(0, &[], b"").check(), Parts::<'_, u8, Two>::new(0, &[], b"x").check());
}
