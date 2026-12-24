// A slice made from a list's own address: a write through it reaches no other list.
use std::slice;

fn main() {
    let mut a = vec![1u32, 2, 3];
    let before = a.clone();
    let s = unsafe { slice::from_raw_parts_mut(a.as_mut_ptr(), 3) };
    s[0] = 9;
    println!("{:?} {:?}", a, before);
    let p = a.as_mut_ptr();
    let after = a.clone();
    let t = unsafe { slice::from_raw_parts_mut(p, 3) };
    t[1] = 8;
    println!("{:?} {:?} {:?}", a, before, after);
}
