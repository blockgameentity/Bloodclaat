//! A `clone` that fills a new value by the type's own `clone_from`, which clones each part into it and may make room first:
//! what holds such a value, a list or a struct that derives `Clone`, is cloned with it.
struct Core<K, V> {
    places: Vec<usize>,
    entries: Vec<(K, V)>,
}

impl<K: Clone, V: Clone> Clone for Core<K, V> {
    fn clone(&self) -> Self {
        let mut new = Self::new();
        new.clone_from(self);
        new
    }

    fn clone_from(&mut self, other: &Self) {
        self.places.clone_from(&other.places);
        if self.entries.capacity() < other.entries.len() {
            let additional = other.entries.len() - self.entries.len();
            self.reserve_entries(additional);
        }
        self.entries.clone_from(&other.entries);
    }
}

impl<K, V> Core<K, V> {
    fn new() -> Self {
        Core { places: Vec::new(), entries: Vec::new() }
    }

    fn reserve_entries(&mut self, additional: usize) {
        self.entries.reserve_exact(additional);
    }

    fn put(&mut self, k: K, v: V) {
        self.places.push(self.entries.len());
        self.entries.push((k, v));
    }
}

struct Map<K, V> {
    core: Core<K, V>,
}

impl<K: Clone, V: Clone> Clone for Map<K, V> {
    fn clone(&self) -> Self {
        Map { core: self.core.clone() }
    }

    fn clone_from(&mut self, other: &Self) {
        self.core.clone_from(&other.core);
    }
}

#[derive(Clone)]
enum Value {
    One(u32),
    All(Map<String, Value>),
    List(Vec<Value>),
}

impl Value {
    fn total(&self) -> u32 {
        match self {
            Value::One(n) => *n,
            Value::All(m) => m.core.entries.iter().map(|(k, v)| k.len() as u32 + v.total()).sum(),
            Value::List(all) => all.iter().map(|v| v.total()).sum(),
        }
    }
}

fn main() {
    let mut core = Core::new();
    core.put("a".to_string(), Value::One(1));
    core.put("bb".to_string(), Value::List(vec![Value::One(5), Value::One(6)]));
    let map = Map { core };
    let mut other = map.clone();
    other.core.put("ccc".to_string(), Value::All(map.clone()));
    println!("{} {}", map.core.entries.len(), other.core.entries.len());
    println!("{:?} {:?}", map.core.places, other.core.places);
    let whole = Value::List(vec![Value::All(map), Value::All(other)]);
    let mut again = whole.clone();
    if let Value::List(all) = &mut again {
        all.pop();
    }
    println!("{} {}", whole.total(), again.total());
}
