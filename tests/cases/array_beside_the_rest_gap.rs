//@ gap: an array that a call lends for writing beside another part
//@ gap: a mutable part of a list that is kept
// The first array of a list and what follows it, both lent for writing by a function.
fn first_chunk<T, const N: usize>(all: &mut [T]) -> Option<(&mut [T; N], &mut [T])> {
    if all.len() >= N {
        let (head, tail) = all.split_at_mut(N);
        head.try_into().ok().map(|head| (head, tail))
    } else {
        None
    }
}

fn sum(of: &[u8]) -> u8 {
    of.iter().fold(0, |a, b| a.wrapping_add(*b))
}

fn cover(key: u8, block: &mut [u8; 4]) {
    for b in block.iter_mut() { *b ^= key; }
}

fn seal(key: u8, all: &mut [u8]) -> u8 {
    let (len, rest): (&mut [u8; 4], _) = first_chunk(all).unwrap();
    let n = sum(len);
    cover(key, len);
    for b in rest.iter_mut() { *b = b.wrapping_add(n); }
    sum(all)
}

fn main() {
    println!("start");
    let mut all = [1, 2, 3, 4, 5, 6, 7];
    println!("{}", seal(9, &mut all));
}
