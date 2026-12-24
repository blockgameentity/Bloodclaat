// Statics made of locks, of which a reference is taken and used elsewhere: answered by a function
// out of an array of them, or put in an array to walk.

use std::collections::BTreeMap;
use std::sync::{Condvar, Mutex};
use std::thread;

static OWNERS: [Mutex<BTreeMap<u64, u64>>; 4] = [const { Mutex::new(BTreeMap::new()) }; 4];

struct Shard(Mutex<Option<u64>>);

static LISTS: [Shard; 2] = [const { Shard(Mutex::new(None)) }; 2];

struct Gate {
    held: Mutex<usize>,
    freed: Condvar,
}

static COMPUTE: Gate = Gate { held: Mutex::new(0), freed: Condvar::new() };
static GRAPHICS: Gate = Gate { held: Mutex::new(0), freed: Condvar::new() };

fn shard(at: u64) -> &'static Mutex<BTreeMap<u64, u64>> {
    &OWNERS[(at % 4) as usize]
}

fn lists(at: u64) -> &'static Mutex<Option<u64>> {
    &LISTS[(at % 2) as usize].0
}

fn gates() -> String {
    let mut out = String::new();
    for g in [&COMPUTE, &GRAPHICS] {
        let mut held = g.held.lock().unwrap();
        *held += 1;
        g.freed.notify_all();
        out += &format!("{} ", *held);
    }
    out
}

fn main() {
    shard(5).lock().unwrap().insert(5, 1);
    *lists(3).lock().unwrap() = Some(3);
    let other = thread::spawn(|| {
        shard(9).lock().unwrap().insert(9, 2);
        let mut list = lists(1).lock().unwrap();
        *list = list.map(|n| n + 1);
        gates()
    });
    println!("{}", other.join().unwrap());
    println!("{:?}", *shard(1).lock().unwrap());
    println!("{:?}", *lists(1).lock().unwrap());
    println!("{}", gates());
}
