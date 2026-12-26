//! A title's calls on an object in C memory: the count behind `&*this`, and a method table set later.
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};

type Method = extern "C" fn() -> u32;
#[repr(transparent)]
struct Table<const N: usize>([*const (); N]);
unsafe impl<const N: usize> Sync for Table<N> {}

#[repr(C)]
struct Object {
    table: *const *const (),
    refs: AtomicU32,
}

impl Object {
    fn set_table<const N: usize>(&mut self, table: &'static Table<N>) {
        self.table = table.0.as_ptr();
    }
}

#[repr(C)]
struct List {
    object: Object,
    stamp: AtomicU32,
}

extern "C" fn one() -> u32 {
    1
}
extern "C" fn two() -> u32 {
    2
}
static FIRST: Table<2> = Table([one as *const (), one as *const ()]);
static SECOND: Table<2> = Table([two as *const (), two as *const ()]);

fn table_for(newer: bool) -> Option<&'static Table<2>> {
    if newer { Some(&SECOND) } else { None }
}

fn alive(this: *const Object) -> bool {
    let refs = &unsafe { &*this }.refs;
    refs.fetch_update(Ordering::AcqRel, Ordering::Acquire, |n| (n > 0).then(|| n + 1)).is_ok()
}

fn add_ref(this: *const Object) -> u32 {
    unsafe { &*this }.refs.fetch_add(1, Ordering::Relaxed) + 1
}

fn release(this: *const Object) -> u32 {
    let refs = &unsafe { &*this }.refs;
    let _ = refs.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1));
    refs.load(Ordering::Relaxed)
}

fn reset(this: *const c_void) {
    unsafe { (*this.cast::<List>()).stamp.store(7, Ordering::SeqCst) };
    if let Some(table) = table_for(true) {
        unsafe { (*this.cast::<List>().cast_mut()).object.set_table(table) };
    }
}

fn call(this: *const Object) -> u32 {
    let method: Method = unsafe { std::mem::transmute((*this).table.read()) };
    method()
}

fn main() {
    let list = Box::new(List { object: Object { table: FIRST.0.as_ptr(), refs: AtomicU32::new(1) }, stamp: AtomicU32::new(0) });
    let this: *const c_void = Box::into_raw(list).cast();
    let object: *const Object = this.cast();
    println!("{} {}", add_ref(object), alive(object));
    println!("{} {} {}", release(object), release(object), release(object));
    println!("{} {}", alive(object), call(object));
    reset(this);
    println!("{} {}", call(object), unsafe { (*this.cast::<List>()).stamp.load(Ordering::SeqCst) });
}
