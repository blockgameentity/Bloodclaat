//! `let else` over `get_mut` of a map and of a list, the value used and written afterwards.
use std::collections::HashMap;

fn bump(m: &mut HashMap<u64, u64>, v: &mut Vec<u32>, k: u64) -> u64 {
    let Some(n) = m.get_mut(&k) else {
        return 100;
    };
    if *n == 7 {
        return 7;
    }
    *n += 1;
    let seen = *n;
    let Some(x) = v.get_mut(k as usize) else {
        return seen + 50;
    };
    *x += 2;
    seen + u64::from(*x)
}

pub fn run() -> String {
    let mut m = HashMap::new();
    m.insert(1, 1);
    m.insert(3, 7);
    m.insert(9, 0);
    let mut v = vec![10u32, 20];
    let a = bump(&mut m, &mut v, 1);
    let b = bump(&mut m, &mut v, 2);
    let c = bump(&mut m, &mut v, 3);
    let d = bump(&mut m, &mut v, 9);
    format!("{a} {b} {c} {d} {} {}", m[&1], v[1])
}
