//! `extern` blocks, C-ABI functions, function pointers in both directions and C integer types.

use std::ffi::{c_int, c_longlong, c_uint, c_ulonglong};

unsafe extern "C" {
    pub fn abs(x: c_int) -> c_int;
    pub safe fn llabs(x: c_longlong) -> c_longlong;
    /// A linker name that differs from the Rust one.
    #[link_name = "toupper"]
    pub fn upper(x: c_int) -> c_int;
    pub fn srand(seed: c_uint);
    pub fn rand() -> c_int;
}

#[link(name = "m")]
unsafe extern "C" {
    pub safe fn cbrt(x: f64) -> f64;
    pub safe fn ldexpf(x: f32, n: c_int) -> f32;
}

/// Exported under its own name, so the declaration below reaches it through C.
#[unsafe(no_mangle)]
pub extern "C" fn c_abi_case_weigh(a: u8, b: i16, c: u32, d: u64, e: i8, f: bool, g: f32, h: f64) -> u64 {
    let flag: u64 = if f { 1_000 } else { 0 };
    a as u64 + (b as i64 as u64) + c as u64 * 3 + d * 5 + (e as i64 as u64) * 7 + flag + g as u64 * 11 + h as u64 * 13
}

mod declared {
    unsafe extern "C" {
        pub safe fn c_abi_case_weigh(a: u8, b: i16, c: u32, d: u64, e: i8, f: bool, g: f32, h: f64) -> u64;
    }
}

pub extern "win64" fn six(a: u64, b: u64, c: u64, d: u64, e: u64, f: u64) -> u64 {
    a + b * 10 + c * 100 + d * 1_000 + e * 10_000 + f * 100_000
}

pub extern "system" fn negate(x: i32) -> i32 {
    0i32.wrapping_sub(x)
}

#[derive(Clone, Copy)]
pub struct Table {
    pub wide: extern "win64" fn(u64, u64, u64, u64, u64, u64) -> u64,
    pub unary: unsafe extern "system" fn(i32) -> i32,
    pub library: unsafe extern "C" fn(c_int) -> c_int,
}

/// Reaches C only through a callee, so it needs what the callee needs.
pub fn through(table: Table, x: i32) -> i32 {
    unsafe { (table.library)((table.unary)(x)) }
}

pub fn run() -> String {
    let table = Table { wide: six, unary: negate, library: abs };
    let same = table;
    let address = same.wide as usize;
    let back: extern "win64" fn(u64, u64, u64, u64, u64, u64) -> u64 = unsafe { std::mem::transmute(address) };
    let big: c_ulonglong = 1 << 40;
    let mut out = String::new();
    out.push_str(&format!("{} {}\n", unsafe { abs(-41) }, llabs(-(1 << 40))));
    let (root, scaled) = (cbrt(27.0), ldexpf(0.75, 4));
    out.push_str(&format!("{} {} {}\n", unsafe { upper('q' as c_int) }, (root - 3.0).abs() < 1e-9, scaled == 12.0));
    out.push_str(&format!("{}\n", declared::c_abi_case_weigh(200, -2, 4_000_000_000, big, -1, true, 2.5, 9.75)));
    out.push_str(&format!("{} {}\n", (table.wide)(1, 2, 3, 4, 5, 6), back(6, 5, 4, 3, 2, 1)));
    out.push_str(&format!("{} {} {}\n", through(table, 17), through(table, i32::MIN + 1), unsafe { (table.unary)(i32::MIN) }));
    unsafe { srand(7) };
    let first = unsafe { rand() };
    unsafe { srand(7) };
    out.push_str(&format!("{}\n", first == unsafe { rand() }));
    out
}
