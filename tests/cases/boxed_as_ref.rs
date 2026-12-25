//! A boxed struct reached by `as_ref` on its raw pointer, which answers nothing for null.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

struct Gate {
    number: u64,
    held: Mutex<u64>,
    passed: AtomicU64,
}

fn gate(at: usize) -> Option<&'static Gate> {
    unsafe { (at as *const Gate).as_ref() }
}

unsafe fn pass(at: *mut Gate) -> u64 {
    let Some(gate) = (unsafe { at.as_ref() }) else {
        return 0;
    };
    *gate.held.lock().unwrap() += gate.number;
    gate.passed.fetch_add(1, Ordering::SeqCst);
    1
}

pub fn run() -> String {
    let made = Box::into_raw(Box::new(Gate { number: 7, held: Mutex::new(0), passed: AtomicU64::new(0) }));
    let through = unsafe { pass(made) } + unsafe { pass(std::ptr::null_mut()) };
    let found = gate(made as usize).map(|g| *g.held.lock().unwrap());
    let missing = gate(0).map(|g| g.number);
    let passed = gate(made as usize).map_or(0, |g| g.passed.load(Ordering::SeqCst));
    unsafe { drop(Box::from_raw(made)) };
    format!("{through} {found:?} {missing:?} {passed}")
}
