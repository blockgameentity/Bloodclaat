//! Reading and writing allocated memory through raw pointers.
use std::alloc::{Layout, alloc, alloc_zeroed, dealloc, realloc};
use std::ptr;

fn sum(mut p: *const u32, n: usize) -> u32 {
    let end = p.wrapping_add(n);
    let mut total = 0u32;
    while p < end {
        total = total.wrapping_add(unsafe { *p });
        p = p.wrapping_add(1);
    }
    total
}

fn step(n: &mut u32) -> u32 {
    *n += 1;
    *n
}

pub fn run() -> String {
    let mut out = String::new();
    unsafe {
        let words = Layout::new::<[u32; 3]>();
        let w = alloc(words).cast::<u32>();
        w.write(3);
        *w.add(1) = 5;
        ptr::write(w.add(2), u32::MAX);
        out.push_str(&format!("{} {} {}\n", sum(w, 3), words.size(), words.align()));
        dealloc(w.cast::<u8>(), words);

        let eight = Layout::from_size_align_unchecked(8, 4);
        let p = alloc_zeroed(eight);
        out.push_str(&format!("{} {}\n", p.is_null(), p.cast::<u32>().read()));
        p.cast::<u32>().write_unaligned(0x0403_0201);
        p.add(4).cast::<u32>().write(0x0807_0605);
        out.push_str(&format!("{}\n", p.add(3).cast::<u32>().read_unaligned()));
        let mut n = 0u32;
        *p = 100;
        *p.add(1) += 40;
        *p.add(step(&mut n) as usize) = step(&mut n) as u8;
        out.push_str(&format!("{} {} {} {}\n", p.read(), *p.add(1), *p.add(2), n));
        ptr::copy(p, p.wrapping_add(2), 4);
        out.push_str(&format!("{} {} {}\n", *p.add(2), *p.add(3), *p.add(5)));
        let q = realloc(p, eight, 32);
        ptr::copy_nonoverlapping(q, q.add(8), 3);
        q.add(11).write_bytes(9, 2);
        out.push_str(&format!("{} {} {}\n", *q.add(8), *q.add(11), q.add(8).cast::<u16>().read()));
        dealloc(q, Layout::from_size_align_unchecked(32, 4));
    }
    out
}
