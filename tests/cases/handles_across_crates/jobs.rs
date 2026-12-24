//! A `pub` struct made a raw pointer by its own crate and used by another.

pub struct Job {
    pub number: u64,
}

pub fn make(number: u64) -> *mut Job {
    Box::into_raw(Box::new(Job { number }))
}

/// # Safety
/// `job` is one `make` answered and is not used again.
pub unsafe fn end(job: *mut Job) {
    // SAFETY: as the caller says.
    unsafe { drop(Box::from_raw(job)) };
}

pub struct Count {
    pub number: u64,
}

pub fn count() -> *mut Count {
    Box::into_raw(Box::new(Count { number: 1 }))
}
