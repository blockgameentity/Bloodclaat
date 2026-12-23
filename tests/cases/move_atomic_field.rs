use std::sync::atomic::{AtomicUsize, Ordering};

struct Inner<T> {
    n: AtomicUsize,
    v: Option<T>,
}

impl<T> Inner<T> {
    fn into_v(self) -> Option<T> {
        self.v
    }
}

struct Outer<T>(Inner<T>);

impl<T> Outer<T> {
    fn into_inner(self) -> Option<T> {
        self.0.into_v()
    }
}

fn main() {
    let a = Outer(Inner { n: AtomicUsize::new(1), v: Some(String::from("x")) });
    a.0.n.store(2, Ordering::Relaxed);
    println!("{:?}", a.into_inner());
}
