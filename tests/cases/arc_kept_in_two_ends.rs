//! An `Arc` of a value with an atomic and an `UnsafeCell`, kept by the two ends that a function makes of it, as
//! futures' `AbortHandle` and `oneshot`: the ends keep the handle that the function gives them. What the cell holds
//! has no translation, so what reads the value is a gap.
//@ gap: type std::UnsafeCell
use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::Waker;

pub struct AtomicWaker {
    state: AtomicUsize,
    waker: UnsafeCell<Option<Waker>>,
}

unsafe impl Send for AtomicWaker {}
unsafe impl Sync for AtomicWaker {}

impl AtomicWaker {
    pub const fn new() -> Self {
        Self { state: AtomicUsize::new(0), waker: UnsafeCell::new(None) }
    }
    pub fn seen(&self) -> usize {
        self.state.fetch_add(1, Ordering::SeqCst)
    }
}

pub struct AbortInner {
    waker: AtomicWaker,
    aborted: AtomicBool,
}

pub struct AbortHandle {
    inner: Arc<AbortInner>,
}

pub struct AbortRegistration {
    inner: Arc<AbortInner>,
}

impl AbortHandle {
    pub fn new_pair() -> (Self, AbortRegistration) {
        let inner = Arc::new(AbortInner { waker: AtomicWaker::new(), aborted: AtomicBool::new(false) });
        (Self { inner: inner.clone() }, AbortRegistration { inner })
    }
    pub fn abort(&self) {
        self.inner.aborted.store(true, Ordering::Relaxed);
    }
}

impl AbortRegistration {
    pub fn is_aborted(&self) -> bool {
        self.inner.waker.seen();
        self.inner.aborted.load(Ordering::Relaxed)
    }
}

/// The same with a parameter, as the ends of futures' `oneshot`.
pub struct Inner<T> {
    complete: AtomicBool,
    data: UnsafeCell<Option<T>>,
}

unsafe impl<T: Send> Send for Inner<T> {}
unsafe impl<T: Send> Sync for Inner<T> {}

impl<T> Inner<T> {
    fn new() -> Self {
        Inner { complete: AtomicBool::new(false), data: UnsafeCell::new(None) }
    }
    fn drop_tx(&self) {
        self.complete.store(true, Ordering::SeqCst);
    }
    fn is_canceled(&self) -> bool {
        self.complete.load(Ordering::SeqCst)
    }
}

pub struct Sender<T> {
    inner: Arc<Inner<T>>,
}

pub struct Receiver<T> {
    inner: Arc<Inner<T>>,
}

pub fn channel<T>() -> (Sender<T>, Receiver<T>) {
    let inner = Arc::new(Inner::new());
    (Sender { inner: inner.clone() }, Receiver { inner })
}

impl<T> Drop for Sender<T> {
    fn drop(&mut self) {
        self.inner.drop_tx()
    }
}

impl<T> Receiver<T> {
    pub fn is_terminated(&self) -> bool {
        self.inner.is_canceled() && unsafe { (*self.inner.data.get()).is_none() }
    }
}

fn main() {
    let (handle, registration) = AbortHandle::new_pair();
    println!("{}", registration.is_aborted());
    handle.abort();
    println!("{} {}", registration.is_aborted(), handle.inner.waker.seen());
    let (tx, rx) = channel::<String>();
    println!("{}", rx.is_terminated());
    drop(tx);
    println!("{}", rx.is_terminated());
}
