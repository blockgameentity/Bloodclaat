//@ gap: read_only: address of a list's elements
//@ gap: borrowed: address of a list's elements
// A guard that only reads has a copy of the list, whose address is another.
use std::cell::RefCell;
use std::sync::RwLock;
fn read_only(s: &RwLock<Vec<u8>>, out: *mut *const u8) {
    unsafe { *out = s.read().unwrap().as_ptr() };
}
fn borrowed(s: &RefCell<Vec<u16>>, out: *mut *const u16) {
    unsafe { *out = s.borrow().as_ptr() };
}
fn main() {
    let mut p = [std::ptr::null(); 1];
    read_only(&RwLock::new(vec![1]), p.as_mut_ptr());
    let mut q = [std::ptr::null(); 1];
    borrowed(&RefCell::new(vec![1]), q.as_mut_ptr());
    println!("asked");
}
