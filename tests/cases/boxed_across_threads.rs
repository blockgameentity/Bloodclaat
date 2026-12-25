//! Values boxed, handed to other threads as addresses of nothing, and taken back there: what a
//! callback's context is.

use std::ffi::c_void;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

struct Work {
    number: u64,
    name: String,
    ended: Arc<AtomicU64>,
}

impl Drop for Work {
    fn drop(&mut self) {
        self.ended.fetch_add(1, Ordering::SeqCst);
    }
}

fn hand_out(number: u64, ended: &Arc<AtomicU64>) -> usize {
    let work = Work { number, name: format!("w{number}"), ended: Arc::clone(ended) };
    Box::into_raw(Box::new(work)) as *mut c_void as usize
}

/// # Safety
/// `context` is from `hand_out`, taken back once.
unsafe fn take(context: *mut c_void) -> u64 {
    // SAFETY: the caller's.
    let work = unsafe { Box::from_raw(context.cast::<Work>()) };
    work.number + work.name.len() as u64
}

pub fn run() -> String {
    let ended = Arc::new(AtomicU64::new(0));
    let total = Arc::new(AtomicU64::new(0));
    let threads: Vec<_> = (0..4)
        .map(|t| {
            let boxes: Vec<usize> = (0..1000).map(|i| hand_out(t * 1000 + i, &ended)).collect();
            let total = Arc::clone(&total);
            thread::spawn(move || {
                for at in boxes {
                    // SAFETY: each address is taken back once.
                    total.fetch_add(unsafe { take(at as *mut c_void) }, Ordering::SeqCst);
                }
            })
        })
        .collect();
    for t in threads {
        t.join().unwrap();
    }
    format!("{} {}", total.load(Ordering::SeqCst), ended.load(Ordering::SeqCst))
}
