// A static in a circle of statics that also points at a C structure in one, as a Wayland interface
// does at its `wl_interface`.

#![allow(non_upper_case_globals)]

use std::ffi::{c_char, c_int, CStr};

#[repr(C)]
struct Raw {
    name: *const c_char,
    version: c_int,
    next: *const Raw,
}

struct Shared<T>(T);

unsafe impl<T> Sync for Shared<T> {}
unsafe impl Sync for Raw {}

static first_c: Raw =
    Raw { name: b"first\0" as *const u8 as *const c_char, version: 1, next: &second_c as *const Raw };

static second_c: Raw =
    Raw { name: b"second\0" as *const u8 as *const c_char, version: 2, next: &first_c as *const Raw };

struct Interface {
    name: &'static str,
    other: Option<&'static Interface>,
    c_ptr: Option<&'static Raw>,
}

static FIRST: Interface = Interface { name: "First", other: Some(&SECOND), c_ptr: Some(unsafe { &first_c }) };
static SECOND: Interface = Interface { name: "Second", other: Some(&FIRST), c_ptr: Some(&second_c) };
static NEITHER: Interface = Interface { name: "Neither", other: None, c_ptr: None };

unsafe extern "C" {
    fn strlen(s: *const c_char) -> usize;
}

fn show(interface: &'static Interface) {
    println!("{}", interface.name);
    if let Some(other) = interface.other {
        println!("  other {}", other.name);
    }
    match interface.c_ptr {
        Some(raw) => {
            let raw = raw as *const Raw;
            let name = unsafe { CStr::from_ptr((*raw).name) };
            let next = unsafe { (*raw).next };
            println!("  c {:?} {} {}", name, unsafe { (*raw).version }, unsafe { strlen((*next).name) });
        }
        None => println!("  no c"),
    }
}

fn main() {
    show(&FIRST);
    show(&SECOND);
    show(&NEITHER);
}
