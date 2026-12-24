use std::num::NonZeroU32;
use std::sync::atomic::{AtomicU32, Ordering};

static SEEN: AtomicU32 = AtomicU32::new(0);

pub trait Note {
    fn note(&self) -> u32;
}

impl Note for u32 {
    fn note(&self) -> u32 {
        SEEN.fetch_add(*self, Ordering::Relaxed);
        SEEN.load(Ordering::Relaxed)
    }
}

/// Nothing names `NonZeroU32`, so this is left out; it reads as `u32` in Blood.
impl Note for NonZeroU32 {
    fn note(&self) -> u32 {
        SEEN.fetch_add(self.get(), Ordering::Relaxed)
    }
}

pub fn take(n: &dyn Note) -> u32 {
    n.note()
}
