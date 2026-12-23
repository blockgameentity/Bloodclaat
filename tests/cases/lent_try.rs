// What `?` answers, lent to a closure parameter, is written without `move`.
use std::ffi::{CStr, CString};


fn owned(s: &[u8]) -> Result<CString, u32> {
    CString::new(s).map_err(|_| 1)
}

fn with<T, F: FnOnce(&CStr) -> Result<T, u32>>(bytes: &[u8], f: F) -> Result<T, u32> {
    f(&owned(bytes)?)
}

fn main() {
    let n = with(b"hello", |c| Ok(c.to_bytes().len()));
    println!("{}", n.unwrap());
}
