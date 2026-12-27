//! A slice made from an address, lent to functions that work through its address: in a local that moves on, handed to
//! another function, and by its low bits.
use std::alloc::{alloc_zeroed, Layout};
use std::slice;

struct Buffer {
    base: *mut u8,
    size: usize,
}

impl Buffer {
    unsafe fn bytes_mut(&self, at: usize, len: usize) -> Option<&mut [u8]> {
        if at + len > self.size {
            return None;
        }
        Some(unsafe { slice::from_raw_parts_mut(self.base.add(at), len) })
    }
}

/// Eight bytes at a time once the place is aligned.
unsafe fn copy_wide(mut dst: *mut u8, mut src: *const u8, mut len: usize) {
    let mis = (dst as usize) & 7;
    if mis != 0 {
        let head = (8 - mis).min(len);
        unsafe { std::ptr::copy_nonoverlapping(src, dst, head) };
        dst = unsafe { dst.add(head) };
        src = unsafe { src.add(head) };
        len -= head;
    }
    while len >= 8 {
        unsafe {
            let v = src.cast::<u64>().read_unaligned();
            dst.cast::<u64>().write(v);
            dst = dst.add(8);
            src = src.add(8);
        }
        len -= 8;
    }
    if len > 0 {
        unsafe { std::ptr::copy_nonoverlapping(src, dst, len) };
    }
}

fn copy_fast(dst: &mut [u8], src: &[u8]) {
    assert_eq!(dst.len(), src.len(), "length mismatch");
    unsafe { copy_wide(dst.as_mut_ptr(), src.as_ptr(), dst.len()) };
}

fn copy_rows(rows: usize, src: &[u8], dst: &mut [u8]) -> Option<()> {
    if dst.len() < rows * 12 {
        return None;
    }
    for r in 0..rows {
        copy_fast(&mut dst[r * 12..r * 12 + 11], src.get(r * 11..r * 11 + 11)?);
    }
    Some(())
}

fn mark(out: &mut [u8]) {
    let p = out.as_mut_ptr();
    let last = unsafe { p.add(out.len() - 1) };
    unsafe {
        *last = 77;
        *p += 1;
    }
}

fn upload(b: &Buffer, plans: &[(usize, usize)], src: &[u8]) -> Result<(), String> {
    let written = (|| {
        for &(at, rows) in plans {
            let dst = unsafe { b.bytes_mut(at, rows * 12) }.ok_or_else(|| "outside".to_owned())?;
            copy_rows(rows, src, dst).ok_or_else(|| "shorter than its rows".to_owned())?;
        }
        Ok::<(), String>(())
    })();
    written.and_then(|()| {
        mark(unsafe { b.bytes_mut(0, b.size) }.ok_or_else(|| "none".to_owned())?);
        Ok(())
    })
}

fn main() {
    let base = unsafe { alloc_zeroed(Layout::from_size_align(80, 8).unwrap()) };
    let b = Buffer { base, size: 80 };
    let src: Vec<u8> = (1..=40).collect();
    for plans in [&[(3, 2), (30, 3)][..], &[(70, 1)], &[(0, 4)], &[(8, 1)]] {
        println!("{:?}", upload(&b, plans, &src));
        println!("{:?}", unsafe { b.bytes_mut(0, 80) }.map(|s| s.to_vec()));
    }
    let at = unsafe { b.bytes_mut(8, 2) }.map(|s| s.as_mut_ptr());
    println!("{:?} {}", at.map(|p| p as usize - base as usize), unsafe { b.bytes_mut(79, 2) }.map(|s| s.as_mut_ptr()).is_none());
    let Some(first) = unsafe { b.bytes_mut(8, 2) }.map(|s| s.as_mut_ptr()) else { return };
    println!("{}", unsafe { *first });
}
