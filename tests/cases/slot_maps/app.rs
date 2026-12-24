//! A table behind a lock: values put in, read, changed, taken out, and keys whose slots are used again.

use slotmap::{Key, SlotMap, new_key_type};
use std::sync::RwLock;

new_key_type! {
    pub struct Region;
}

struct Reservation {
    base: u64,
    name: String,
    pages: Vec<u32>,
}

struct Inner {
    reservations: SlotMap<Region, Reservation>,
    by_base: Vec<(u64, Region)>,
}

struct Table {
    inner: RwLock<Inner>,
}

impl Table {
    fn reserve(&self, base: u64, name: &str) -> Region {
        let mut inner = self.inner.write().unwrap();
        let key = inner.reservations.insert(Reservation { base, name: name.to_string(), pages: Vec::new() });
        inner.by_base.push((base, key));
        key
    }

    fn commit(&self, key: Region, page: u32) -> Option<usize> {
        let mut inner = self.inner.write().unwrap();
        let reservation = inner.reservations.get_mut(key)?;
        reservation.pages.push(page);
        Some(reservation.pages.len())
    }

    fn name_of(&self, key: Region) -> String {
        let inner = self.inner.read().unwrap();
        match inner.reservations.get(key).filter(|r| r.base > 0) {
            Some(r) => format!("{} at {} with {:?}", r.name, r.base, r.pages),
            None => "gone".to_string(),
        }
    }

    fn release(&self, key: Region) -> Option<u64> {
        let mut inner = self.inner.write().unwrap();
        let removed = inner.reservations.remove(key)?;
        let at = inner.by_base.iter().position(|&(_, k)| k == key)?;
        inner.by_base.remove(at);
        Some(removed.base)
    }
}

fn main() {
    let table = Table { inner: RwLock::new(Inner { reservations: SlotMap::with_key(), by_base: Vec::new() }) };
    let a = table.reserve(100, "a");
    let b = table.reserve(200, "b");
    let c = table.reserve(300, "c");
    println!("{:?} {:?} {:?}", table.commit(a, 1), table.commit(a, 2), table.commit(b, 9));
    println!("{}", table.name_of(a));
    println!("{:?} {:?}", table.release(a), table.release(a));
    println!("{:?} {}", table.release(c), table.name_of(c));
    let d = table.reserve(400, "d");
    let e = table.reserve(500, "e");
    let f = table.reserve(600, "f");
    println!("{} {} {}", d == c, d == a, e == a);
    println!("{} | {} | {}", table.name_of(a), table.name_of(d), table.name_of(e));
    for key in [b, c, d, e, f] {
        println!("{} {}", key.data().as_ffi(), table.name_of(key));
    }
    let inner = table.inner.read().unwrap();
    println!("{} {}", inner.reservations.len(), inner.reservations.is_empty());
    println!("{} {}", inner.reservations.contains_key(a), inner.reservations.contains_key(f));
    for &(base, key) in &inner.by_base {
        println!("{base} {}", inner.reservations[key].name);
    }
}
