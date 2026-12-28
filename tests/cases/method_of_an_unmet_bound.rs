//@ reports: method_of_an_unmet_bound: 18 of 18 items translated
//@ reports: not in Rust: 2 calls of methods whose bounds the type does not meet
//@ reports: a call of Restart.restart on a Wrap, which does not meet what the trait's block asks: Rust has no such method
//@ reports: a call of Restart.restart on a Quiet
//! A method that a blanket has only where `Self: Restart`, on a type that has it only where its core does: for a core without
//! it there is no such method, as `Mac::reset` of hmac's `CoreWrapper<HmacCore>` without the feature `reset`.
trait Feed { fn feed(&mut self, n: u32); fn total(&self) -> u32; }
trait Restart { fn restart(&mut self); }
trait Sum {
    fn add(&mut self, n: u32) -> u32;
    fn again(&mut self) where Self: Restart;
}
impl<T: Feed> Sum for T {
    fn add(&mut self, n: u32) -> u32 { self.feed(n); self.total() }
    fn again(&mut self) where Self: Restart { Restart::restart(self) }
}

struct Quiet { n: u32 }
impl Feed for Quiet { fn feed(&mut self, n: u32) { self.n += n; } fn total(&self) -> u32 { self.n } }
struct Fresh { n: u32 }
impl Feed for Fresh { fn feed(&mut self, n: u32) { self.n += 2 * n; } fn total(&self) -> u32 { self.n } }
impl Restart for Fresh { fn restart(&mut self) { self.n = 0; } }

struct Wrap<T> { core: T, fed: u32 }
impl<T: Feed> Feed for Wrap<T> { fn feed(&mut self, n: u32) { self.fed += 1; self.core.feed(n); } fn total(&self) -> u32 { self.core.total() * 10 + self.fed } }
impl<T: Restart> Restart for Wrap<T> { fn restart(&mut self) { self.core.restart(); self.fed = 0; } }

fn main() {
    let mut quiet = Wrap { core: Quiet { n: 1 }, fed: 0 };
    println!("{} {}", quiet.add(3), quiet.add(4));
    let mut fresh = Wrap { core: Fresh { n: 1 }, fed: 0 };
    println!("{} {}", fresh.add(3), fresh.add(4));
    fresh.again();
    println!("{}", fresh.add(5));
}
