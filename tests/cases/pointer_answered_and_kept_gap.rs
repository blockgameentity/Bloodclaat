//@ gap: the pointer could outlive the list
// The pointer that a function of C answers into a list is kept, and the list then moves: Blood may put the list elsewhere.
unsafe extern "C" {
    fn memset(to: *mut u8, byte: i32, count: usize) -> *mut u8;
}

struct Out {
    first: *const u8,
    bytes: Vec<u8>,
}

fn filled(out: &mut Out, count: usize) {
    let mut own = vec![0u8; count];
    out.first = unsafe { memset(own.as_mut_ptr(), 7, count) };
    out.bytes = own;
}

fn main() {
    let mut out = Out { first: std::ptr::null(), bytes: vec![] };
    filled(&mut out, 3);
    println!("{} {}", unsafe { *out.first }, out.bytes.len());
}
