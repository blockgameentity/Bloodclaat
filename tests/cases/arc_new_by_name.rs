//! `Arc::new` and `Mutex::new` handed on by name, over what is shared as a value and over what is counted.
use std::sync::{Arc, Mutex, RwLock};

fn number(text: &str) -> Result<u32, String> {
    text.parse::<u32>().map_err(|e| format!("{text}: {e}"))
}

fn main() {
    let good: Result<Arc<u32>, Mutex<String>> = number("12").map(Arc::new).map_err(Mutex::new);
    if let Ok(n) = &good {
        println!("{}", **n + 1);
    }
    let bad: Result<Arc<u32>, Mutex<String>> = number("x").map(Arc::new).map_err(Mutex::new);
    if let Err(e) = &bad {
        let was = std::mem::replace(&mut *e.lock().unwrap(), "taken".to_string());
        println!("{was} / {}", e.lock().unwrap());
    }
    let locks: Vec<Mutex<u32>> = vec![1, 2, 3].into_iter().map(Mutex::new).collect();
    *locks[1].lock().unwrap() += 10;
    println!("{:?}", locks.iter().map(|l| *l.lock().unwrap()).collect::<Vec<_>>());
    let kept = Some(5u8).map(RwLock::new);
    println!("{:?}", kept.map(|l| *l.read().unwrap()));
}
