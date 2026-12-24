
mod reg {
    pub struct Entry<T> { pub rearms: u64, pub prot_none: bool, pub what: Option<T> }
    pub struct Registry<T> { tiles: std::collections::BTreeMap<u64, Entry<T>> }
    impl<T> Registry<T> {
        pub fn new() -> Self { Registry { tiles: std::collections::BTreeMap::new() } }
        pub fn add(&mut self, k: u64, v: T) { self.tiles.insert(k, Entry { rearms: 0, prot_none: false, what: Some(v) }); }
        pub fn get_mut(&mut self, key: u64) -> Option<&mut Entry<T>> { self.tiles.get_mut(&key) }
        pub fn set_prot_none(&mut self, key: u64, v: bool) -> bool {
            if let Some(e) = self.tiles.get_mut(&key) && e.prot_none != v {
                e.prot_none = v;
                return true;
            }
            false
        }
    }
}

fn rearm<T>(r: &mut reg::Registry<T>, exposed: impl Fn(u64) -> bool, keys: &[u64]) -> u64 {
    let mut n = 0;
    for &key in keys {
        if exposed(key)
            && r.set_prot_none(key, true)
            && let Some(e) = r.get_mut(key)
        {
            e.rearms = e.rearms.wrapping_add(1);
            n += e.rearms;
        }
    }
    n
}

fn main() {
    let mut r = reg::Registry::<String>::new();
    r.add(1, "a".to_string());
    r.add(2, "b".to_string());
    println!("{} {}", rearm(&mut r, |k| k < 3, &[1, 2, 3, 1]), rearm(&mut r, |_| false, &[1]));
    if let Some(e) = r.get_mut(2) {
        println!("{} {}", e.rearms, e.prot_none);
    }
}
