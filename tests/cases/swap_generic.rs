//! `mem::swap` of an item of a list of a type parameter, as clap's `FlatMap::insert`.

struct Map<K, V> {
    keys: Vec<K>,
    values: Vec<V>,
}

impl<K: PartialEq + Eq, V> Map<K, V> {
    fn insert(&mut self, key: K, mut value: V) -> Option<V> {
        for (index, existing) in self.keys.iter().enumerate() {
            if *existing == key {
                std::mem::swap(&mut self.values[index], &mut value);
                return Some(value);
            }
        }
        self.keys.push(key);
        self.values.push(value);
        None
    }
}

pub fn run() -> String {
    let mut map: Map<u32, String> = Map { keys: Vec::new(), values: Vec::new() };
    let first = map.insert(1, "a".to_string());
    let second = map.insert(1, "b".to_string());
    let mut lists: Map<String, Vec<u32>> = Map { keys: Vec::new(), values: Vec::new() };
    lists.insert("k".to_string(), vec![1]);
    let old = lists.insert("k".to_string(), vec![2, 3]);
    format!("{first:?} {second:?} {} {old:?} {:?}", map.values[0], lists.values[0])
}
