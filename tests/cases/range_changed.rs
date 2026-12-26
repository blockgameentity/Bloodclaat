use std::collections::BTreeMap;

#[derive(Debug, Clone)]
struct Run {
    end: usize,
    hits: u32,
}

fn mark(runs: &mut BTreeMap<usize, Run>, a: usize, b: usize) {
    for (&s, r) in runs.range_mut(a..b) {
        r.hits += 1;
        if r.end < s + 2 {
            break;
        }
    }
}

fn main() {
    let mut runs = BTreeMap::new();
    mark(&mut runs, 0, 10);
    for s in [0, 4, 8, 12] {
        runs.insert(s, Run { end: s + 3, hits: 0 });
    }
    runs.insert(6, Run { end: 7, hits: 0 });
    mark(&mut runs, 4, 12);
    mark(&mut runs, 20, 30);
    mark(&mut runs, 3, 9);
    println!("{runs:?}");
}
