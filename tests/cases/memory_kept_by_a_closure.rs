//@ gap: call to core::slice::raw::from_raw_parts_mut
//! A closure that keeps the address of the slice it is given would write to a copy: every such call is a gap.

fn with(base: *mut u8, f: &mut dyn FnMut(&mut [u8])) {
    let bytes = unsafe { std::slice::from_raw_parts_mut(base, 4) };
    f(bytes);
}

fn main() {
    let mut memory = [1u8; 4];
    let mut kept: *mut u8 = std::ptr::null_mut();
    with(memory.as_mut_ptr(), &mut |b| kept = b.as_mut_ptr());
    unsafe { *kept.add(1) = 7 };
    println!("{memory:?}");
}
