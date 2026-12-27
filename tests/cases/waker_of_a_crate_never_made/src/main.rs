//! A dependency with a `Wake` of its own that the program never makes a waker of, beside one of the program that is woken there.
use parked::Waiting;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::task::{Wake, Waker};

struct Count(AtomicU32);

impl Wake for Count {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

fn main() {
    let count = Arc::new(Count(AtomicU32::new(0)));
    let waker = Waker::from(count.clone());
    let mut waiting = Waiting::default();
    println!("{}", waiting.wake());
    waiting.wait(&waker);
    println!("{} {}", waiting.wake(), waiting.wake());
    println!("{} held by {}", count.0.load(Ordering::SeqCst), Arc::strong_count(&count));
}
