//@ gap: the address of a field that lies after Entry.state, whose size in Rust is not known
//@ gap: Entry.state, before once, told
//@ gap: size not known: 2 fields
// A field that C finds by its place, behind one that C cannot hold and whose size only rustc knows.
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

enum State { Named(String), Counted(u64, u64) }

#[repr(C)]
struct Entry { value: AtomicU64, state: State, once: OnceLock<String>, told: AtomicU64 }

type This = *const Entry;

fn entry<'a>(this: This) -> &'a Entry { unsafe { &*this } }

fn main() {
    let this: This = Box::into_raw(Box::new(Entry { value: AtomicU64::new(1), state: State::Counted(2, 3), once: OnceLock::new(), told: AtomicU64::new(4) }));
    let near = &raw const entry(this).value;
    let far = &raw const entry(this).told;
    println!("{}", unsafe { far.cast::<u64>().read() + near.cast::<u64>().read() });
    match &entry(this).state { State::Named(s) => println!("{s}"), State::Counted(a, b) => println!("{a} {b}") }
    println!("{} {:?}", entry(this).told.load(Ordering::Relaxed), entry(this).once.get());
    drop(unsafe { Box::from_raw(this.cast_mut()) });
}
