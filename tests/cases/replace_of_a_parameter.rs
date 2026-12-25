struct Core<K, V> { entries: Vec<(K, V)> }
impl<K: Clone, V: Clone> Core<K, V> {
    fn swap_in(&mut self, i: usize, value: V) -> V { std::mem::replace(&mut self.entries[i].1, value) }
    fn rekey(&mut self, i: usize, key: K) -> (K, V) {
        (std::mem::replace(&mut self.entries[i].0, key), self.entries[i].1.clone())
    }
}

fn main() {
    let mut c = Core { entries: vec![("a".to_string(), vec![1u64]), ("b".to_string(), vec![2])] };
    let old = c.swap_in(1, vec![7, 8]);
    let pair = c.rekey(0, "z".to_string());
    println!("{:?} {:?} {:?}", old, pair, c.entries);
}
