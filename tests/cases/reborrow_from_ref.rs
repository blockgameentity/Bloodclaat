//! `&*ptr::from_ref(&x)`, a borrow made anew, of a struct whose layout Rust does not fix.
struct Code { size: usize, bytes: Vec<u8> }
fn copy(stage: u32, c: &Code) -> Vec<u8> { let mut v = c.bytes.clone(); v.push(stage as u8); v.truncate(c.size); v }
fn main() {
    let code = Code { size: 3, bytes: vec![1, 2] };
    let v = copy(7, unsafe { &*std::ptr::from_ref(&code) });
    println!("{v:?} {}", code.size);
}
