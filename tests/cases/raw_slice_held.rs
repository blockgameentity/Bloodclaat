// A slice made by `from_raw_parts_mut` and held: read, written, cut, filled, copied, in place.
use std::alloc::{alloc_zeroed, Layout};
use std::slice;

fn show(p: *const u32) {
    for i in 0..12 {
        print!("{} ", unsafe { *p.add(i) });
    }
    println!();
}

fn main() {
    let p = unsafe { alloc_zeroed(Layout::from_size_align(48, 4).unwrap()) }.cast::<u32>();
    let out = unsafe { slice::from_raw_parts_mut(p, 12) };
    out[0] = 7;
    out[1] += out[0] + 1;
    show(p);
    out[2..5].copy_from_slice(&[3, 4, 5]);
    let tail = &mut out[5..];
    tail[0] = 6;
    tail[1..3].fill(9);
    show(p);
    let (left, right) = out.split_at_mut(6);
    left.copy_from_slice(right);
    show(p);
    println!("{} {} {}", left.len(), right[0], right.is_empty());
    let mut kept = [0u32; 3];
    kept.copy_from_slice(&left[..3]);
    println!("{:?}", kept);
    out[12] = 1;
}
