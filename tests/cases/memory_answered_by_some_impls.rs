//@ gap: Mirror.bytes: call to core::slice::raw::from_raw_parts_mut
//! A trait's method that one impl answers from an address and another from a list it holds: a call by the trait may run either.
trait Mem {
    fn bytes(&mut self, len: usize) -> &mut [u8];
}

struct Mirror(*mut u8);

impl Mem for Mirror {
    fn bytes(&mut self, len: usize) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.0, len) }
    }
}

struct Held(Vec<u8>);

impl Mem for Held {
    fn bytes(&mut self, len: usize) -> &mut [u8] {
        &mut self.0[..len]
    }
}

fn wipe(mem: &mut dyn Mem) {
    mem.bytes(2)[1] = 9;
}

fn main() {
    let mut memory = [1u8; 4];
    let mut held = Held(vec![2; 4]);
    wipe(&mut Mirror(memory.as_mut_ptr()));
    wipe(&mut held);
    println!("{memory:?} {:?}", held.0);
}
