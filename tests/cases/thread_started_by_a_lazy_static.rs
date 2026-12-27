// A thread started where a lazy static is made, which itself waits for that static.
use std::sync::LazyLock;
use std::sync::atomic::{AtomicU32, Ordering};
static SEEN: AtomicU32 = AtomicU32::new(0);
static ONE: LazyLock<Vec<u32>> = LazyLock::new(|| {
    std::thread::Builder::new()
        .name("one".into())
        .spawn(|| SEEN.store(ONE[1], Ordering::SeqCst))
        .unwrap();
    vec![1, 7, 3]
});
fn main() {
    println!("{}", ONE.len());
    while SEEN.load(Ordering::SeqCst) == 0 {
        std::thread::yield_now();
    }
    println!("{}", SEEN.load(Ordering::SeqCst));
}
