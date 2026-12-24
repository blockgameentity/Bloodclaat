//! `copy_nonoverlapping` between a list's elements and memory behind a raw pointer.

struct Send {
    matrix: Vec<f32>,
}

fn fill(src: &[u8], at: *mut u8) {
    // SAFETY: room for `src`.
    unsafe { std::ptr::copy_nonoverlapping(src.as_ptr(), at, src.len()) };
}

fn take(at: *const u8, offset: usize, len: usize) -> Vec<u8> {
    let mut out = vec![0u8; offset + len];
    // SAFETY: `len` bytes each way.
    unsafe { std::ptr::copy_nonoverlapping(at, out.as_mut_ptr().add(offset), len) };
    out
}

fn floats(s: &Send, out: *mut f32) {
    // SAFETY: room for the matrix.
    unsafe { std::ptr::copy_nonoverlapping(s.matrix.as_ptr().add(1), out, s.matrix.len() - 1) };
}

fn last_use(at: *mut u32) {
    let words = vec![7u32, 8, 9];
    // SAFETY: room for three.
    unsafe { at.copy_from_nonoverlapping(words.as_ptr(), 3) };
}

pub fn run() -> String {
    // SAFETY: not zero sized; never freed.
    let mut bytes = unsafe { std::alloc::alloc(std::alloc::Layout::new::<[u8; 4]>()) };
    fill(&[1, 2, 3, 4], bytes);
    let got = take(bytes, 2, 3);
    // SAFETY: as above.
    let room = unsafe { std::alloc::alloc(std::alloc::Layout::new::<[f32; 2]>()) }.cast::<f32>();
    floats(&Send { matrix: vec![0.5, 1.5, 2.5] }, room);
    // SAFETY: as above.
    let words = unsafe { std::alloc::alloc(std::alloc::Layout::new::<[u32; 3]>()) }.cast::<u32>();
    last_use(words);
    // SAFETY: written above.
    unsafe {
        bytes = bytes.add(1);
        format!("{got:?} {} {} {} {}", *bytes, *room, *room.add(1), *words + *words.add(1) + *words.add(2))
    }
}
