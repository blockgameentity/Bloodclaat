//! A part of a union whose type has no translation has no clone either.
//@ gap: a clone of a type that has no translation
use std::fs::FileTimes;
use std::mem::ManuallyDrop;

union Inner {
    times: ManuallyDrop<FileTimes>,
    words: ManuallyDrop<[u64; 2]>,
}

struct Kept {
    inner: Inner,
    times: bool,
}

impl Clone for Kept {
    fn clone(&self) -> Self {
        let inner = if self.times {
            Inner { times: unsafe { self.inner.times.clone() } }
        } else {
            Inner { words: unsafe { self.inner.words.clone() } }
        };
        Self { inner, times: self.times }
    }
}

fn main() {
    let a = Kept { inner: Inner { words: ManuallyDrop::new([1, 2]) }, times: false };
    let b = Kept { inner: Inner { times: ManuallyDrop::new(FileTimes::new()) }, times: true };
    println!("{} {}", a.clone().times, b.clone().times);
}
