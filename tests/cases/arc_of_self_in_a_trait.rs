//! A trait's method that takes `Arc<Self>`, which has no translation where `Self` may be anything: an implementation
//! has it under the signature the trait has, as futures' `ArcWake`.
//@ gap: Arc or Rc of a value that cannot be copied
use std::sync::atomic::{AtomicU32, Ordering};
use std::cell::UnsafeCell;
use std::sync::Arc;

pub trait ArcWake {
    fn wake(self: Arc<Self>) {
        Self::wake_by_ref(&self)
    }
    fn wake_by_ref(arc_self: &Arc<Self>);
    fn name(&self) -> String;
}

pub struct Notifier {
    woken: AtomicU32,
    kept: UnsafeCell<Option<u32>>,
}

unsafe impl Send for Notifier {}
unsafe impl Sync for Notifier {}

impl ArcWake for Notifier {
    fn wake_by_ref(arc_self: &Arc<Self>) {
        arc_self.woken.fetch_add(1, Ordering::SeqCst);
    }
    fn name(&self) -> String {
        "notifier".to_string()
    }
}

/// Wakes what is only known by the trait.
pub fn wake_twice<W: ArcWake>(one: &Arc<W>) {
    W::wake_by_ref(one);
    one.clone().wake();
}

fn main() {
    let one = Arc::new(Notifier { woken: AtomicU32::new(0), kept: UnsafeCell::new(None) });
    wake_twice(&one);
    println!("{} {}", one.name(), one.woken.load(Ordering::SeqCst));
}
