//! COM objects that are statics with a name: a method table's address and a `&str` after it, handed
//! out as a pointer, called through, and the name read back through that pointer.
use std::ffi::c_void;

#[repr(C)]
struct Object {
    vtable: *const *const (),
    area: &'static str,
}
unsafe impl Sync for Object {}

impl Object {
    const fn new<const N: usize>(area: &'static str, methods: &'static Methods<N>) -> Object {
        Object { vtable: methods.0.as_ptr(), area }
    }
}

struct Methods<const N: usize>([*const (); N]);
unsafe impl<const N: usize> Sync for Methods<N> {}

extern "C" fn one(_: *const Object) -> u32 {
    1
}

extern "C" fn named(this: *const Object) -> u32 {
    let area = unsafe { (*this).area };
    area.len() as u32
}

static METHODS: Methods<2> = Methods([one as *const (), named as *const ()]);
static USER: Object = Object::new("user", &METHODS);
static STORE: Object = Object::new("the \"store\"\tété", &METHODS);

fn user() -> *const c_void {
    (&raw const USER).cast()
}

fn store() -> *const c_void {
    &STORE as *const Object as *const c_void
}

fn call(this: *const c_void, slot: usize) -> u32 {
    // The table is the first word, as title code reads it.
    let vtable = unsafe { this.cast::<*const *const ()>().read() };
    let method: extern "C" fn(*const Object) -> u32 = unsafe { std::mem::transmute(vtable.add(slot).read()) };
    method(this.cast())
}

fn main() {
    for this in [user(), store(), user()] {
        println!("{} {} {}", call(this, 0), call(this, 1), unsafe { (*this.cast::<Object>()).area });
    }
    println!("{} {}", user() == user(), user() == store());
}
