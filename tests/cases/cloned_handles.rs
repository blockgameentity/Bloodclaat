use std::collections::HashMap;
use std::sync::{Arc, Mutex};

struct Held {
    hits: Mutex<u32>,
}

impl Drop for Held {
    fn drop(&mut self) {
        println!("dropped {}", *self.hits.lock().unwrap());
    }
}

fn find(map: &HashMap<u32, Arc<Held>>, k: u32) -> Option<Arc<Held>> {
    map.get(&k).cloned()
}

fn main() {
    let mut map = HashMap::new();
    map.insert(1, Arc::new(Held { hits: Mutex::new(0) }));
    map.insert(2, Arc::new(Held { hits: Mutex::new(10) }));
    let one = find(&map, 1).unwrap();
    *one.hits.lock().unwrap() += 1;
    println!("{} {}", Arc::strong_count(&one), *map[&1].hits.lock().unwrap());
    println!("{}", find(&map, 3).is_none());
    let all: Vec<Arc<Held>> = vec![one.clone(), map[&2].clone()];
    let copy = all.to_vec();
    *copy[1].hits.lock().unwrap() += 5;
    println!("{} {}", Arc::strong_count(&one), *all[1].hits.lock().unwrap());
    drop(all);
    println!("{} {}", Arc::strong_count(&one), Arc::strong_count(&copy[1]));
    drop(map);
    drop(one);
    println!("map gone");
    drop(copy);
    println!("end");
}
