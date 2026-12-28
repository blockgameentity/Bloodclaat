// The address of a list given to a function of C that answers a pointer into it: thrown away, or only
// compared with null, as aws-lc's SHA256 answers where it wrote the digest.
unsafe extern "C" {
    fn memcpy(to: *mut u8, from: *const u8, count: usize) -> *mut u8;
    fn memchr(of: *const u8, byte: i32, count: usize) -> *const u8;
}

struct Out {
    last: *const u8,
    bytes: Vec<u8>,
}

/// The struct keeps other pointers, so the address of a list may not go into it unseen.
fn copied(out: &mut Out, from: &[u8]) {
    out.last = std::ptr::null();
    let mut own = vec![0u8; from.len()];
    unsafe { memcpy(own.as_mut_ptr(), from.as_ptr(), from.len()); }
    let _ = unsafe { memcpy(own.as_mut_ptr(), from.as_ptr(), 1) };
    out.bytes = own;
}

fn holds(out: &mut Out, from: &[u8], byte: u8) -> bool {
    out.last = std::ptr::null();
    !unsafe { memchr(from.as_ptr(), byte as i32, from.len()) }.is_null()
}

fn main() {
    let mut out = Out { last: std::ptr::null(), bytes: vec![] };
    copied(&mut out, b"where it wrote");
    println!("{:?} {}", std::str::from_utf8(&out.bytes), out.last.is_null());
    let bytes = out.bytes.clone();
    println!("{} {}", holds(&mut out, &bytes, b'w'), holds(&mut out, &bytes, b'z'));
}
