// Statics that hold nothing and only serve as handles, told apart by where they are.
use std::ffi::c_void;
static VALID: u8 = 0;
static INVALID: u8 = 0;
static ID: [u8; 4] = [1, 2, 3, 4];
fn handle(of: &'static u8) -> *const c_void { (of as *const u8).cast() }
fn valid(h: *const c_void) -> bool { h == handle(&VALID) }
fn main() { let at = (&raw const ID) as usize; println!("{} {} {}", valid(handle(&VALID)), valid(handle(&INVALID)), unsafe { *(at as *const u8).add(2) }); }
