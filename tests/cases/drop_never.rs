use std::marker::PhantomData;
use std::ptr::NonNull;

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Tagged {
    n: u32,
    of: PhantomData<Noisy>,
}

struct Pointed {
    at: Option<NonNull<Noisy>>,
    own: Noisy,
}

fn tagged() -> u32 {
    let t = Tagged { n: 2, of: PhantomData };
    let _ = t.of;
    t.n
}

fn pointed() -> u32 {
    let p = Pointed { at: None, own: Noisy(3) };
    if p.at.is_none() { p.own.0 } else { 0 }
}

fn main() {
    println!("= {}", tagged());
    println!("= {}", pointed());
}
