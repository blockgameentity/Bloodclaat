//! A list of results as `getaddrinfo` gives them: each entry begins with the struct the caller sees, which points into the entry.
use std::ffi::{c_char, CStr, CString};

#[repr(C)]
struct AddrInfo {
    flags: i32,
    family: i32,
    addr_len: usize,
    canonical: *mut c_char,
    addr: *mut u8,
    next: *mut AddrInfo,
}

#[repr(C)]
struct Entry {
    info: AddrInfo,
    addr: [u8; 28],
    canonical: Option<CString>,
}

fn look_up(sizes: &[usize], name: Option<&str>, out: *mut *mut AddrInfo) -> i32 {
    let mut head: *mut AddrInfo = std::ptr::null_mut();
    for n in sizes.iter().rev() {
        let bytes: Vec<u8> = (0..*n as u8).map(|i| i * 3 + *n as u8).collect();
        let mut e = Box::new(Entry {
            info: AddrInfo { flags: 0, family: if *n > 16 { 23 } else { 2 }, addr_len: bytes.len(), canonical: std::ptr::null_mut(), addr: std::ptr::null_mut(), next: head },
            addr: [0; 28],
            canonical: None,
        });
        e.addr[..bytes.len()].copy_from_slice(&bytes);
        e.info.addr = e.addr.as_mut_ptr();
        head = Box::into_raw(e).cast();
    }
    if head.is_null() {
        return 11001;
    }
    if let Some(name) = name {
        let first = unsafe { &mut *(head as *mut Entry) };
        let name = CString::new(name).unwrap_or_default();
        first.info.canonical = name.as_ptr() as *mut c_char;
        first.canonical = Some(name);
    }
    unsafe { *out = head };
    0
}

fn free(mut info: *mut AddrInfo) -> u32 {
    let mut freed = 0;
    while !info.is_null() {
        let e = unsafe { Box::from_raw(info as *mut Entry) };
        info = e.info.next;
        freed += 1;
    }
    freed
}

fn main() {
    let given: *mut *mut AddrInfo = Box::into_raw(Box::new(std::ptr::null_mut()));
    println!("{}", look_up(&[], None, given));
    println!("{}", look_up(&[16, 28, 4], Some("host.example"), given));
    let list = unsafe { *Box::from_raw(given) };
    let mut at = list;
    while !at.is_null() {
        let info = unsafe { &*at };
        let bytes = unsafe { std::slice::from_raw_parts(info.addr, info.addr_len) };
        let name = if info.canonical.is_null() { String::new() } else { unsafe { CStr::from_ptr(info.canonical) }.to_string_lossy().into_owned() };
        println!("{} {} {:?} {name}", info.flags, info.family, bytes);
        at = info.next;
    }
    unsafe {
        (*list.cast::<Entry>()).addr[1..4].copy_from_slice(&[7, 8, 9]);
        (*list.cast::<Entry>()).addr[14..].fill(1);
        println!("{:?}", (*list.cast::<Entry>()).addr);
    }
    println!("{}", free(list));
}
