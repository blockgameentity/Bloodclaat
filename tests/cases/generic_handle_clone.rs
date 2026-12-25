// A clone of a generic struct that holds a shared handle, made by a `Clone` written by hand, names
// the same value.
use std::sync::{Arc, Mutex};

struct Inner<S> {
    queued: Vec<S>,
}

struct Handle<S> {
    inner: Arc<Mutex<Inner<S>>>,
}

impl<S> Clone for Handle<S> {
    fn clone(&self) -> Self {
        Self { inner: self.inner.clone() }
    }
}

struct Queue<S> {
    handle: Handle<S>,
}

impl<S> Queue<S> {
    fn new() -> Self {
        Queue { handle: Handle { inner: Arc::new(Mutex::new(Inner { queued: Vec::new() })) } }
    }
}

struct App(u32);

fn main() {
    let queue: Queue<App> = Queue::new();
    let first = queue.handle.clone();
    let second = first.clone();
    first.inner.lock().unwrap().queued.push(App(3));
    second.inner.lock().unwrap().queued.push(App(4));
    let held = queue.handle.inner.lock().unwrap();
    println!("{} {}", held.queued.len(), held.queued.iter().map(|a| a.0).sum::<u32>());
    println!("{}", Arc::strong_count(&queue.handle.inner));
    drop(second);
    println!("{}", Arc::strong_count(&queue.handle.inner));
}
