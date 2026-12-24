use std::ffi::{CStr, CString};

#[derive(Debug)]
struct Entry {
    name: CString,
}

fn main() {
    let raw: &CStr = CStr::from_bytes_with_nul(b"a b\t\n\r\"'\\\x01\x7f\xff\xc3\xa9\0").unwrap();
    println!("{:?}", raw);
    println!("{:>30?}|", c"hi");
    println!("{:?}", Entry { name: CString::new("x\x1b[0m").unwrap() });
    println!("{:#?}", Entry { name: CString::new("").unwrap() });
}
