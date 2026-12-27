//! A `clone` that takes a `ManuallyDrop` part out of a union, as aes' `autodetect` does: a type with no translation has no clone.
//@ gap: a clone of a type that has no translation
use std::mem::ManuallyDrop;

#[derive(Clone)]
struct Soft {
    keys: [u64; 4],
}

#[derive(Clone)]
struct Hard {
    keys: [u32; 8],
}

union Inner {
    soft: ManuallyDrop<Soft>,
    hard: ManuallyDrop<Hard>,
}

struct Cipher {
    inner: Inner,
    hard: bool,
}

impl Clone for Cipher {
    fn clone(&self) -> Self {
        let inner = if self.hard {
            Inner { hard: unsafe { self.inner.hard.clone() } }
        } else {
            Inner { soft: unsafe { self.inner.soft.clone() } }
        };
        Self { inner, hard: self.hard }
    }
}

impl Cipher {
    fn first(&self) -> u64 {
        if self.hard { unsafe { self.inner.hard.keys[0] as u64 } } else { unsafe { self.inner.soft.keys[0] } }
    }
}

fn main() {
    let a = Cipher { inner: Inner { soft: ManuallyDrop::new(Soft { keys: [1, 2, 3, 4] }) }, hard: false };
    let b = Cipher { inner: Inner { hard: ManuallyDrop::new(Hard { keys: [9; 8] }) }, hard: true };
    println!("{} {}", a.clone().first(), b.clone().first());
}
