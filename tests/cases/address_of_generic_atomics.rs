//! A generic struct with an atomic in it, reached through an `AtomicPtr` as event_listener's `Event` reaches its list.
//! What is behind the pointer is not kept at an address here: gaps, not a table Blood refuses for its parameter.
//@ gap: is not boxed behind a raw pointer
use std::marker::PhantomData;
use std::sync::atomic::{AtomicPtr, AtomicUsize, Ordering};

struct Inner<T> {
    notified: AtomicUsize,
    tag: PhantomData<T>,
}

struct Event<T> {
    inner: AtomicPtr<Inner<T>>,
}

impl<T> Event<T> {
    fn new() -> Self {
        Event { inner: AtomicPtr::new(std::ptr::null_mut()) }
    }

    fn inner(&self) -> &Inner<T> {
        let mut at = self.inner.load(Ordering::Acquire);
        if at.is_null() {
            at = Box::into_raw(Box::new(Inner { notified: AtomicUsize::new(0), tag: PhantomData }));
            self.inner.store(at, Ordering::Release);
        }
        unsafe { &*at }
    }

    fn notify(&self) -> usize {
        self.inner().notified.fetch_add(1, Ordering::SeqCst) + 1
    }
}

impl<T> Drop for Event<T> {
    fn drop(&mut self) {
        let at = *self.inner.get_mut();
        if !at.is_null() {
            drop(unsafe { Box::from_raw(at) });
        }
    }
}

pub fn run() -> String {
    if std::env::args().count() < 100 {
        return "not asked".to_string();
    }
    let (a, b) = (Event::<()>::new(), Event::<u8>::new());
    a.notify();
    format!("{} {} {}", a.notify(), b.notify(), b.inner().tag == PhantomData)
}
