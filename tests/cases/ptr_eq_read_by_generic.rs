//@ gap: RawBorrow
// A generic function may read what the pointer leads to, so no number can stand for the address.
struct Part { n: u32, name: String }
fn read<T>(at: *const T) -> &'static T { unsafe { &*at } }
fn main() {
    let p: &'static Part = Box::leak(Box::new(Part { n: 3, name: "x".into() }));
    let at = p as *const Part;
    println!("{} {} {}", std::ptr::eq(at, p), read(at).n, read(at).name);
}
