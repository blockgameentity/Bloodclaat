//! A generic struct declared in a function, one of whose parameters is the function's `impl Fn`.
//! No parameter of the struct can be named by it, so the struct stays unknown.
//@ gap: Seen

fn counted<K: Clone + std::fmt::Debug>(items: &[K], wanted: impl Fn(&K) -> bool) -> String {
    struct Seen<K, D: Fn(&K) -> bool> {
        found: Vec<K>,
        wanted: D,
    }
    let mut seen = Seen { found: Vec::new(), wanted };
    for item in items {
        if (seen.wanted)(item) {
            seen.found.push(item.clone());
        }
    }
    format!("{:?}", seen.found)
}

pub fn run() -> String {
    counted(&[1, 2, 3, 4], |n| *n % 2 == 0)
}
