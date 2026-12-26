//@ gap: RawBorrow
// A number kept in the value would not stay with the place that is written over.
struct Slot { n: u32 }
fn same(kept: *const Slot, s: &Slot) -> bool { std::ptr::eq(kept, s) }
fn main() {
    let mut s = Slot { n: 1 };
    let kept = &s as *const Slot;
    s = Slot { n: 2 };
    println!("{} {}", same(kept, &s), s.n);
}
