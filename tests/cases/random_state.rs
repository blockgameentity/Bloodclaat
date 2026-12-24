// A `RandomState` held and asked for hashes, which differ from run to run: only equality is seen.
use std::hash::{BuildHasher, RandomState};

struct Index<S = RandomState> {
    hasher: S,
    keys: Vec<(u64, String)>,
}

impl<S: BuildHasher + Default> Index<S> {
    fn new() -> Self {
        Index { hasher: S::default(), keys: Vec::new() }
    }

    fn insert(&mut self, k: &str) -> bool {
        let h = self.hasher.hash_one(k);
        for (seen, name) in &self.keys {
            if *seen == h && name == k {
                return false;
            }
        }
        self.keys.push((h, k.to_string()));
        true
    }
}

fn main() {
    let mut a: Index = Index::new();
    let b = RandomState::new();
    println!("{} {} {}", a.insert("x"), a.insert("y"), a.insert("x"));
    println!("{}", b.hash_one(5u32) == b.clone().hash_one(5u32));
}
