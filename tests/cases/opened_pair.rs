#[derive(Clone, Copy)]
struct Slot {
    heap: u32,
    offset: u64,
}

struct Placed<K, V> {
    keys: Vec<K>,
    values: Vec<V>,
}

impl<K: PartialOrd, V> Placed<K, V> {
    fn get_key_value(&self, key: &K) -> Option<(&K, &V)> {
        for i in 0..self.keys.len() {
            if self.keys[i] >= *key {
                return Some((&self.keys[i], &self.values[i]));
            }
        }
        None
    }
}

struct Arena {
    placed: Placed<u64, (Slot, u64)>,
}

impl Arena {
    fn lookup(&self, va: u64) -> Option<(Slot, u64)> {
        let (r, (s, origin)) = self.placed.get_key_value(&va)?;
        Some((Slot { heap: s.heap, offset: s.offset + (va - origin) }, r - va))
    }
}

fn main() {
    let a = Arena { placed: Placed { keys: vec![10, 20], values: vec![(Slot { heap: 1, offset: 100 }, 2), (Slot { heap: 2, offset: 200 }, 12)] } };
    for va in [5, 15, 25] {
        match a.lookup(va) {
            Some((s, n)) => println!("{} {} {n}", s.heap, s.offset),
            None => println!("none"),
        }
    }
}
