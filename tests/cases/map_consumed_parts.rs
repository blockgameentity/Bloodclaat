// A map consumed by value: a tuple taken apart from its key or value is kept past the map.
use std::collections::HashMap;
struct Run { kind: String, name: String, begin: u64, end: u64 }
fn by_holder(holders: &[Run]) -> Vec<(String, String, u64, usize)> {
    let mut m: HashMap<(String, String), (u64, usize)> = HashMap::new();
    for h in holders {
        let e = m.entry((h.kind.clone(), h.name.clone())).or_default();
        e.0 += h.end.saturating_sub(h.begin);
        e.1 += 1;
    }
    let mut v: Vec<_> = m.into_iter().map(|((k, n), (us, runs))| (k, n, us, runs)).collect();
    v.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(&b.0)).then_with(|| a.1.cmp(&b.1)));
    v
}
fn main() {
    let r = |k: &str, n: &str, begin, end| Run { kind: k.to_string(), name: n.to_string(), begin, end };
    let all = [r("a", "x", 0, 5), r("b", "y", 1, 9), r("a", "x", 2, 3), r("a", "z", 0, 6)];
    for row in by_holder(&all) { println!("{row:?}"); }
}
