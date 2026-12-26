// A counted object handed in by value, leaked and held as a `NonNull` by a guard that counts it.
use std::collections::VecDeque;
use std::ops::Deref;
use std::ptr::NonNull;
use std::sync::atomic::{AtomicU32, Ordering};

#[derive(PartialEq, Debug)]
enum Value { Pad(u32), Keys(Vec<u16>) }
#[repr(C)]
struct Reading { table: &'static Table, refs: AtomicU32, sequence: u64, value: Value }
#[repr(transparent)]
struct Table([*const (); 1]);
unsafe impl Sync for Table {}
static TABLE: Table = Table([release as *const ()]);

impl Reading { fn kind(&self) -> u32 { match self.value { Value::Pad(_) => 1, Value::Keys(_) => 2 } } }
impl Drop for Reading { fn drop(&mut self) { println!("end {} {:?}", self.sequence, self.value); } }

struct Ref(NonNull<Reading>);
impl Ref {
    fn new(reading: Reading) -> Ref { Ref(NonNull::from(Box::leak(Box::new(reading)))) }
    fn share(&self) -> *const Reading { add_ref(self.0.as_ptr()); self.0.as_ptr() }
}
impl Deref for Ref {
    type Target = Reading;
    fn deref(&self) -> &Reading { unsafe { self.0.as_ref() } }
}
impl Drop for Ref { fn drop(&mut self) { release(self.0.as_ptr()); } }

fn reading<'a>(this: *const Reading) -> &'a Reading { unsafe { &*this } }
extern "C" fn add_ref(this: *const Reading) -> u32 { reading(this).refs.fetch_add(1, Ordering::Relaxed) + 1 }
extern "C" fn release(this: *const Reading) -> u32 {
    let left = reading(this).refs.fetch_sub(1, Ordering::AcqRel) - 1;
    if left == 0 { drop(unsafe { Box::from_raw(this.cast_mut()) }); }
    left
}
#[derive(Default)]
struct Slot { history: VecDeque<Ref> }
impl Slot {
    fn push(&mut self, sequence: u64, value: Value) {
        if self.history.back().is_some_and(|last| last.value == value) { println!("same"); return; }
        self.history.push_back(Ref::new(Reading { table: &TABLE, refs: AtomicU32::new(1), sequence, value }));
        if self.history.len() > 2 { self.history.pop_front(); }
    }
    fn latest(&self) -> Option<&Ref> { self.history.back() }
    fn after(&self, sequence: u64) -> Option<*const Reading> { self.history.iter().find(|r| r.sequence > sequence).map(|r| r.share()) }
}

fn main() {
    let mut slot = Slot::default();
    slot.push(1, Value::Pad(5));
    slot.push(2, Value::Pad(5));
    slot.push(3, Value::Keys(vec![1, 2]));
    let held = slot.latest().map(Ref::share).unwrap();
    slot.push(4, Value::Pad(6));
    slot.push(5, Value::Pad(7));
    println!("{} {}", reading(held).kind(), reading(held).sequence);
    let next = slot.after(4).unwrap();
    println!("{} {:?}", release(next), slot.after(9));
    drop(slot);
    println!("{}", release(held));
}
