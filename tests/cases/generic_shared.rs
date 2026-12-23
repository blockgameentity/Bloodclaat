//! A generic struct whose lock holds values of its parameters has a slab per type it is used with.
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

struct Flights<K, V> {
    active: Mutex<HashMap<K, Arc<V>>>,
}

impl<K: Copy + Eq + std::hash::Hash, V: Clone> Flights<K, V> {
    fn new() -> Self {
        Flights { active: Mutex::new(HashMap::new()) }
    }

    fn claim(&self, key: K, made: V) -> V {
        let mut map = self.active.lock().unwrap();
        if let Some(found) = map.get(&key) {
            return (**found).clone();
        }
        map.insert(key, Arc::new(made.clone()));
        made
    }

    fn len(&self) -> usize {
        self.active.lock().unwrap().len()
    }
}

fn main() {
    let a: Flights<u64, (u64, u64)> = Flights { active: Mutex::new(HashMap::new()) };
    let b: Flights<u32, u64> = Flights::new();
    println!("{:?} {:?}", a.claim(1, (1, 2)), a.claim(1, (3, 4)));
    println!("{} {} {} {}", b.claim(2, 20), b.claim(3, 30), b.claim(2, 99), b.len());
    println!("{}", a.len());
    println!("{}", nested());
}

struct Live<P> {
    state: Arc<Mutex<Vec<P>>>,
}

impl<P: Clone + Send + 'static> Live<P> {
    fn start(&self, item: P) -> usize {
        let state = self.state.clone();
        std::thread::spawn(move || state.lock().unwrap().push(item)).join().unwrap();
        self.state.lock().unwrap().len()
    }
}

struct Holder<P: Clone + Send + 'static> {
    live: Live<P>,
}

impl<P: Clone + Send + 'static> Holder<P> {
    fn twice(&self, item: P) -> usize {
        self.live.start(item.clone());
        self.live.start(item)
    }
}

fn nested() -> usize {
    let h = Holder { live: Live { state: Arc::new(Mutex::new(Vec::new())) } };
    h.twice(3u64)
}
