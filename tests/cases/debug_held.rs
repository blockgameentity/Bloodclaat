//! `Debug` of locks a struct holds and of a slice's iterator it wraps.
use std::sync::{Arc, Mutex, RwLock};

#[derive(Debug, Clone)]
struct Global {
    name: u32,
    interface: String,
}

#[derive(Debug)]
struct Contents {
    contents: Mutex<Vec<Global>>,
}

#[derive(Debug)]
struct Both {
    protocol: Mutex<Global>,
    read: RwLock<Vec<u8>>,
}

#[derive(Debug, Clone)]
struct Rules<'a, T>(std::slice::Iter<'a, (u16, T)>);

fn main() {
    let c = Arc::new(Contents { contents: Mutex::new(Vec::new()) });
    c.contents.lock().unwrap().push(Global { name: 1, interface: "seat".into() });
    println!("{:?}", c);
    let b = Both { protocol: Mutex::new(Global { name: 2, interface: "shm".into() }), read: RwLock::new(vec![1, 2]) };
    println!("{:?}", b);
    let pairs = vec![(1u16, 2u64), (3, 4)];
    let mut r = Rules(pairs.iter());
    println!("{:?}", r);
    r.0.next();
    println!("{:?}", r);
}
