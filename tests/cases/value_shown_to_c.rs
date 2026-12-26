// A generic function that shows C the bytes of what it is lent, numbers and structs, and one that answers them.
use std::ffi::c_void;
#[repr(C)]
#[derive(Debug, Default)]
struct Linger { on: i32, seconds: i32 }
#[derive(Clone, Copy)]
#[repr(C)]
struct Id { a: u32, b: u16, c: u16 }
unsafe extern "C" {
    fn socket(domain: i32, kind: i32, protocol: i32) -> i32;
    fn close(fd: i32) -> i32;
    fn setsockopt(fd: i32, level: i32, name: i32, v: *const c_void, n: u32) -> i32;
    fn getsockopt(fd: i32, level: i32, name: i32, v: *mut c_void, n: *mut u32) -> i32;
}
fn set_raw<T>(fd: i32, name: i32, v: &T) -> i32 {
    unsafe { setsockopt(fd, 1, name, v as *const T as *const c_void, size_of::<T>() as u32) }
}
fn bytes<T: Copy>(value: T) -> Vec<u8> {
    unsafe { std::slice::from_raw_parts((&raw const value).cast::<u8>(), size_of::<T>()) }.to_vec()
}
fn main() {
    let fd = unsafe { socket(2, 1, 0) };
    let keep = 1i32;
    println!("{} {}", set_raw(fd, 13, &Linger { on: 1, seconds: 7 }), set_raw(fd, 9, &keep));
    let mut got = Linger::default();
    let mut alive = 0i32;
    let (mut n, mut m) = (8u32, 4u32);
    unsafe {
        getsockopt(fd, 1, 13, (&raw mut got).cast(), &mut n);
        getsockopt(fd, 1, 9, (&raw mut alive).cast(), &mut m);
        close(fd);
    }
    println!("{got:?} {alive} {n} {m} {keep}");
    println!("{:?} {:?} {:?}", bytes(5u32), bytes(Id { a: 1, b: 2, c: 3 }), bytes(-1i64));
}
