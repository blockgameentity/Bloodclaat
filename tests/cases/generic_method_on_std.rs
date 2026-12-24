// A generic method of a trait implemented for types of std, called as a method, as serde's
// `serialize` of a `Vec` and an `Option`.
trait Sink {
    fn put(&mut self, n: u64);
}

struct Sum(u64);

impl Sink for Sum {
    fn put(&mut self, n: u64) {
        self.0 = self.0 * 10 + n;
    }
}

trait Store {
    fn store<S: Sink>(&self, sink: &mut S);
}

impl Store for u64 {
    fn store<S: Sink>(&self, sink: &mut S) {
        sink.put(*self);
    }
}

impl<T: Store> Store for Vec<T> {
    fn store<S: Sink>(&self, sink: &mut S) {
        for item in self {
            item.store(sink);
        }
    }
}

impl<T: Store> Store for Option<T> {
    fn store<S: Sink>(&self, sink: &mut S) {
        match self {
            Some(item) => item.store(sink),
            None => sink.put(9),
        }
    }
}

fn main() {
    let mut sum = Sum(0);
    let list: Vec<u64> = vec![1, 2, 3];
    list.store(&mut sum);
    Some(4u64).store(&mut sum);
    let none: Option<u64> = None;
    none.store(&mut sum);
    println!("{}", sum.0);
}
