//! A `&'static` list that comes by a parameter, a field or a call has its address to be read through or given to C. Which static
//! it is nobody knows there, and two of the same content have one copy: an address that is to tell one from another is a gap.
//@ gap: at: address of a list's elements
//@ gap: key: address of a list's elements
//@ gap: same: address of a list's elements
static A: [u8; 4] = [1, 2, 3, 4];
static B: [u8; 4] = [1, 2, 3, 4];

struct Shader {
    bytes: &'static [u8],
}
impl Shader {
    fn container(&self) -> &'static [u8] {
        self.bytes
    }
}

fn at(c: &'static [u8]) -> usize {
    c.as_ptr() as usize
}
fn key(s: &Shader) -> usize {
    s.container().as_ptr() as usize
}
fn same(a: &'static [u8], b: &'static [u8]) -> bool {
    a.as_ptr() == b.as_ptr()
}

// These ask nothing of which one it is.
fn third(s: &Shader) -> u8 {
    unsafe { *s.container().as_ptr().add(2) }
}
fn first(c: &'static [u8]) -> u8 {
    let p = c.as_ptr();
    unsafe { *p }
}
fn aligned(c: &'static [u8]) -> bool {
    c.as_ptr() as usize % 1 == 0
}

fn main() {
    let (a, b) = (Shader { bytes: &A }, Shader { bytes: &B });
    println!("{} {} {}", third(&a), first(&B), aligned(&A));
    // A static by its name is a place of its own.
    println!("{} {}", A.as_ptr() == A.as_ptr(), A.as_ptr() == B.as_ptr());
    println!("{} {}", at(&A) == at(&B), key(&a) == key(&b));
    println!("{}", same(&A, &B));
}
