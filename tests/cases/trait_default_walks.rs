trait Sink {
    fn take(&mut self, n: u32);

    fn take_all<I: IntoIterator<Item = u32>>(&mut self, iter: I) {
        for n in iter {
            self.take(n);
        }
    }
}

struct Sum(u32);

impl Sink for Sum {
    fn take(&mut self, n: u32) {
        self.0 = self.0 * 10 + n;
    }
}

fn main() {
    let mut s = Sum(0);
    s.take_all(vec![1, 2, 3]);
    s.take_all([4, 5]);
    println!("{}", s.0);
}
