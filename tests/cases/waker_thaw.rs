use std::sync::{Arc, Condvar, Mutex};
use std::task::{Wake, Waker};
use std::thread;

struct DispatchWaker {
    cond: Condvar,
}

impl Wake for DispatchWaker {
    fn wake(self: Arc<Self>) {
        self.cond.notify_all()
    }
}

struct Inner {
    freeze_count: usize,
    queue: Vec<u32>,
    waker: Option<Waker>,
}

fn try_next(inner: &Mutex<Inner>) -> Option<u32> {
    let mut lock = inner.lock().unwrap();
    if lock.freeze_count != 0 && !lock.queue.is_empty() {
        let waker = Arc::new(DispatchWaker { cond: Condvar::new() });
        while lock.freeze_count != 0 {
            lock.waker = Some(waker.clone().into());
            lock = waker.cond.wait(lock).unwrap();
        }
    }
    lock.queue.pop()
}

fn thaw(inner: &Mutex<Inner>) {
    let mut lock = inner.lock().unwrap();
    lock.freeze_count -= 1;
    if lock.freeze_count == 0 && !lock.queue.is_empty() {
        if let Some(waker) = lock.waker.take() {
            waker.clone().wake_by_ref();
            waker.wake();
        }
    }
}

fn main() {
    let inner = Arc::new(Mutex::new(Inner { freeze_count: 1, queue: vec![7], waker: None }));
    let other = inner.clone();
    let waiting = thread::spawn(move || try_next(&other));
    while inner.lock().unwrap().waker.is_none() {
        thread::yield_now();
    }
    thaw(&inner);
    println!("{:?}", waiting.join().unwrap());
    println!("{}", inner.lock().unwrap().freeze_count);
}
