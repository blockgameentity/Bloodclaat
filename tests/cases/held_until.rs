//! A `&mut` local that is done with before the block names the owner again: a copy has to be stored
//! back right after its last use.
use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;

struct Open {
    n: u32,
}

struct S {
    open: Option<Open>,
    seen: u32,
}

impl S {
    fn total(&self) -> u32 {
        self.seen + self.open.as_ref().map_or(0, |o| o.n)
    }

    fn tick(&mut self, by: u32) -> u32 {
        let o = self.open.as_mut().expect("open");
        o.n += by;
        o.n *= 2;
        [1, 1].iter().for_each(|k| o.n += k);
        self.seen += 1;
        self.total()
    }
}

/// Behind a lock: what is held goes back before the lock is released.
struct Slots {
    bound: Mutex<Option<HashMap<u32, u32>>>,
    seen: Mutex<BTreeMap<u32, (u32, u32)>>,
}

impl Slots {
    fn bind(&self, at: u32, value: u32, keep: bool) -> usize {
        if value == 9 {
            return 99;
        }
        let mut bound = self.bound.lock().unwrap();
        let map = bound.get_or_insert_with(HashMap::new);
        if keep {
            map.insert(at, value);
        } else {
            map.remove(&at);
        }
        map.insert(at + 100, value);
        bound.as_ref().map_or(0, |m| m.len())
    }

    fn count(&self, at: u32, by: u32) {
        let mut seen = self.seen.lock().unwrap();
        let one = seen.entry(at).or_default();
        one.0 += by;
        one.1 += 1;
    }

    fn close(&self, at: u32) -> u32 {
        let mut bound = self.bound.lock().unwrap();
        let map = bound.get_or_insert_with(HashMap::new);
        map.insert(at, 1);
        drop(bound);
        self.bind(at, 2, true) as u32
    }
}

fn locked() {
    let s = Slots { bound: Mutex::new(None), seen: Mutex::new(BTreeMap::new()) };
    println!("{} {} {} {}", s.bind(1, 5, true), s.bind(2, 9, true), s.bind(1, 0, false), s.close(3));
    s.count(4, 10);
    s.count(4, 5);
    let bound = s.bound.lock().unwrap();
    let kept = bound.as_ref().map_or(0, |m| m.get(&103).copied().unwrap_or(7));
    let seen = s.seen.lock().unwrap();
    println!("{} {:?}", kept, seen.get(&4));
}

fn main() {
    let mut s = S { open: Some(Open { n: 1 }), seen: 0 };
    println!("{}", s.tick(2));
    println!("{}", s.tick(3));
    println!("{}", s.total());
    locked();
}
