// The address of a borrowed list, or of one a pattern names, given to a C function and no further,
// in a function that keeps a pointer elsewhere.
struct Out {
    last: *mut u8,
}

unsafe extern "C" {
    fn memcpy(to: *mut u8, from: *const u8, count: usize) -> *mut u8;
    fn strnlen(text: *const u8, most: usize) -> usize;
}

fn copy(out: &mut Out, to: &mut [u8], from: &[u8], kept: &Option<(Vec<u8>, usize)>) -> usize {
    out.last = std::ptr::null_mut();
    unsafe { memcpy(to.as_mut_ptr(), from.as_ptr(), from.len()) };
    match kept {
        Some((text, most)) => unsafe { strnlen(text.as_ptr(), *most) },
        None => 0,
    }
}

fn main() {
    let mut out = Out { last: std::ptr::null_mut() };
    let mut to = vec![0u8; 4];
    let from = vec![1u8, 2, 3, 4];
    let kept = Some((b"abc\0".to_vec(), 4usize));
    let n = copy(&mut out, &mut to, &from, &kept);
    println!("{n} {to:?} {} {}", out.last.is_null(), from.len());
}
