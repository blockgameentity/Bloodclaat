//! Structs without a C layout made raw pointers: handles, kept in lists as numbers, sent to
//! other threads, read through and given back.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

struct Work {
    parameter: usize,
    requested: AtomicBool,
    runs: AtomicU32,
}

fn work(handle: usize, known: &[usize]) -> Option<&'static Work> {
    known
        .iter()
        .copied()
        .find(|at| *at == handle)
        // SAFETY: the entries are boxes made below, freed only at the end.
        .map(|at| unsafe { &*(at as *const Work) })
}

fn make(parameter: usize) -> *mut std::ffi::c_void {
    let boxed = Box::into_raw(Box::new(Work { parameter, requested: AtomicBool::new(false), runs: AtomicU32::new(0) }));
    boxed.cast()
}

fn submit(handle: usize, known: &[usize]) -> usize {
    let Some(found) = work(handle, known) else {
        return 0;
    };
    found.requested.store(true, Ordering::SeqCst);
    let at = found as *const Work as usize;
    let other = std::thread::spawn(move || {
        // SAFETY: `at` is a box made above.
        unsafe {
            (*(at as *const Work)).runs.fetch_add(1, Ordering::SeqCst);
            (*(at as *const Work)).requested.store(false, Ordering::SeqCst);
        };
    });
    other.join().unwrap();
    found.parameter + at - handle
}

fn main() {
    let first = make(7);
    let second = make(9);
    let known = vec![first as usize, second as usize];
    let a = submit(first as usize, &known);
    let b = submit(second as usize, &known);
    let c = submit(second as usize, &known);
    let d = submit(1, &known);
    let one = work(first as usize, &known).unwrap();
    let two = work(second as usize, &known).unwrap();
    println!("{a} {b} {c} {d} {} {} {} {}", one.runs.load(Ordering::SeqCst), two.runs.load(Ordering::SeqCst), two.requested.load(Ordering::SeqCst), first == second);
    // SAFETY: each was made by `make` and is not used again.
    unsafe {
        drop(Box::from_raw(first.cast::<Work>()));
        drop(Box::from_raw(second.cast::<Work>()));
    }
}
