struct K {
    a: [u64; 2],
    v: Vec<u8>,
    n: Vec<String>,
}

fn order(x: &K, y: &K) -> std::cmp::Ordering {
    x.a.cmp(&y.a)
        .then_with(|| x.v.as_slice().cmp(y.v.as_slice()))
        .then_with(|| x.n[..].cmp(&y.n[..]))
}

fn main() {
    let a = K { a: [1, 2], v: vec![1, 2], n: vec!["a".into()] };
    let b = K { a: [1, 2], v: vec![1, 3], n: vec!["a".into()] };
    let c = K { a: [1, 2], v: vec![1, 2], n: vec!["a".into(), "b".into()] };
    println!("{:?} {:?} {:?} {:?}", order(&a, &b), order(&b, &a), order(&a, &c), order(&a, &a));
    let s: &[u32] = &[3, 4];
    println!("{:?} {:?}", s.cmp(&[3]), s.partial_cmp(&[4]));
}
