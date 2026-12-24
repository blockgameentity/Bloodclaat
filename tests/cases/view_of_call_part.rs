mod map {
    pub struct Bucket<K, V> { pub key: K, pub value: V }
    pub struct Core<K, V> { pub entries: Vec<Bucket<K, V>>, pub at: usize }
    impl<K: Clone, V: Clone> Core<K, V> {
        pub fn get_bucket(&self) -> &Bucket<K, V> { &self.entries[self.at] }
        pub fn key(&self) -> &K { &self.get_bucket().key }
        pub fn value(&self) -> &V {
            if self.at > 0 { return &self.get_bucket().value; }
            &self.get_bucket().value
        }
    }
}
use map::*;
fn main() {
    let mut c = Core { entries: vec![Bucket { key: "a".to_string(), value: 1u32 }, Bucket { key: "b".to_string(), value: 2 }], at: 0 };
    println!("{} {}", c.key(), c.value());
    c.at = 1;
    println!("{} {}", c.key(), c.value());
}
