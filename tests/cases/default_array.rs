fn filled<A: Default + AsMut<[u8]>>(byte: u8) -> A {
    let mut val = A::default();
    for b in val.as_mut() {
        *b = byte;
    }
    val
}

fn first(bytes: &[u8]) -> u16 {
    let two: [u8; 2] = bytes.try_into().unwrap_or_default();
    u16::from_le_bytes(two)
}

fn main() {
    let a: [u8; 3] = filled(7);
    println!("{:?} {} {}", a, first(&[1, 2]), first(&[1]));
    lent();
}

// The writes a loop over `as_mut` makes reach the list it lends.
struct Held {
    bytes: [u8; 2],
}

fn lent() {
    let mut a = [0u8; 3];
    for b in a.as_mut() {
        *b = 1;
    }
    let mut h = Held { bytes: [0; 2] };
    for b in h.bytes.as_mut() {
        *b = 3;
    }
    let mut v = vec![0u8; 2];
    for b in v.as_mut_slice() {
        *b = 4;
    }
    let mut n = vec![0u8; 2];
    for b in n.as_mut_slice().iter_mut() {
        *b += 5;
    }
    println!("{:?} {:?} {:?} {:?}", a, h.bytes, v, n);
}
