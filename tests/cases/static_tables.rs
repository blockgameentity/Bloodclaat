// Statics of function pointers, and of pointers to other statics, whose address is kept and called
// through, as the tables of COM objects are.
use std::ffi::{c_char, c_void};

struct Vtbl<const N: usize>([*const (); N]);
unsafe impl<const N: usize> Sync for Vtbl<N> {}

extern "C" fn one(x: u32) -> u32 {
    x + 1
}
extern "win64" fn two(x: u32) -> u32 {
    x * 2
}

static VOICE: Vtbl<3> = Vtbl([one as *const (), one as *const (), one as *const ()]);
static WIDE: Vtbl<1> = Vtbl([two as *const ()]);


#[repr(C)]
pub struct Conv {
    decimal_point: *const c_char,
    grouping: *const c_char,
    digits: i8,
}
unsafe impl Sync for Conv {}

static CONV: Conv = Conv { decimal_point: c",".as_ptr(), grouping: c"\x03".as_ptr(), digits: 3 };

struct User;
static USER: User = User;

fn voice() -> *const c_void {
    &VOICE as *const _ as *const c_void
}

unsafe fn call(table: *const c_void, n: usize, x: u32) -> u32 {
    unsafe {
        let entries = table as *const *const ();
        let f: extern "C" fn(u32) -> u32 = std::mem::transmute(*entries.add(n));
        f(x)
    }
}

fn main() {
    let v = voice();
    let w = &WIDE as *const _ as *const *const ();
    unsafe {
        let f: extern "win64" fn(u32) -> u32 = std::mem::transmute(*w);
        println!("{}", f(21));
    }
    unsafe {
        println!("{} {} {}", call(v, 0, 5), call(v, 1, 5), call(v, 2, 5));
    }
    let conv = &CONV as *const Conv as *const *const c_char;
    unsafe {
        println!("{} {}", *(*conv), *(*conv.add(1)));
    }
    println!("{}", &USER as *const User == &USER as *const User);
}
