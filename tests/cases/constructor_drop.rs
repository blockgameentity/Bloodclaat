//! A constructor given to `map` moves what it is given: nothing ends there.
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Weak};

struct Inner {
    id: u32,
    ended: Arc<AtomicU32>,
}

impl Drop for Inner {
    fn drop(&mut self) {
        self.ended.fetch_add(self.id, Ordering::SeqCst);
    }
}

struct Window(Arc<Inner>);

fn found(of: &Weak<Inner>) -> Option<Window> {
    of.upgrade().map(Window)
}

pub fn run() -> String {
    let ended = Arc::new(AtomicU32::new(0));
    let mut out = String::new();
    let strong = Arc::new(Inner { id: 7, ended: ended.clone() });
    let weak = Arc::downgrade(&strong);
    {
        let Some(window) = found(&weak) else { return out };
        drop(strong);
        out += &format!("{} {};", window.0.id, ended.load(Ordering::SeqCst));
    }
    let after = found(&weak);
    out += &format!(" {} {}", after.is_none(), ended.load(Ordering::SeqCst));
    out
}
