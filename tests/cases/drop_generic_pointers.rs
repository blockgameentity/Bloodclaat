//! The drop of a generic type for `*const u32` and for `*mut u32`, which Blood spells alike.

struct Held<P> {
    at: P,
    n: u32,
}

impl<P> Drop for Held<P> {
    fn drop(&mut self) {
        println!("drop {}", self.n);
    }
}

fn shared(x: &Vec<u32>) -> u32 {
    let held = Held { at: x.as_ptr(), n: 1 };
    let _ = held.at;
    held.n
}

fn written(x: &mut Vec<u32>) -> u32 {
    let held = Held { at: x.as_mut_ptr(), n: 2 };
    let _ = held.at;
    held.n
}

pub fn run() -> String {
    let mut x = vec![5u32];
    let a = shared(&x);
    let b = written(&mut x);
    format!("{a} {b} {x:?}")
}
