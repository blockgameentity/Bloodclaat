//@ gap: the address of an atomic that is lent
// `r as *const AtomicUsize` of an atomic that a function is lent, as once_cell reads its cell without a check.
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct Once {
    inner: AtomicUsize,
}

impl Once {
    pub const fn new() -> Self {
        Once { inner: AtomicUsize::new(0) }
    }

    pub fn set(&self, to: usize) {
        self.inner.store(to, Ordering::Release);
    }

    /// # Safety
    /// The cell has to be set.
    pub unsafe fn get_unchecked(&self) -> usize {
        fn as_const_ptr(r: &AtomicUsize) -> *const usize {
            let p: *const AtomicUsize = r;
            p.cast::<usize>()
        }
        let p = as_const_ptr(&self.inner);
        unsafe { p.read() }
    }
}

static ONCE: Once = Once::new();

fn main() {
    ONCE.set(7);
    println!("{}", unsafe { ONCE.get_unchecked() });
}
