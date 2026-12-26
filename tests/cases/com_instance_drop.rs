//@ gap: it is not a plain `repr(C)` struct
// A struct with a type parameter in memory that C is given, with a `Drop` of its own.
#[repr(C)]
struct Held<T> { count: u32, state: T }
impl<T> Drop for Held<T> { fn drop(&mut self) { println!("held {} ends", self.count) } }
fn make<T>(state: T) -> *mut Held<T> { Box::into_raw(Box::new(Held { count: 1, state })) }
fn count<T>(held: *mut Held<T>) -> u32 { unsafe { (*held).count += 1; (*held).count } }

fn main() {
    let (a, b) = (make("one".to_string()), make(vec![1, 2]));
    println!("{} {}", count(a), count(b));
    println!("{} {}", unsafe { &*a }.state, unsafe { &*b }.state.len());
    drop(unsafe { Box::from_raw(a) });
    drop(unsafe { Box::from_raw(b) });
}
