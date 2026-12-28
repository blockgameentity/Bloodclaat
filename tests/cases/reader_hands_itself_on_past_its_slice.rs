//! A reader that moves its slice on and hands itself as a `&mut dyn` to a function value for each byte.
trait Reader {
    fn all(&mut self, each: &mut dyn FnMut(u8, &mut dyn Reader)) -> usize;
}

struct Rest<'a> {
    left: &'a [u8],
}

impl<'a> Reader for Rest<'a> {
    fn all(&mut self, each: &mut dyn FnMut(u8, &mut dyn Reader)) -> usize {
        let mut n = 0;
        while let Some((first, rest)) = self.left.split_first() {
            self.left = rest;
            each(*first, self);
            n += 1;
        }
        n
    }
}

fn main() {
    let mut r = Rest { left: b"abc" };
    let mut seen = 0u32;
    let n = r.all(&mut |b, _| seen += b as u32);
    println!("{n} {seen}");
}
