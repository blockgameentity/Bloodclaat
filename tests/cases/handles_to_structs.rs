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
    provided();
    got();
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

// A value that is only handed on, through an answer and a closure, ends in its box as one made there.
struct Provider {
    root: String,
    opens: u32,
}

fn give<T>(value: T) -> *mut T {
    Box::into_raw(Box::new(value))
}

fn take<T>(handle: *mut T) {
    if !handle.is_null() {
        drop(unsafe { Box::from_raw(handle) });
    }
}

impl Provider {
    fn open(name: &str) -> Result<Provider, u32> {
        if name.is_empty() {
            return Err(3);
        }
        Ok(Provider { root: name.to_string(), opens: 1 })
    }

    fn child(&self) -> Provider {
        Provider { root: format!("{}/c", self.root), opens: self.opens + 1 }
    }
}

fn provided() {
    let p = match Provider::open("a") {
        Ok(p) => give(p),
        Err(e) => return println!("{e}"),
    };
    let q = give(unsafe { &*p }.child());
    let r = Provider::open("z").map(|p| give(p)).unwrap();
    unsafe { println!("{} {} {} {} {}", (*p).root, (*p).opens, (*q).root, (*q).opens, (*r).root) };
    take(p);
    take(q);
    take(r);
}

// A generic function answers a reference to what a handle names: the place itself, so what is
// counted through one handle is seen through another.
struct Counted {
    name: String,
    sizes: Vec<u32>,
    opens: AtomicU32,
}

fn get<'a, T>(handle: *const T) -> Option<&'a T> {
    // SAFETY: each handle is a box that is not yet taken back.
    unsafe { handle.as_ref() }
}

impl Counted {
    fn open(&self, n: u32) -> String {
        self.opens.fetch_add(n, Ordering::Relaxed);
        format!("{} {} {}", self.name, n, self.sizes.len())
    }

    fn opened(&self) -> u32 {
        self.opens.load(Ordering::Relaxed)
    }
}

fn got() {
    let p = give(Counted { name: "c".to_string(), sizes: vec![1], opens: AtomicU32::new(0) });
    let q = p;
    println!("{}", get(p).map_or(String::new(), |found| found.open(1)));
    if let Some(found) = get(q) {
        println!("{}", found.open(2));
    }
    let Some(one) = get(p) else { return };
    println!("{} {} {}", one.sizes[0], one.opened(), get::<Counted>(std::ptr::null()).is_none());
    take(p);
}
