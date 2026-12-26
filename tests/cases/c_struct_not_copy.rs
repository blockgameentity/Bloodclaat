//! `repr(C)` structs without `Copy` that C reads and fills: through a variadic call, a loop, a nested one and a reference parameter.
use std::ffi::{c_char, c_int, c_long, c_void};

/// `struct timespec`, moved and never copied.
#[repr(C)]
#[derive(Default)]
struct Time {
    seconds: i64,
    nanos: c_long,
}

#[repr(C)]
struct Window {
    rows: u16,
    columns: u16,
    pixels: [u16; 2],
}

#[repr(C)]
#[derive(Debug)]
struct Pair {
    first: Inner,
    second: *const c_void,
    rest: [u32; 3],
}

#[repr(C)]
#[derive(Debug)]
struct Inner {
    small: u8,
    wide: u64,
}

/// As `siginfo_t` has it.
#[repr(C, align(8))]
struct Info {
    signal: c_int,
    error: c_int,
    code: c_int,
    pad: [c_int; 29],
}

unsafe extern "C" {
    fn clock_getres(clock: c_int, to: *mut Time) -> c_int;
    fn ioctl(fd: c_int, request: u64, ...) -> c_int;
    fn memset(to: *mut c_void, byte: c_int, n: usize) -> *mut c_void;
    fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
    fn snprintf(to: *mut c_char, n: usize, format: *const c_char, ...) -> c_int;
    fn waitid(kind: c_int, id: u32, info: *mut Info, flags: c_int) -> c_int;
}

fn wipe(t: &mut Time, byte: i32) {
    // SAFETY: the struct's own bytes.
    unsafe { memset((t as *mut Time).cast(), byte, size_of::<Time>()) };
}

fn main() {
    let mut t = Time { seconds: 7, nanos: 7 };
    // SAFETY: room for one.
    let failed = unsafe { clock_getres(1, &mut t) };
    println!("{failed} {} {}", t.seconds, t.nanos > 0);
    wipe(&mut t, 1);
    println!("{:x} {:x}", t.seconds, t.nanos);

    // Not a terminal: C is given the struct and leaves it.
    let mut w = Window { rows: 1, columns: 2, pixels: [3, 4] };
    let mut turns = 0;
    loop {
        // SAFETY: TIOCGWINSZ fills one `struct winsize`.
        let answer = unsafe { ioctl(-1, 0x5413, &mut w as *mut Window) };
        w.rows += 1;
        turns += 1;
        if answer == 0 || turns == 3 {
            break;
        }
    }
    println!("{} {} {:?}", w.rows, w.columns, w.pixels);

    let mut p = Pair { first: Inner { small: 1, wide: 2 }, second: std::ptr::null(), rest: [5, 6, 7] };
    // SAFETY: the first 20 bytes: the inner struct, and half of the pointer.
    unsafe { memset((&mut p as *mut Pair).cast(), 3, 20) };
    println!("{:?} {:?} {:?}", p.first, p.second, p.rest);
    let q = Time::default();
    // SAFETY: both hold 16 bytes.
    println!("{}", unsafe { memcmp((&q as *const Time).cast(), (&Time { seconds: 0, nanos: 0 } as *const Time).cast(), 16) });

    let mut text = [0u8; 8];
    // SAFETY: room for 8, and one number for the one `%ld`.
    let n = unsafe { snprintf(text.as_mut_ptr().cast(), 8, c"%ld".as_ptr(), t.nanos & 0xff) };
    println!("{n} {:?}", &text[..2]);

    let mut info = Info { signal: 9, error: 9, code: 9, pad: [9; 29] };
    // SAFETY: room for one; there is no child to wait for.
    let answer = unsafe { waitid(0, 0, &mut info, 4) };
    println!("{answer} {} {} {} {}", info.signal, info.error, info.code, info.pad[28]);
}
