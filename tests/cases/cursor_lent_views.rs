mod map {
    pub struct Bucket<K, V> { pub key: K, pub value: V }
    impl<K, V> Bucket<K, V> {
        pub fn refs(&self) -> (&K, &V) { (&self.key, &self.value) }
        pub fn key_ref(&self) -> &K { &self.key }
    }
    pub struct Iter<'a, K, V> { iter: std::slice::Iter<'a, Bucket<K, V>> }
    impl<'a, K, V> Iter<'a, K, V> {
        pub fn new(e: &'a [Bucket<K, V>]) -> Self { Iter { iter: e.iter() } }
    }
    impl<'a, K, V> Iterator for Iter<'a, K, V> {
        type Item = (&'a K, &'a V);
        fn next(&mut self) -> Option<Self::Item> { self.iter.next().map(Bucket::refs) }
    }
    pub struct Keys<'a, K, V> { pub iter: std::slice::Iter<'a, Bucket<K, V>> }
    impl<'a, K, V> Iterator for Keys<'a, K, V> {
        type Item = &'a K;
        fn next(&mut self) -> Option<&'a K> { self.iter.next().map(Bucket::key_ref) }
    }
}
use map::*;
fn main() {
    let e = vec![Bucket { key: "a".to_string(), value: 1u32 }, Bucket { key: "b".to_string(), value: 2 }, Bucket { key: "c".to_string(), value: 3 }];
    for (k, v) in Iter::new(&e) {
        println!("{k} {v}");
    }
    let mut it = Iter::new(&e);
    if let Some((k, v)) = it.next() { println!("{k} {v}") }
    if let Some((k, v)) = it.next() { println!("{k} {v}") }
    for k in (Keys { iter: e.iter() }) {
        println!("{k}");
    }
}
