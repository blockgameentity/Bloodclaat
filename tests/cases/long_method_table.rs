//! Method tables of 120 slots that a `const fn` fills in a loop over a constant list of 100 methods.
use std::ffi::c_void;

type Method = extern "C" fn(*const c_void) -> u32;

#[repr(transparent)]
struct Table<const N: usize>([*const (); N]);
unsafe impl<const N: usize> Sync for Table<N> {}

#[repr(C)]
struct Object {
    functions: *const *const (),
    kind: u32,
}

impl Object {
    const fn new<const N: usize>(table: &'static Table<N>, kind: u32) -> Self {
        Object { functions: table.0.as_ptr(), kind }
    }

    fn set_table<const N: usize>(&mut self, table: &'static Table<N>) {
        self.functions = table.0.as_ptr();
    }
}

extern "C" fn missing(_: *const c_void) -> u32 {
    1000
}
extern "C" fn method<const SLOT: usize>(_: *const c_void) -> u32 {
    SLOT as u32
}
extern "C" fn hook(_: *const c_void) -> u32 {
    2000
}

macro_rules! methods {
    ($($n:literal)*) => { [$(($n, method::<$n> as *const ())),*] };
}

const METHODS: [(usize, *const ()); 100] = methods!(
    0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19
    20 21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36 37 38 39
    40 41 42 43 44 45 46 47 48 49 50 51 52 53 54 55 56 57 58 59
    60 61 62 63 64 65 66 67 68 69 70 71 72 73 74 75 76 77 78 79
    80 81 82 83 84 85 86 87 88 89 90 91 92 93 94 95 96 97 98 99
);

struct Hook {
    slot: usize,
    to: *const (),
}

const HOOKS: [Hook; 2] = [Hook { slot: 3, to: hook as *const () }, Hook { slot: 110, to: hook as *const () }];

const fn place(slot: usize, newer: bool) -> Option<usize> {
    if slot >= 100 {
        if newer { Some(slot) } else { None }
    } else if newer && slot >= 59 {
        Some(slot + 2)
    } else {
        Some(slot)
    }
}

const fn list_table(newer: bool) -> [*const (); 120] {
    let mut f = [missing as *const (); 120];
    let mut i = 0;
    while i < METHODS.len() {
        let (slot, method) = METHODS[i];
        f[if newer && slot >= 59 { slot + 2 } else { slot }] = method;
        i += 1;
    }
    f
}

const fn hooked(newer: bool) -> [*const (); 120] {
    let mut f = list_table(newer);
    let mut i = 0;
    while i < HOOKS.len() {
        let hook = &HOOKS[i];
        if let Some(at) = place(hook.slot, newer) {
            f[at] = hook.to;
        }
        i += 1;
    }
    f
}

static LIST: Table<120> = Table(list_table(false));
static NEWER: Table<120> = Table(list_table(true));
static HOOKED: Table<120> = Table(hooked(false));
static HOOKED_NEWER: Table<120> = Table(hooked(true));

fn boxed(newer: bool) -> *const c_void {
    let mut object = Box::new(match newer {
        true => Object::new(&NEWER, 1),
        false => Object::new(&LIST, 0),
    });
    if let Some(table) = table_for(newer, false) {
        object.kind += 10;
        object.set_table(table);
    }
    Box::into_raw(object).cast()
}

fn table_for(on: bool, newer: bool) -> Option<&'static Table<120>> {
    if !on {
        return None;
    }
    Some(if newer { &HOOKED_NEWER } else { &HOOKED })
}

fn call(this: *const c_void, slot: usize) -> u32 {
    let functions = unsafe { (*this.cast::<Object>()).functions };
    let method: Method = unsafe { std::mem::transmute(functions.add(slot).read()) };
    method(this)
}

fn main() {
    for newer in [false, true] {
        let object = boxed(newer);
        println!("{}", unsafe { (*object.cast::<Object>()).kind });
        for slot in [0, 3, 58, 59, 60, 61, 99, 101, 110] {
            println!("{slot}: {}", call(object, slot));
        }
        println!("{}", table_for(false, newer).is_none());
        if let Some(table) = table_for(true, newer) {
            let hooked: *const c_void = Box::into_raw(Box::new(Object::new(table, 2))).cast();
            for slot in [3, 4, 61, 110] {
                println!("hooked {slot}: {}", call(hooked, slot));
            }
        }
    }
}
