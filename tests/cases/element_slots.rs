//! Mutable elements reached through `get_mut` and `last_mut`: written through every way of
//! opening the `Option`.
use std::collections::HashMap;

struct Run {
    at: u64,
    len: u64,
}

fn bump(map: &mut HashMap<u64, u64>, key: u64) -> Option<u64> {
    let v = map.get_mut(&key)?;
    *v += 5;
    *v += 1;
    Some(*v)
}

pub fn run() -> String {
    let mut out = String::new();
    let mut runs = vec![Run { at: 1, len: 1 }];
    for i in 2..9u64 {
        match runs.last_mut() {
            Some(r) if r.at + r.len == i && r.len < 3 => r.len += 1,
            _ => runs.push(Run { at: i, len: 1 }),
        }
    }
    for r in &runs {
        out.push_str(&format!("{}+{} ", r.at, r.len));
    }
    let mut n = 0;
    while let Some(top) = runs.last_mut() {
        top.len -= 1;
        n += 1;
        if top.len == 0 {
            runs.pop();
        }
    }
    out.push_str(&format!("\n{n}\n"));

    let mut v = vec![10u64, 20, 30];
    let x = v.get_mut(1).unwrap();
    *x += 1;
    *x += 1;
    let y = v.last_mut().expect("has one");
    *y *= 2;
    if let Some(z) = v.get_mut(0)
        && *z > 5
    {
        *z += 100;
    }
    out.push_str(&format!("{v:?}\n"));

    let mut map = HashMap::new();
    map.insert(1u64, 1u64);
    let p = map.get_mut(&1).unwrap();
    *p += 2;
    let a = bump(&mut map, 1);
    let b = bump(&mut map, 2);
    out.push_str(&format!("{a:?} {b:?} {}\n", map[&1]));
    out
}
