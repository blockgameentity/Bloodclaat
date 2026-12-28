// A run of bytes seen as arrays of eight and a rest, as cmov's words of a slice.
use std::slice;

fn pieces(all: &[u8]) -> (&[[u8; 8]], &[u8]) {
    let n = all.len() / 8;
    let (head, tail) = unsafe { all.split_at_unchecked(n * 8) };
    let head = unsafe { slice::from_raw_parts(head.as_ptr().cast::<[u8; 8]>(), n) };
    (head, tail)
}

fn same(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let (words, rest) = pieces(a);
    let (others, left) = pieces(b);
    let mut diff = 0u64;
    for (x, y) in words.iter().zip(others) {
        diff |= u64::from_le_bytes(*x) ^ u64::from_le_bytes(*y);
    }
    for (x, y) in rest.iter().zip(left) {
        diff |= (*x ^ *y) as u64;
    }
    diff == 0
}

fn main() {
    let a: Vec<u8> = (0..27).collect();
    let (head, tail) = pieces(&a);
    println!("{} {:?} {:?}", head.len(), head[2], tail);
    println!("{:?}", pieces(&a[..5]));
    for at in [0usize, 9, 25] {
        let mut b = a.clone();
        b[at] ^= 1;
        println!("{} {}", same(&a, &a), same(&a, &b));
    }
}
