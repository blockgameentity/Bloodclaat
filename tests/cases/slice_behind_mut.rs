//@ gap: a slice behind a `&mut` pointed elsewhere
//! The caller's slice is what Rust narrows, and a Blood view cannot be pointed elsewhere from a callee.
fn skip(input: &mut &[u8], n: usize) {
    *input = &input[n..];
}

fn point<'a>(input: &mut &'a [u8], to: &'a [u8]) {
    *input = to;
}

fn main() {
    println!("made");
}
