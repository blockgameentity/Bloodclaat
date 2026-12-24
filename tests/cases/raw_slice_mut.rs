// `from_raw_parts_mut` handed to a function, or written by `copy_from_slice`.
use std::alloc::{alloc_zeroed, Layout};
use std::slice;

fn fill(out: &mut [u8], from: u8) {
    for (i, b) in out.iter_mut().enumerate() {
        *b = from + i as u8;
    }
}

fn words(out: &mut [u32]) -> Result<(), u32> {
    out[0] += 5;
    Err(out[1])
}

fn show(p: *const u8) {
    for i in 0..8 {
        print!("{} ", unsafe { *p.add(i) });
    }
    println!();
}

fn relay(p: *mut u32) -> Result<(), u32> {
    let two = unsafe { slice::from_raw_parts_mut(p, 2) };
    words(two)?;
    Ok(())
}

fn main() {
    let p = unsafe { alloc_zeroed(Layout::from_size_align(8, 4).unwrap()) };
    fill(unsafe { slice::from_raw_parts_mut(p.add(1), 3) }, 10);
    show(p);
    let rest = unsafe { slice::from_raw_parts_mut(p.add(4), 4) };
    fill(rest, 20);
    show(p);
    unsafe { slice::from_raw_parts_mut(p, 2) }.copy_from_slice(&[7, 8]);
    show(p);
    println!("{:?}", relay(p.cast()));
    show(p);
}
