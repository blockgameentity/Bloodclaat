//! Many more threads than cores take the same locks: each waits its turn, and no update is lost.
use std::sync::{Arc, Mutex, RwLock};
use std::thread;

static TOTAL: Mutex<u64> = Mutex::new(0);

struct Shared {
    seen: Mutex<Vec<u64>>,
    pair: RwLock<(u64, u64)>,
}

fn work(s: &Shared, i: u64, count: &Mutex<u64>) -> u64 {
    let mut torn = 0;
    for n in 0..500u64 {
        *TOTAL.lock().unwrap() += 1;
        {
            let mut c = count.lock().unwrap();
            *c += i;
        }
        if n % 100 == 0 {
            s.seen.lock().unwrap().push(i);
        }
        {
            let mut p = s.pair.write().unwrap();
            p.0 += 1;
            p.1 += 1;
        }
        let p = s.pair.read().unwrap();
        if p.0 != p.1 {
            torn += 1;
        }
    }
    torn
}

fn main() {
    let shared = Arc::new(Shared { seen: Mutex::new(Vec::new()), pair: RwLock::new((0, 0)) });
    let count = Arc::new(Mutex::new(0u64));
    let mut workers = Vec::new();
    for i in 0..64u64 {
        let s = Arc::clone(&shared);
        let c = Arc::clone(&count);
        workers.push(thread::spawn(move || work(&s, i, &c)));
    }
    let torn: u64 = workers.into_iter().map(|w| w.join().unwrap()).sum();
    let seen = shared.seen.lock().unwrap().iter().sum::<u64>();
    let pair = *shared.pair.read().unwrap();
    println!("{} {} {seen} {} {} {torn}", *TOTAL.lock().unwrap(), *count.lock().unwrap(), pair.0, pair.1);
}
