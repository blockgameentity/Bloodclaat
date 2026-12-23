use std::sync::atomic::{AtomicUsize, Ordering};

static COUNT: AtomicUsize = AtomicUsize::new(5);

fn leave(v: Option<u64>) {
    COUNT.fetch_sub(1, Ordering::Release);
    drop(v)
}

fn main() {
    leave(Some(1));
    println!("{}", COUNT.load(Ordering::Relaxed));
}
