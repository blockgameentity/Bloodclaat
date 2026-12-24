// A generic method of a trait implemented for a reference type, and one called through `&mut`.
trait ReadAt<'a> {
    fn bytes_at(self, at: usize, n: usize) -> &'a [u8];
    fn tagged<T: Copy>(self, at: usize, n: usize, tag: T) -> (T, usize)
    where
        Self: Sized,
    {
        (tag, self.bytes_at(at, n).len())
    }
}

impl<'a> ReadAt<'a> for &'a [u8] {
    fn bytes_at(self, at: usize, n: usize) -> &'a [u8] {
        &self[at..at + n]
    }
}

trait Feed {
    fn put(&mut self, b: u8);
    fn put_all<I: IntoIterator<Item = u8>>(&mut self, it: I) {
        for b in it {
            self.put(b);
        }
    }
}

struct Count {
    total: u32,
}

impl Feed for Count {
    fn put(&mut self, b: u8) {
        self.total += u32::from(b);
    }
}

fn run<F: Feed>(mut f: F) {
    f.put_all([1u8, 2]);
    f.put_all(vec![3u8]);
}

trait Show {
    fn show<P: Copy>(&self, p: P) -> (P, u32);
}

impl Show for Count {
    fn show<P: Copy>(&self, p: P) -> (P, u32) {
        (p, self.total)
    }
}

impl<T: Show> Show for &T {
    fn show<P: Copy>(&self, p: P) -> (P, u32) {
        (**self).show(p)
    }
}

fn via<S: Show>(s: S) -> u32 {
    s.show(1u8).1
}

fn main() {
    let data = [9u8, 8, 7, 6];
    let d: &[u8] = &data;
    let (t, n) = d.tagged(1, 3, 7u32);
    println!("{t} {n}");
    let mut c = Count { total: 0 };
    c.put_all([5u8]);
    println!("{}", via(&c));
    println!("{}", c.total);
}
