use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub fn run() -> String {
    let mut v: Vec<(u64, u32)> = vec![(1, 5), (2, 9), (3, 5), (4, 1)];
    v.sort_by_key(|&(n, h)| (Reverse(h), n));
    let mut w = vec![3u32, 9, 1];
    w.sort_by_key(|&x| Reverse(x));
    let top = v.iter().max_by_key(|&&(n, _)| Reverse(n)).map(|&(n, _)| n);
    let r = Reverse(4u32);
    let Reverse(inner) = r;
    format!("{v:?} {w:?} {top:?} {} {inner}", r.0)
}
