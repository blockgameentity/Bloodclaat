//! COM objects that are statics, of a struct that is also boxed and made raw while the program runs:
//! the statics are C data at their address, and the boxed ones lie in memory with the same layout.
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};

type Method = extern "C" fn(*const c_void) -> u32;

#[repr(transparent)]
struct Table<const N: usize>([*const (); N]);
unsafe impl<const N: usize> Sync for Table<N> {}

#[repr(C)]
struct Object {
    functions: *const *const (),
    bits: u32,
    refs: AtomicU32,
}
unsafe impl Sync for Object {}

impl Object {
    const fn new<const N: usize>(table: &'static Table<N>) -> Self {
        Object { functions: table.0.as_ptr(), bits: 7, refs: AtomicU32::new(0) }
    }
}

#[repr(C)]
struct Device {
    object: Object,
    address: u64,
    out_of_line: [u32; 4],
}

extern "C" fn add_ref(this: *const c_void) -> u32 {
    unsafe { &*this.cast::<Object>() }.refs.fetch_add(1, Ordering::Relaxed) + 1
}

extern "C" fn bits(this: *const c_void) -> u32 {
    unsafe { &*this.cast::<Object>() }.bits
}

const fn table<const N: usize>() -> [*const (); N] {
    let all = [add_ref as *const (), bits as *const ()];
    let mut out = [std::ptr::null(); N];
    let mut i = 0;
    while i < N {
        out[i] = all[i];
        i += 1;
    }
    out
}

static FUNCTIONS: Table<2> = Table(table::<2>());

static DEVICE: Device = Device { object: Object::new(&FUNCTIONS), address: 0, out_of_line: [1, 0, 0, 0] };

static ADAPTER: Object = Object::new(&FUNCTIONS);

fn device() -> *const c_void {
    (&raw const DEVICE).cast()
}

fn adapter() -> *const c_void {
    &ADAPTER as *const Object as *const c_void
}

fn hand_out(o: Object) -> *const c_void {
    Box::into_raw(Box::new(o)).cast_const().cast()
}

fn call(this: *const c_void, slot: usize) -> u32 {
    let functions = unsafe { (*this.cast::<Object>()).functions };
    let method: Method = unsafe { std::mem::transmute(functions.add(slot).read()) };
    method(this)
}

fn main() {
    for this in [device(), adapter(), device()] {
        println!("{} {} {}", call(this, 0), call(this, 0), call(this, 1));
    }
    println!("{}", device() == adapter());
    let functions = unsafe { (*adapter().cast::<Object>()).functions };
    let made = hand_out(Object { functions, bits: 9, refs: AtomicU32::new(5) });
    println!("{} {} {}", call(made, 0), call(made, 0), call(made, 1));
    println!("{}", made == adapter());
    unsafe { drop(Box::from_raw(made.cast_mut().cast::<Object>())) };
}
