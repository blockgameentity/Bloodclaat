//! `struct sigaction` as `libc` has it, with an `Option` of a C function: zeroed, written out, handed to C and filled by it.
use std::ffi::c_int;
use std::sync::atomic::{AtomicI32, Ordering};

#[repr(C)]
#[derive(Clone, Copy)]
struct Set {
    bits: [u64; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Action {
    handler: usize,
    mask: Set,
    flags: c_int,
    restorer: Option<extern "C" fn()>,
}

unsafe extern "C" {
    fn sigaction(signal: c_int, new: *const Action, old: *mut Action) -> c_int;
    fn raise(signal: c_int) -> c_int;
}

static SEEN: AtomicI32 = AtomicI32::new(0);

extern "C" fn on_signal(signal: c_int) {
    SEEN.fetch_add(signal, Ordering::SeqCst);
}

extern "C" fn tick() {
    SEEN.fetch_add(100, Ordering::SeqCst);
}

fn ours() -> Action {
    // SAFETY: all zero is a valid value.
    let mut action: Action = unsafe { std::mem::zeroed() };
    action.handler = on_signal as *const () as usize;
    action
}

fn main() {
    let mut old = Action { handler: 5, mask: Set { bits: [1; 16] }, flags: 3, restorer: None };
    // SAFETY: the handler only adds to an atomic, and both structs are C's.
    unsafe {
        println!("{}", sigaction(10, &ours(), &mut old));
        println!("{} {} {}", old.handler, old.flags, old.mask.bits[0]);
        raise(10);
        println!("{}", SEEN.load(Ordering::SeqCst));
        let mut again = old;
        println!("{}", sigaction(10, std::ptr::null(), &mut again));
        println!("{} {}", again.handler == ours().handler, again.mask.bits[0]);
        // SIG_IGN.
        let ignored = Action { handler: 1, ..old };
        sigaction(10, &ignored, std::ptr::null_mut());
        raise(10);
    }
    println!("{}", SEEN.load(Ordering::SeqCst));
    let mut kept = Action { restorer: Some(tick), ..ours() };
    println!("{} {}", kept.restorer.is_some(), ours().restorer.is_none());
    if let Some(f) = kept.restorer {
        f();
    }
    let other: Option<extern "C" fn()> = if kept.flags == 0 { Some(tick) } else { None };
    kept.restorer = None;
    println!("{}", kept.restorer.is_none());
    kept.restorer = other;
    match kept.restorer {
        Some(f) => f(),
        None => println!("none"),
    }
    println!("{}", SEEN.load(Ordering::SeqCst));
}
