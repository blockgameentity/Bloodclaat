//! `<`, `<=`, `>` and `>=` of slices and vectors: by the first elements that differ, else the shorter
//! first, as a reader of sorted names checks each against the one before.

fn ordered(name: &[u8], previous: Option<&[u8]>) -> bool {
    match previous {
        Some(previous) if name <= previous => false,
        _ => true,
    }
}

fn main() {
    let a = b"ab".to_vec();
    let b = b"b".to_vec();
    println!("{} {} {} {}", ordered(&a, Some(&b)), ordered(&b, Some(&a)), ordered(&a, Some(&a)), ordered(&a, None));
    println!("{} {} {} {}", a < b, a > b, a[..1] < a[..], a.as_slice() >= b.as_slice());
    let numbers: Vec<u32> = vec![3, 1];
    println!("{} {}", numbers < vec![3, 2], numbers >= vec![3]);
}
