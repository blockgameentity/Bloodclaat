use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Default)]
struct Count {
    n: AtomicUsize,
}

#[derive(Default)]
struct Flag {
    inner: Count,
}

impl Flag {
    fn set(&self) {
        self.inner.n.store(1, Ordering::Relaxed);
    }
}

fn main() {
    let f = Flag { inner: Count { n: AtomicUsize::new(0) } };
    f.set();
    println!("{}", f.inner.n.load(Ordering::Relaxed));
}
