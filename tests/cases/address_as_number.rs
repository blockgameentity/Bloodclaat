//! An address answered as a number keeps what it was taken of, as a pointer does: the caller's
//! list is not named again, and lists of its size are made before the address is read.

fn junk() -> u64 {
    let mut all = Vec::new();
    for i in 0..16u8 {
        all.push(vec![200 + i; 64]);
    }
    all.iter().map(|v| u64::from(v[0])).sum()
}

fn alone(v: &Vec<u8>) -> usize {
    v.as_ptr() as usize
}

fn tupled(v: &Vec<u8>) -> (usize, u32) {
    (v.as_ptr() as usize, 1)
}

// How an address is aligned keeps nothing.
fn aligned(v: &[u8]) -> bool {
    v.as_ptr() as usize % 1 == 0
}

fn main() {
    let first = vec![7u8; 64];
    let a = alone(&first);
    let j = junk();
    println!("{} {j}", unsafe { *(a as *const u8) });
    let second = vec![9u8; 64];
    let (b, _) = tupled(&second);
    let j = junk();
    println!("{} {j} {}", unsafe { *(b as *const u8) }, aligned(&[1, 2]));
}
