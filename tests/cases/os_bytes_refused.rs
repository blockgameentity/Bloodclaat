//! A name that is not UTF-8 has no `str`: the program stops where it is made, before anything is
//! written under it. Rust goes on there.
//@ blood-panics
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;

fn main() {
    println!("before");
    let name = OsStr::from_bytes(b"caf\xe9");
    println!("{}", name.len());
}
