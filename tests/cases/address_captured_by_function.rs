//@ gap: RawBorrow
// A closure held in a local is a function of its own, which has the value and not the memory it lies in.
#[repr(C, align(16))] #[derive(Clone, Copy)] struct Context { rip: u64 }
extern "win64" fn get(a: *const Context, n: u64) -> u64 { unsafe { (*a).rip + n } }
fn read(c: &Context, n: u64) -> u64 { get(c, n) }
fn twice(f: impl Fn(u64) -> u64) -> u64 { f(1) + f(2) }
fn main() { let mut own = Context { rip: 5 }; own.rip += 1; let f = |n: u64| read(&own, n); println!("{} {} {}", f(1), f(2), twice(|n| read(&own, n))); }
