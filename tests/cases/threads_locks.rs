//! Threads that want one lock take turns.
use std::sync::{Arc, Mutex, RwLock};
use std::thread;
use std::time::Duration;

static SEEN: Mutex<Vec<u64>> = Mutex::new(Vec::new());

fn main() {
    let total = Arc::new(Mutex::new(0u64));
    let table = Arc::new(RwLock::new(Vec::<u64>::new()));
    let threads: Vec<_> = (0..16u64)
        .map(|i| {
            let total = Arc::clone(&total);
            let table = table.clone();
            thread::spawn(move || {
                for _ in 0..20 {
                    let mut held = total.lock().unwrap();
                    let before = *held;
                    if i % 4 == 0 {
                        thread::sleep(Duration::from_micros(100));
                    }
                    *held = before + 1;
                }
                table.write().unwrap().push(i);
                assert!(table.read().unwrap().contains(&i));
                SEEN.lock().unwrap().push(i);
            })
        })
        .collect();
    for thread in threads {
        thread.join().unwrap();
    }
    let mut rows = table.read().unwrap().clone();
    rows.sort();
    let mut seen = SEEN.lock().unwrap().clone();
    seen.sort();
    println!("{} {:?}", *total.lock().unwrap(), rows == seen);
    println!("{}", seen.len());
}
