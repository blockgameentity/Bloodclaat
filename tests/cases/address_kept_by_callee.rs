//@ gap: RawBorrow
// The function the address is given to keeps it past the call, so it cannot be that of what a caller lent.
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
#[repr(C)]
struct Record { code: u32 }
static LAST: AtomicU64 = AtomicU64::new(0);
fn keep(at: u64) { LAST.store(at, Relaxed) }
fn note(r: &mut Record) { keep(r as *mut Record as u64) }
fn main() {
    let mut r = Record { code: 4 };
    note(&mut r);
    let at = LAST.load(Relaxed) as *const Record;
    println!("{}", unsafe { (*at).code });
}
