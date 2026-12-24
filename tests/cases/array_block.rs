trait Array {
    type Item: Copy;
    fn size() -> usize;
}

// Written once for each length that a `Small` is made with.
impl<T: Copy, const N: usize> Array for [T; N] {
    type Item = T;
    fn size() -> usize {
        N
    }
}

struct Small<A: Array> {
    data: A,
    len: usize,
}

fn room<A: Array>(s: &Small<A>) -> usize {
    A::size() - s.len
}

fn main() {
    let a: Small<[u32; 4]> = Small { data: [1, 2, 3, 4], len: 2 };
    let b: Small<[u8; 7]> = Small { data: [9; 7], len: 3 };
    println!("{} {}", room(&a), room(&b));
    println!("{} {}", a.data[1], b.data[2]);
}
