const NAMES: [u32; 3] = [100, 200, 300];

extern "system" fn missing<const KIND: usize, const SLOT: usize>() -> u32 {
    NAMES[KIND] + SLOT as u32
}

macro_rules! missing {
    ($kind:ident; $($slot:literal)*) => { [$(missing::<$kind, $slot> as *const ()),*] };
}

const fn missing_table<const KIND: usize, const N: usize>() -> [*const (); N] {
    let all = missing!(KIND; 0 1 2 3);
    assert!(N <= all.len());
    let mut table = [std::ptr::null(); N];
    let mut i = 0;
    while i < N {
        table[i] = all[i];
        i += 1;
    }
    table
}

fn call(p: *const ()) -> u32 {
    let f: extern "system" fn() -> u32 = unsafe { core::mem::transmute(p) };
    f()
}

struct Vtable {
    first: extern "system" fn() -> u32,
}

pub fn run() -> String {
    let mut out = String::new();
    for p in missing_table::<0, 3>() {
        out += &format!("{} ", call(p));
    }
    for p in missing_table::<2, 4>() {
        out += &format!("{} ", call(p));
    }
    let v = Vtable { first: missing::<1, 7> };
    out += &format!("{}", (v.first)());
    out
}
