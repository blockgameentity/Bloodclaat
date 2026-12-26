//! Method tables a `const fn` fills from lists of addresses in constants, chosen by a flag and handed to C.
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};

type Method = extern "C" fn(*const c_void) -> u32;

struct Table<const N: usize>([*const (); N]);
unsafe impl<const N: usize> Sync for Table<N> {}

#[repr(C)]
struct Object {
    functions: *const *const (),
    refs: AtomicU32,
}

impl Object {
    const fn new<const N: usize>(table: &'static Table<N>) -> Self {
        Object { functions: table.0.as_ptr(), refs: AtomicU32::new(1) }
    }
}

extern "C" fn one(_: *const c_void) -> u32 {
    1
}
extern "C" fn two(_: *const c_void) -> u32 {
    2
}
const KIND: usize = 3;

extern "C" fn missing<const OF: usize, const SLOT: usize>(_: *const c_void) -> u32 {
    OF as u32 * 1000 + 100 + SLOT as u32
}

const METHODS: [(usize, *const ()); 1] = [(1, one as *const ())];
const MORE: [(usize, *const ()); 1] = [(2, two as *const ())];

const fn named<const N: usize>(mut f: [*const (); N]) -> [*const (); N] {
    f[0] = two as *const ();
    f
}

const fn missing_table<const OF: usize, const N: usize>() -> [*const (); N] {
    let all = [missing::<OF, 0> as *const (), missing::<OF, 9> as *const (), missing::<OF, 7> as *const (), missing::<OF, 8> as *const ()];
    assert!(N <= all.len());
    let mut out = [std::ptr::null(); N];
    let mut i = 0;
    while i < N {
        out[i] = all[i];
        i += 1;
    }
    out
}

const fn newer_slot(slot: usize) -> usize {
    if slot >= 2 { slot + 1 } else { slot }
}

const fn list_table(newer: bool) -> [*const (); 4] {
    let mut f = named(missing_table::<KIND, 4>());
    let mut i = 0;
    // The right side of each is out of bounds or not evaluable where the left one decides.
    while i < 2 && [true, true][i] {
        i += 1;
    }
    assert!(i == 2 || [true][i] );
    assert!(!newer || i == 2);
    i = 0;
    while i < METHODS.len() + MORE.len() {
        let (slot, method) = if i < METHODS.len() { METHODS[i] } else { MORE[i - METHODS.len()] };
        f[if newer { newer_slot(slot) } else { slot }] = method;
        i += 1;
    }
    f
}

static LIST: Table<4> = Table(list_table(false));
static NEWER: Table<4> = Table(list_table(true));

fn made(newer: bool) -> *const c_void {
    let object = if newer { Object::new(&NEWER) } else { Object::new(&LIST) };
    Box::into_raw(Box::new(object)).cast()
}

fn call(this: *const c_void, slot: usize) -> u32 {
    let functions = unsafe { (*this.cast::<Object>()).functions };
    let method: Method = unsafe { std::mem::transmute(functions.add(slot).read()) };
    method(this)
}

fn main() {
    for newer in [false, true] {
        let this = made(newer);
        for slot in 0..4 {
            println!("{}", call(this, slot));
        }
        println!("{}", unsafe { &*this.cast::<Object>() }.refs.load(Ordering::SeqCst));
    }
}
