//! Tables a `const fn` builds by patching another with a list of structs, where a slot is found by a `const fn` that may have none.
use std::ffi::c_void;

type Method = extern "C" fn() -> u32;
struct Table<const N: usize>([*const (); N]);
unsafe impl<const N: usize> Sync for Table<N> {}

struct Hook {
    slot: usize,
    counted: *const (),
    free: *const (),
}

macro_rules! hooks {
    ($($slot:literal $name:ident $number:literal;)*) => {
        mod counted { $(pub(super) extern "C" fn $name() -> u32 { $number })* }
        mod free { $(pub(super) extern "C" fn $name() -> u32 { $number + 100 })* }
        const HOOKS: &[Hook] = &[$(Hook { slot: $slot, counted: counted::$name as *const (), free: free::$name as *const () },)*];
    };
}

hooks! {
    0 draw 1;
    2 copy 2;
    5 sync 3;
}

extern "C" fn none() -> u32 {
    9
}
extern "C" fn close() -> u32 {
    7
}
const PAIRS: [(usize, *const ()); 1] = [(1, close as *const ())];

/// Slot 0 exists, and as slot 0; slot 5 is only there when newer.
const fn place(slot: usize, newer: bool) -> Option<usize> {
    if slot >= 4 {
        if newer { Some(slot) } else { None }
    } else {
        Some(slot)
    }
}

const fn table(newer: bool, free: bool) -> [*const (); 6] {
    let mut f = [none as *const (); 6];
    let mut i = 0;
    while i < PAIRS.len() {
        f[PAIRS[i].0] = PAIRS[i].1;
        i += 1;
    }
    let mut i = 0;
    while i < HOOKS.len() {
        let hook = &HOOKS[i];
        if let Some(at) = place(hook.slot, newer) {
            f[at] = if free { hook.free } else { hook.counted };
        }
        i += 1;
    }
    if let Some(_) = place(3, newer) {
        f[3] = close as *const ();
    }
    f
}

static COUNTED: Table<6> = Table(table(false, false));
static FREE_NEWER: Table<6> = Table(table(true, true));

fn call(table: &'static Table<6>, slot: usize) -> u32 {
    let method: Method = unsafe { std::mem::transmute(table.0[slot]) };
    method()
}

fn main() {
    for slot in 0..6 {
        println!("{slot}: {} {}", call(&COUNTED, slot), call(&FREE_NEWER, slot));
    }
    let _ = std::ptr::null::<c_void>();
}
