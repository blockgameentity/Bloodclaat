// A cursor over a list of pairs answers each pair as two borrows, from both ends, as phf's `Entries` does.
struct Entries<'a, K, V> { iter: std::slice::Iter<'a, (K, V)> }
impl<'a, K, V> Iterator for Entries<'a, K, V> {
    type Item = (&'a K, &'a V);
    fn next(&mut self) -> Option<(&'a K, &'a V)> { self.iter.next().map(|(k, v)| (k, v)) }
}
impl<'a, K, V> DoubleEndedIterator for Entries<'a, K, V> {
    fn next_back(&mut self) -> Option<(&'a K, &'a V)> { self.iter.next_back().map(|e| (&e.0, &e.1)) }
}
struct Table<K, V> { entries: Vec<(K, V)> }
impl<K, V> Table<K, V> { fn entries(&self) -> Entries<'_, K, V> { Entries { iter: self.entries.iter() } } }

fn main() {
    let table = Table { entries: vec![("a", 1), ("b", 2), ("c", 3), ("d", 4)] };
    let mut all = table.entries();
    if let Some((k, v)) = all.next() { println!("{k}={v}"); }
    if let Some((k, v)) = all.next_back() { println!("{k}={v}"); }
    for (k, v) in all { println!("{k}={v}"); }
    let named = Table { entries: vec![(String::from("x"), vec![1u8]), (String::from("y"), vec![])] };
    println!("{:?}", named.entries().map(|(k, v)| format!("{k}{}", v.len())).collect::<Vec<_>>());
}
